# Pajo 渲染器架构设计（最终版）

**日期**: 2026-04-19  
**主题**: BlockRenderer 架构设计与实现方案  
**状态**: 讨论完成，待实现

---

## 一、架构概述

### 1.1 核心设计

```
文档加载
    ↓
为每个 Block 创建独立的 Renderer 实例
    ↓
每帧执行：
    ├── update() → 所有 Renderer（无论是否在视口内）
    └── render() → 仅视口内的 Renderer
```

### 1.2 关键组件

| 组件 | 职责 | 生命周期 |
|------|------|----------|
| `Block` | 数据载体（纯数据结构） | 与文档相同 |
| `BlockRenderer` | 渲染逻辑 + 状态管理 | 与文档相同 |
| `RenderContext` | 绘制接口（简化版） | 每帧创建 |
| `RendererManager` | 管理所有 Renderer 实例 | 应用生命周期 |

---

## 二、详细设计

### 2.1 Block Trait

```rust
/// Block 基础属性
pub struct BlockMeta {
    pub attributes: HashMap<String, String>,
    pub interactive: bool,
    pub collapsed: bool,
}

/// Block trait - 插件扩展点
pub trait Block: Send + Sync {
    fn id(&self) -> BlockId;
    fn meta(&self) -> &BlockMeta;
    fn heading_level(&self) -> Option<u8>;  // 标题级别（用于大纲导航）
    fn block_type_id(&self) -> &'static str;
    fn as_any(&self) -> &dyn Any;
}
```

### 2.2 BlockRenderer Trait

```rust
/// 块渲染器 - 每个 Block 对应一个实例
pub trait BlockRenderer: Send {
    /// 创建时初始化
    fn new(block: &dyn Block) -> Self where Self: Sized;
    
    /// 渲染到屏幕（仅在视口内时调用）
    fn render(&mut self, ctx: &mut dyn RenderContext);
    
    /// 是否需要持续更新
    fn needs_update(&self) -> bool { false }
    
    /// 每帧更新（无论是否在视口内都调用）
    /// 用于：动画、异步任务、状态同步等
    fn update(&mut self);
    
    /// 估计高度（用于虚拟化计算）
    fn estimate_height(&self, available_width: f32) -> f32;
}
```

### 2.3 RenderContext Trait（简化版）

```rust
/// 渲染上下文 - 提供基础绘制能力
pub trait RenderContext {
    /// 基础绘制
    fn label(&mut self, text: &str);
    fn image(&mut self, data: &ImageData);
    fn button(&mut self, text: &str) -> ButtonResponse;
    
    /// 样式控制
    fn push_style(&mut self, style: Style);
    fn pop_style(&mut self);
    
    /// 布局信息（只读）
    fn available_width(&self) -> f32;
    fn theme(&self) -> &dyn Theme;
    
    /// 事件
    fn emit_event(&self, event: UIEvent);
}
```

### 2.4 RendererManager

```rust
/// 管理所有 Block 的 Renderer 实例
pub struct RendererManager {
    /// Block ID → Renderer 实例（文档加载时一次性创建）
    renderers: HashMap<BlockId, Box<dyn BlockRenderer>>,
    
    /// 当前视口可见的 Block ID 列表
    visible_ids: Vec<BlockId>,
}

impl RendererManager {
    /// 文档加载时：为每个 Block 创建 Renderer
    pub fn load_document(&mut self, doc: &Document) {
        for block in &doc.blocks {
            let renderer = create_renderer(block);
            self.renderers.insert(block.id(), renderer);
        }
    }
    
    /// 每帧更新：所有 Renderer（支持异步任务）
    pub fn update_all(&mut self) {
        for renderer in self.renderers.values_mut() {
            if renderer.needs_update() {
                renderer.update();
            }
        }
    }
    
    /// 每帧渲染：仅视口内的 Renderer
    pub fn render_viewport(&mut self, ctx: &mut dyn RenderContext) {
        for id in &self.visible_ids {
            if let Some(renderer) = self.renderers.get_mut(id) {
                renderer.render(ctx);
            }
        }
    }
    
    /// 滚动时更新视口
    pub fn on_scroll(&mut self, new_range: Range<usize>, blocks: &[Box<dyn Block>]) {
        self.visible_ids = blocks[new_range]
            .iter()
            .map(|b| b.id())
            .collect();
    }
}
```

---

## 三、Inline 数据结构

### 3.1 Inline 定义

```rust
/// Inline - 核心提供的数据结构（仅核心 Block 可选使用）
pub enum Inline {
    /// 纯文本
    Text(String),
    
    /// 粗体（可嵌套）
    Strong(Vec<Inline>),
    
    /// 斜体（可嵌套）
    Emphasis(Vec<Inline>),
    
    /// 行内代码
    Code(String),
    
    /// 链接
    Link { text: String, target: String },
    
    /// 行内图片
    Image { source: String, alt: String },
    
    /// Emoji
    Emoji(String),
    
    /// 换行
    LineBreak,
}
```

### 3.2 使用 Inline 的 Block 示例

```rust
/// 段落块
pub struct ParagraphBlock {
    pub id: BlockId,
    pub meta: BlockMeta,
    pub inlines: Vec<Inline>,  // 使用 Inline
    pub alignment: Alignment,
}

impl Block for ParagraphBlock {
    fn id(&self) -> BlockId { self.id }
    fn meta(&self) -> &BlockMeta { &self.meta }
    fn heading_level(&self) -> Option<u8> { None }
    fn block_type_id(&self) -> &'static str { "paragraph" }
    fn as_any(&self) -> &dyn Any { self }
}

/// 标题块
pub struct HeadingBlock {
    pub id: BlockId,
    pub meta: BlockMeta,
    pub level: u8,  // 1-6
    pub inlines: Vec<Inline>,  // 标题也可以有格式！
}

impl Block for HeadingBlock {
    fn id(&self) -> BlockId { self.id }
    fn meta(&self) -> &BlockMeta { &self.meta }
    fn heading_level(&self) -> Option<u8> { Some(self.level) }
    fn block_type_id(&self) -> &'static str { "heading" }
    fn as_any(&self) -> &dyn Any { self }
}
```

---

## 四、设计决策与原因

### 4.1 每个 Block 一个 Renderer 实例

**决策**: 为每个 Block 创建独立的 Renderer 实例，生命周期与文档相同。

**原因**:
1. **状态隔离**: 每个 Block 的状态独立管理，避免 HashMap<BlockId, State> 的复杂性
2. **自然所有权**: 符合 Rust 所有权模型，避免共享状态的生命周期问题
3. **扩展性**: 第三方开发者可以简单地为自己的 Block 类型实现 Renderer
4. **并行潜力**: 每个 Renderer 实例可以独立更新，便于未来并行化

**权衡**:
- 内存开销: 文档有 10,000 个 Block 时，有 10,000 个 Renderer 实例
- 缓解: Renderer 实例通常很小（几个指针大小），且可以惰性创建

### 4.2 视口外不渲染但继续更新

**决策**: 视口外的 Block 不调用 `render()`，但仍然调用 `update()`。

**原因**:
1. **性能**: 避免绘制不可见内容，减少 GPU 负载
2. **功能完整性**: GIF 动画、异步加载等任务在后台继续执行
3. **用户体验**: 滚动回来时内容已准备就绪，无需等待加载

**示例场景**:
- GIF 动画块: 视口外继续解码帧，视口内直接显示当前帧
- 网页摘要块: 视口外继续异步加载，加载完成后立即显示

### 4.3 简化 RenderContext

**决策**: 保留 RenderContext 但大幅简化，直接暴露 egui 的基础能力。

**原因**:
1. **解耦**: 插件不直接依赖 egui 类型，便于测试和 mock
2. **类型组织**: 统一渲染接口，便于文档和工具链支持
3. **未来扩展**: 保留替换底层 GUI 框架的可能性

**权衡**:
- 如果确定永远使用 egui，可以直接传入 `&mut egui::Ui`
- 当前保留一层薄封装，保持架构灵活性

### 4.4 Inline 是可选数据结构

**决策**: Inline 只是核心提供的数据结构，不强制插件使用。

**原因**:
1. **灵活性**: Mermaid、图表等复杂 Block 不需要 Inline 模型
2. **无强制**: 插件自由选择最适合的数据结构
3. **简单性**: Block trait 是唯一的扩展点，架构清晰

**使用方式**:
- 核心 Block（Paragraph、Heading）使用 Inline 描述富文本
- 插件 Block 可以选择使用 Inline，或完全自定义

---

## 五、实现示例

### 5.1 简单文本块（ParagraphRenderer）

```rust
pub struct ParagraphRenderer {
    block: ParagraphBlock,
}

impl BlockRenderer for ParagraphRenderer {
    fn new(block: &dyn Block) -> Self {
        let block = block.as_any().downcast_ref::<ParagraphBlock>().unwrap();
        Self { block: block.clone() }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        // 处理对齐
        match self.block.alignment {
            Alignment::Center => {
                let width = self.estimate_width(ctx.available_width());
                ctx.add_space((ctx.available_width() - width) / 2.0);
            }
            _ => {}
        }
        
        // 自己处理 Inline 渲染
        for inline in &self.block.inlines {
            self.render_inline(inline, ctx);
        }
    }
    
    fn render_inline(&self, inline: &Inline, ctx: &mut dyn RenderContext) {
        match inline {
            Inline::Text(text) => ctx.label(text),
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
            Inline::Code(text) => {
                ctx.push_style(Style::Code);
                ctx.label(text);
                ctx.pop_style();
            }
            Inline::Link { text, target } => {
                if ctx.button(text).clicked() {
                    ctx.emit_event(UIEvent::OpenLink(target.clone()));
                }
            }
            Inline::Image { source, .. } => {
                ctx.image(source);
            }
            Inline::Emoji(emoji) => {
                ctx.label(emoji);
            }
            Inline::LineBreak => ctx.add_space(ctx.line_height()),
        }
    }
    
    fn estimate_height(&self, available_width: f32) -> f32 {
        // 根据文本长度和宽度计算行数
        let total_text: String = self.block.inlines.iter()
            .filter_map(|i| match i {
                Inline::Text(s) | Inline::Code(s) => Some(s.as_str()),
                _ => None,
            })
            .collect();
        
        let chars_per_line = available_width / 8.0;  // 假设每个字符 8px
        let lines = (total_text.len() as f32 / chars_per_line).ceil();
        lines * 16.0 + PARAGRAPH_GAP  // 每行 16px + 段后间距
    }
}
```

### 5.2 GIF 动画块

```rust
pub struct GifBlock {
    pub id: BlockId,
    pub meta: BlockMeta,
    pub source: String,
}

impl Block for GifBlock {
    fn id(&self) -> BlockId { self.id }
    fn meta(&self) -> &BlockMeta { &self.meta }
    fn heading_level(&self) -> Option<u8> { None }
    fn block_type_id(&self) -> &'static str { "gif" }
    fn as_any(&self) -> &dyn Any { self }
}

pub struct GifRenderer {
    block: GifBlock,
    decoder: GifDecoder,
    current_frame: usize,
    last_update: Instant,
}

impl BlockRenderer for GifRenderer {
    fn new(block: &dyn Block) -> Self {
        let block = block.as_any().downcast_ref::<GifBlock>().unwrap();
        Self {
            block: block.clone(),
            decoder: GifDecoder::new(&block.source),
            current_frame: 0,
            last_update: Instant::now(),
        }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        let frame = self.decoder.get_frame(self.current_frame);
        ctx.image(frame);
    }
    
    fn needs_update(&self) -> bool { true }
    
    fn update(&mut self) {
        // 无论是否在视口内，都继续解码下一帧
        let now = Instant::now();
        if now - self.last_update >= self.decoder.frame_delay() {
            self.current_frame = (self.current_frame + 1) % self.decoder.frame_count();
            self.last_update = now;
        }
    }
    
    fn estimate_height(&self, _available_width: f32) -> f32 {
        self.decoder.height() as f32
    }
}
```

### 5.3 可折叠 YAML Frontmatter 块

```rust
pub struct YAMLFrontmatterBlock {
    pub id: BlockId,
    pub meta: BlockMeta,
    pub data: HashMap<String, String>,
    // 不使用 Inline，完全自定义
}

pub struct YAMLFrontmatterRenderer {
    block: YAMLFrontmatterBlock,
    expanded: bool,
    animation_progress: f32,
}

impl BlockRenderer for YAMLFrontmatterRenderer {
    fn new(block: &dyn Block) -> Self {
        let block = block.as_any().downcast_ref::<YAMLFrontmatterBlock>().unwrap();
        Self {
            block: block.clone(),
            expanded: false,
            animation_progress: 0.0,
        }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        // 折叠/展开按钮
        let button_text = if self.expanded { "▼ YAML" } else { "▶ YAML" };
        if ctx.button(button_text).clicked() {
            self.expanded = !self.expanded;
        }
        
        // 动画插值
        if self.expanded {
            self.animation_progress = (self.animation_progress + 0.1).min(1.0);
        } else {
            self.animation_progress = (self.animation_progress - 0.1).max(0.0);
        }
        
        // 根据动画进度渲染内容
        if self.animation_progress > 0.0 {
            ctx.push_clip_height(self.content_height() * self.animation_progress);
            for (key, value) in &self.block.data {
                ctx.label(&format!("{}: {}", key, value));
            }
            ctx.pop_clip();
        }
    }
    
    fn needs_update(&self) -> bool {
        (self.expanded && self.animation_progress < 1.0) ||
        (!self.expanded && self.animation_progress > 0.0)
    }
    
    fn estimate_height(&self, _available_width: f32) -> f32 {
        let header_height = 24.0;
        let content_height = if self.expanded || self.animation_progress > 0.0 {
            self.block.data.len() as f32 * 20.0 * self.animation_progress
        } else {
            0.0
        };
        header_height + content_height
    }
}
```

### 5.4 异步加载的网页摘要块

```rust
pub struct WebSummaryBlock {
    pub id: BlockId,
    pub meta: BlockMeta,
    pub url: String,
    // 不使用 Inline
}

pub struct WebSummaryRenderer {
    block: WebSummaryBlock,
    state: Arc<Mutex<LoadState>>,
    _task: Option<JoinHandle<()>>,
}

enum LoadState {
    Loading,
    Loaded(String),
    Error(String),
}

impl BlockRenderer for WebSummaryRenderer {
    fn new(block: &dyn Block) -> Self {
        let block = block.as_any().downcast_ref::<WebSummaryBlock>().unwrap();
        let state = Arc::new(Mutex::new(LoadState::Loading));
        let state_clone = state.clone();
        let url = block.url.clone();
        
        // 启动异步任务（无论是否在视口内都加载）
        let task = tokio::spawn(async move {
            match fetch_url(&url).await {
                Ok(content) => *state_clone.lock().unwrap() = LoadState::Loaded(content),
                Err(e) => *state_clone.lock().unwrap() = LoadState::Error(e.to_string()),
            }
        });
        
        Self {
            block: block.clone(),
            state,
            _task: Some(task),
        }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        match *self.state.lock().unwrap() {
            LoadState::Loading => ctx.label("加载中..."),
            LoadState::Loaded(ref content) => ctx.label(content),
            LoadState::Error(ref e) => ctx.label(&format!("错误: {}", e)),
        }
    }
    
    fn needs_update(&self) -> bool {
        matches!(*self.state.lock().unwrap(), LoadState::Loading)
    }
    
    fn estimate_height(&self, _available_width: f32) -> f32 {
        100.0
    }
}
```

---

## 六、可能的改进方向

### 6.1 短期改进（实现内置渲染器过程中）

1. **组件库**: 发现重复 UI 模式（Header、Body、Button 等）后，提取可复用组件
2. **工具函数**: 提供计算文本高度、处理换行等常用工具
3. **主题系统细化**: 定义更完整的主题接口（颜色、字体、间距等）

### 6.2 中期改进（有第三方开发者反馈后）

1. **声明式 API**: 提供宏或模板，简化简单 Block 的渲染实现
2. **组合式 API**: 提供预置组件，支持组合构建界面
3. **调试工具**: 提供 Renderer 性能分析、状态检查等工具

### 6.3 长期改进（性能优化）

1. **并行渲染**: 视口内的 Renderer 并行执行 `render()`
2. **渲染缓存**: 静态内容缓存为纹理，避免每帧重绘
3. **智能更新**: 只有状态变更的 Renderer 才需要重绘
4. **分层渲染**: 文本层、图片层、交互层分离，优化绘制顺序

---

## 七、参考文档

- [Inline 设计讨论](inline-design-2026-04-19.md)
- [渲染系统架构](../architecture/render.md)
- [核心层设计](../architecture/core.md)
- [数据模型](../architecture/model.md)

---

## 八、待办事项

- [ ] 实现 `Block` trait 定义
- [ ] 实现 `BlockRenderer` trait 定义
- [ ] 实现 `RenderContext` trait 定义
- [ ] 实现 `RendererManager`
- [ ] 实现 `Inline` enum 定义
- [ ] 实现内置 Block：Paragraph、Heading、Code、Quote、List、Table
- [ ] 实现配套 BlockRenderer
- [ ] 实现复杂 Block：Collapsible、Attachment、GIF、WebSummary（用于验证架构）
- [ ] 性能测试：大文档（10,000+ Block）渲染性能
- [ ] 编写第三方开发者文档和示例

---

**结论**: 本架构在性能（视口外不渲染）、功能（异步任务继续执行）、扩展性（每个 Block 独立 Renderer，Inline 可选使用）之间取得了平衡，同时保持了实现的简洁性。
