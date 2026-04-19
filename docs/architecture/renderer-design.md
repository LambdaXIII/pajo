# 渲染器设计

本文档描述 Pajo 各类型 Block 的渲染器详细设计。

---

## 架构总览

```mermaid
flowchart LR
    subgraph Static["静态渲染器"]
        H[HeadingRenderer]
        P[ParagraphRenderer]
        L[ListRenderer]
        T[ThematicBreakRenderer]
    end

    subgraph Animated["动画渲染器"]
        C[CodeRenderer]
        Q[QuoteRenderer]
        LI[ListItemRenderer]
    end

    subgraph Async["异步渲染器"]
        I[ImageRenderer]
        TB[TableRenderer]
    end

    Static --> |needs_update: false| Render[仅渲染]
    Animated --> |动画期间| Update[更新 + 渲染]
    Async --> |加载/排序| Update
```

---

## 渲染器分类

| Renderer | Block 类型 | 核心状态 | needs_update 场景 |
|----------|-----------|---------|------------------|
| HeadingRenderer | HeadingBlock | 无 | false（静态） |
| ParagraphRenderer | ParagraphBlock | 无 | false（静态） |
| CodeRenderer | CodeBlock | folded, animation_progress | 折叠动画期间 |
| QuoteRenderer | QuoteBlock | folded, animation_progress | 折叠动画期间 |
| ListRenderer | ListBlock | 无 | false（委托给子项） |
| ListItemRenderer | ListItemBlock | checked, check_animation | 勾选动画期间 |
| ImageRenderer | ImageBlock | load_state, texture | 加载期间 |
| TableRenderer | TableBlock | sort_column, hovered_row | 排序动画期间 |
| ThematicBreakRenderer | ThematicBreakBlock | 无 | false（静态） |

---

## 静态渲染器

### HeadingRenderer

**无状态渲染器**，标题内容不变化。

```rust
pub struct HeadingRenderer {
    block: HeadingBlock,
}

impl BlockRenderer for HeadingRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        let font_size = match self.block.level {
            1 => 32.0,
            2 => 24.0,
            3 => 20.0,
            _ => 16.0,
        };
        ctx.push_style(Style::FontSize(font_size));
        self.render_inlines(&self.block.inlines, ctx);
        ctx.pop_style();
    }

    fn estimate_height(&self, _available_width: f32) -> f32 {
        let font_size = match self.block.level {
            1 => 32.0, 2 => 24.0, 3 => 20.0, _ => 16.0,
        };
        font_size * 1.2 + ctx.theme().heading_gap()
    }
}
```

### ParagraphRenderer

**无状态渲染器**，处理文本换行。

```rust
pub struct ParagraphRenderer {
    block: ParagraphBlock,
}

impl BlockRenderer for ParagraphRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        for inline in &self.block.inlines {
            self.render_inline(inline, ctx);
        }
    }

    fn estimate_height(&self, available_width: f32) -> f32 {
        let text_len: f32 = self.estimate_text_length();
        let line_height = ctx.theme().line_height();
        let lines = (text_len / available_width).ceil();
        lines * line_height + ctx.theme().paragraph_gap()
    }
}
```

### ListRenderer

**无状态容器**，委托给子项渲染。

```rust
pub struct ListRenderer {
    block: ListBlock,
}

impl BlockRenderer for ListRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        ctx.vertical(|ctx| {
            for (i, item) in self.block.items.iter().enumerate() {
                let marker = match self.block.list_type {
                    ListType::Ordered => format!("{}.", i + 1),
                    ListType::Unordered => "•".to_string(),
                };
                ctx.indent(ctx.theme().list_indent(), |ctx| {
                    item.render(ctx, &marker);
                });
            }
        });
    }

    fn estimate_height(&self, available_width: f32) -> f32 {
        self.block.items.iter()
            .map(|item| item.estimate_height(available_width))
            .sum()
    }
}
```

### ThematicBreakRenderer

**无状态渲染器**，渲染水平分隔线。

```rust
pub struct ThematicBreakRenderer;

impl BlockRenderer for ThematicBreakRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        ctx.horizontal_line(ctx.theme().border_color(), 1.0);
    }

    fn estimate_height(&self, _available_width: f32) -> f32 {
        1.0 + ctx.theme().paragraph_gap() * 2.0
    }
}
```

---

## 动画渲染器

### CodeRenderer

**折叠动画渲染器**，支持代码块折叠/展开。

```rust
pub struct CodeRenderer {
    block: CodeBlock,
    folded: bool,
    animation_progress: f32,  // 0.0 = 折叠, 1.0 = 展开
    copied: bool,
}

impl BlockRenderer for CodeRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        // 标题栏
        ctx.horizontal(|ctx| {
            ctx.label(&self.block.language);
            if ctx.button(if self.folded { "▶" } else { "▼" }).clicked() {
                self.folded = !self.folded;
            }
            if ctx.button("复制").clicked() {
                ctx.emit_event(UIEvent::CopyToClipboard(self.block.code.clone()));
                self.copied = true;
            }
        });

        // 代码内容（动画插值）
        if self.animation_progress > 0.0 {
            let height = self.content_height() * self.animation_progress;
            ctx.clip(height, |ctx| {
                ctx.code_block(&self.block.code);
            });
        }
    }

    fn needs_update(&self) -> bool {
        (self.folded && self.animation_progress > 0.0) ||
        (!self.folded && self.animation_progress < 1.0)
    }

    fn update(&mut self) {
        let target = if self.folded { 0.0 } else { 1.0 };
        let delta = 0.1;  // 动画速度
        if self.animation_progress < target {
            self.animation_progress = (self.animation_progress + delta).min(target);
        } else {
            self.animation_progress = (self.animation_progress - delta).max(target);
        }
    }

    fn estimate_height(&self, _available_width: f32) -> f32 {
        let header = 32.0;
        let content = self.content_height() * self.animation_progress;
        header + content
    }
}
```

### QuoteRenderer

**折叠动画渲染器**，支持引用块折叠。

```rust
pub struct QuoteRenderer {
    block: QuoteBlock,
    folded: bool,
    animation_progress: f32,
}

impl BlockRenderer for QuoteRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        ctx.horizontal(|ctx| {
            ctx.vertical_line(ctx.theme().border_color(), 3.0);
            ctx.indent(8.0, |ctx| {
                // 折叠按钮
                if ctx.button(if self.folded { "▶" } else { "▼" }).clicked() {
                    self.folded = !self.folded;
                }

                // 子块
                if self.animation_progress > 0.0 {
                    ctx.clip(self.children_height() * self.animation_progress, |ctx| {
                        for child in &self.block.children {
                            child.render(ctx);
                        }
                    });
                }
            });
        });
    }

    fn needs_update(&self) -> bool {
        (self.folded && self.animation_progress > 0.0) ||
        (!self.folded && self.animation_progress < 1.0)
    }

    fn estimate_height(&self, available_width: f32) -> f32 {
        self.block.children.iter()
            .map(|c| c.estimate_height(available_width - 16.0))
            .sum::<f32>() * self.animation_progress
    }
}
```

### ListItemRenderer

**任务列表渲染器**，支持勾选动画。

```rust
pub struct ListItemRenderer {
    block: ListItemBlock,
    checked: bool,
    check_animation: f32,  // 勾选动画进度
}

impl BlockRenderer for ListItemRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext, marker: &str) {
        ctx.horizontal(|ctx| {
            // 标记
            match self.block.item_type {
                ItemType::Task => {
                    if ctx.checkbox(self.checked).clicked() {
                        self.checked = !self.checked;
                    }
                }
                _ => ctx.label(marker),
            }

            // 内容
            ctx.indent(8.0, |ctx| {
                for inline in &self.block.content {
                    self.render_inline(inline, ctx);
                }
            });
        });
    }

    fn needs_update(&self) -> bool {
        self.check_animation < 1.0 && self.checked
    }

    fn estimate_height(&self, available_width: f32) -> f32 {
        let marker_height = 20.0;
        let content_height = self.estimate_content_height(available_width);
        marker_height.max(content_height)
    }
}
```

---

## 异步渲染器

### ImageRenderer

**异步加载渲染器**，支持占位符和加载状态。

```rust
pub struct ImageRenderer {
    block: ImageBlock,
    load_state: LoadState,
    texture: Option<TextureId>,
    natural_size: (f32, f32),
}

pub enum LoadState {
    Pending,
    Loading,
    Loaded,
    Error(String),
}

impl BlockRenderer for ImageRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        match &self.load_state {
            LoadState::Pending => {
                ctx.placeholder(&self.block.alt, 200.0, 150.0);
            }
            LoadState::Loading => {
                ctx.spinner();
            }
            LoadState::Loaded => {
                if let Some(texture) = self.texture {
                    ctx.texture(texture, self.natural_size);
                }
            }
            LoadState::Error(e) => {
                ctx.error(&format!("图片加载失败: {}", e));
            }
        }
    }

    fn needs_update(&self) -> bool {
        matches!(self.load_state, LoadState::Pending | LoadState::Loading)
    }

    fn update(&mut self) {
        if matches!(self.load_state, LoadState::Pending) {
            self.load_state = LoadState::Loading;
            // 启动异步加载
        }
    }

    fn estimate_height(&self, _available_width: f32) -> f32 {
        match &self.load_state {
            LoadState::Pending => 150.0,
            LoadState::Loading => 50.0,
            LoadState::Loaded => self.natural_size.1,
            LoadState::Error(_) => 30.0,
        }
    }
}
```

### TableRenderer

**交互式渲染器**，支持排序和悬停效果。

```rust
pub struct TableRenderer {
    block: TableBlock,
    sort_column: Option<usize>,
    sort_ascending: bool,
    hovered_row: Option<usize>,
}

impl BlockRenderer for TableRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        ctx.vertical(|ctx| {
            // 表头
            ctx.horizontal(|ctx| {
                for (i, header) in self.block.headers.iter().enumerate() {
                    let sort_icon = match self.sort_column {
                        Some(col) if col == i => {
                            if self.sort_ascending { " ▲" } else { " ▼" }
                        }
                        _ => "",
                    };
                    if ctx.button(&format!("{}{}", header, sort_icon)).clicked() {
                        self.sort_column = Some(i);
                        self.sort_ascending = !self.sort_ascending;
                    }
                }
            });

            // 数据行
            for (i, row) in self.block.rows.iter().enumerate() {
                let is_hovered = self.hovered_row == Some(i);
                ctx.horizontal(|ctx| {
                    for (j, cell) in row.iter().enumerate() {
                        let align = self.block.alignments.get(j);
                        ctx.cell(cell, align, is_hovered);
                    }
                });
            }
        });
    }

    fn estimate_height(&self, _available_width: f32) -> f32 {
        let header_height = 32.0;
        let row_height = 24.0;
        header_height + self.block.rows.len() as f32 * row_height
    }
}
```

---

## Inline 渲染策略

### 样式栈机制

```mermaid
flowchart TD
    A[Theme 默认样式] --> B[样式栈累积]
    B --> C[TextFormat 显式样式]
    C --> D[最终样式]

    subgraph Stack["样式栈操作"]
        E[push_style] --> F[应用嵌套格式]
        F --> G[pop_style]
        G --> H[退出嵌套格式]
    end
```

### Inline 渲染实现

```rust
impl ParagraphRenderer {
    fn render_inline(&self, inline: &Inline, ctx: &mut dyn RenderContext) {
        match inline {
            Inline::Text(text) => {
                ctx.label(text);
            }
            Inline::Strong(children) => {
                ctx.push_style(Style::Bold);
                for child in children {
                    self.render_inline(child, ctx);
                }
                ctx.pop_style();
            }
            Inline::Emphasis(children) => {
                ctx.push_style(Style::Italic);
                for child in children {
                    self.render_inline(child, ctx);
                }
                ctx.pop_style();
            }
            Inline::Strikethrough(children) => {
                ctx.push_style(Style::Strikethrough);
                for child in children {
                    self.render_inline(child, ctx);
                }
                ctx.pop_style();
            }
            Inline::Code(text) => {
                ctx.code_inline(text);
            }
            Inline::Link { text, target } => {
                if ctx.link(text, target).clicked() {
                    ctx.emit_event(UIEvent::OpenLink(target.clone()));
                }
            }
            Inline::Image { source, alt } => {
                ctx.image_inline(source, alt);
            }
            Inline::LineBreak => {
                ctx.newline();
            }
            Inline::SoftBreak => {
                ctx.space();
            }
        }
    }
}
```

---

## RenderContext 扩展

### 完整接口定义

```rust
pub trait RenderContext {
    // === 样式控制 ===
    fn push_style(&mut self, style: Style);
    fn pop_style(&mut self);
    fn current_style(&self) -> Style;

    // === 富文本渲染 ===
    fn rich_text(&mut self, text: &str, style: Style);
    fn formatted_text(&mut self, text: &str, format: &TextFormat);

    // === 交互元素 ===
    fn button(&mut self, text: &str) -> ButtonResponse;
    fn link(&mut self, text: &str, target: &str) -> LinkResponse;
    fn checkbox(&mut self, checked: bool) -> CheckboxResponse;

    // === 图片渲染 ===
    fn image(&mut self, source: &ImageSource, alt: &str) -> ImageResponse;
    fn texture(&mut self, texture_id: TextureId, size: (f32, f32));

    // === 布局控制 ===
    fn horizontal(&mut self, add_contents: impl FnOnce(&mut Self));
    fn vertical(&mut self, add_contents: impl FnOnce(&mut Self));
    fn indent(&mut self, amount: f32, add_contents: impl FnOnce(&mut Self));

    // === 主题与配置 ===
    fn theme(&self) -> &dyn Theme;
    fn available_width(&self) -> f32;
}
```

---

## 状态管理

### 状态分类

```mermaid
flowchart LR
    subgraph Persistent["持久状态"]
        A[折叠状态]
        B[任务列表勾选]
        C[表格排序]
    end

    subgraph Temporary["临时状态"]
        D[图片加载状态]
        E[动画进度]
        F[悬停状态]
    end

    subgraph Cached["缓存状态"]
        G[高度缓存]
        H[纹理缓存]
    end
```

### 状态管理策略

| 状态类型 | 存储位置 | 生命周期 | 持久化 |
|---------|---------|---------|--------|
| 折叠状态 | Renderer 内部 | 文档生命周期 | 否 |
| 任务勾选 | Renderer 内部 | 文档生命周期 | 可选 |
| 表格排序 | Renderer 内部 | 文档生命周期 | 否 |
| 图片加载 | Renderer 内部 | 加载完成 | 否 |
| 动画进度 | Renderer 内部 | 动画结束 | 否 |
| 高度缓存 | HeightCache | 直到失效 | 否 |
| 纹理缓存 | TextureCache | 直到失效 | 否 |

---

## 性能优化

### 虚拟化滚动

```mermaid
flowchart TD
    A[预估高度] --> B[构建偏移映射]
    B --> C[二分查找可见块]
    C --> D[仅渲染可见块]

    subgraph ViewportTracker
        E[offset_map: Vec<f32>]
        F[viewport_range: Range<usize>]
        G[visible_range: Range<usize>]
    end
```

```rust
pub struct ViewportTracker {
    /// 每个块的 Y 偏移
    offset_map: Vec<f32>,
    /// 当前视口范围
    viewport_range: Range<f32>,
    /// 可见块索引范围
    visible_range: Range<usize>,
}

impl ViewportTracker {
    pub fn update(&mut self, blocks: &[Box<dyn Block>], scroll_y: f32, viewport_height: f32) {
        // 构建偏移映射
        self.offset_map.clear();
        let mut y = 0.0;
        for block in blocks {
            self.offset_map.push(y);
            y += block.estimate_height(self.available_width);
        }

        // 二分查找可见范围
        let start = self.offset_map.partition_point(|&offset| offset < scroll_y);
        let end = self.offset_map.partition_point(|&offset| offset < scroll_y + viewport_height);

        self.visible_range = start..end;
    }
}
```

### 高度缓存

```rust
pub struct HeightCache {
    /// BlockId -> (width, height)
    cache: HashMap<BlockId, (f32, f32)>,
}

impl HeightCache {
    pub fn get(&self, block_id: BlockId, width: f32) -> Option<f32> {
        self.cache.get(&block_id)
            .filter(|(w, _)| (*w - width).abs() < 1.0)
            .map(|(_, h)| *h)
    }

    pub fn invalidate(&mut self, block_id: BlockId) {
        self.cache.remove(&block_id);
    }

    pub fn invalidate_all(&mut self) {
        self.cache.clear();
    }
}
```

### 增量更新

```rust
pub struct RendererManager {
    renderers: HashMap<BlockId, Box<dyn BlockRenderer>>,
    dirty_blocks: HashSet<BlockId>,
}

impl RendererManager {
    pub fn mark_dirty(&mut self, block_id: BlockId) {
        self.dirty_blocks.insert(block_id);
    }

    pub fn render_viewport(&mut self, ctx: &mut dyn RenderContext) {
        for id in &self.visible_ids {
            if self.dirty_blocks.contains(id) {
                if let Some(renderer) = self.renderers.get_mut(id) {
                    renderer.render(ctx);
                }
            }
        }
        self.dirty_blocks.clear();
    }
}
```

### 异步图片加载

```rust
pub struct ImageLoader {
    tasks: HashMap<String, JoinHandle<()>>,
    states: HashMap<String, Arc<Mutex<LoadState>>>,
}

impl ImageLoader {
    pub fn load(&mut self, source: &str) -> Arc<Mutex<LoadState>> {
        if let Some(state) = self.states.get(source) {
            return state.clone();
        }

        let state = Arc::new(Mutex::new(LoadState::Loading));
        let state_clone = state.clone();
        let source = source.to_string();

        let task = tokio::spawn(async move {
            match fetch_image(&source).await {
                Ok(texture) => *state_clone.lock().unwrap() = LoadState::Loaded(texture),
                Err(e) => *state_clone.lock().unwrap() = LoadState::Error(e.to_string()),
            }
        });

        self.tasks.insert(source.to_string(), task);
        self.states.insert(source.to_string(), state.clone());

        state
    }
}
```

---

## 主题系统

### Theme Trait 扩展

```rust
pub trait Theme {
    // === 间距 ===
    fn paragraph_gap(&self) -> f32;
    fn heading_gap(&self) -> f32;
    fn list_indent(&self) -> f32;
    fn code_padding(&self) -> f32;

    // === 颜色 ===
    fn text_color(&self) -> Color32;
    fn text_secondary_color(&self) -> Color32;
    fn border_color(&self) -> Color32;
    fn surface_color(&self) -> Color32;
    fn background_color(&self) -> Color32;

    // === 圆角 ===
    fn code_rounding(&self) -> f32;
    fn table_rounding(&self) -> f32;

    // === 字体 ===
    fn font_size(&self) -> f32;
    fn line_height(&self) -> f32;
}
```

### 样式继承链

```mermaid
flowchart TD
    A[Theme 默认] --> B[Block 样式]
    B --> C[Inline 样式]
    C --> D[最终渲染]

    subgraph Inheritance["继承规则"]
        E[Theme 定义基础值]
        F[Block 可覆盖]
        G[Inline 可再次覆盖]
    end
```

### 暗色/亮色模式

```rust
pub struct ThemeManager {
    light_theme: Box<dyn Theme>,
    dark_theme: Box<dyn Theme>,
    current_mode: ThemeMode,
}

pub enum ThemeMode {
    Light,
    Dark,
    System,
}

impl ThemeManager {
    pub fn current_theme(&self) -> &dyn Theme {
        match self.current_mode {
            ThemeMode::Light => &*self.light_theme,
            ThemeMode::Dark => &*self.dark_theme,
            ThemeMode::System => self.detect_system_theme(),
        }
    }
}
```

---

## 相关文档

- [渲染系统](render.md) - BlockRenderer 基础架构
- [数据模型](model.md) - Block 和 Inline 定义
- [架构概览](overview.md) - 整体架构
