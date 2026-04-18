# 渲染系统

本文档详细描述 Pajo 的渲染系统设计。

---

## 设计理念

### 内置渲染器不可覆盖

内置块类型（Heading、Paragraph、Code 等）使用内置渲染器，插件不可覆盖。这保证了核心行为的稳定性。

### 插件自定义块

插件可以定义自己的块类型（BlockKind::Custom），并注册对应的渲染器。插件完全控制自定义块的渲染逻辑。

---

## 渲染器注册表

```mermaid
flowchart TB
    subgraph Registry["渲染器注册表"]
        Builtin["内置渲染器<br/>HeadingRenderer<br/>ParagraphRenderer<br/>CodeRenderer<br/>..."]
        Custom["自定义渲染器<br/>yaml_front_matter → YamlRenderer<br/>mermaid → MermaidRenderer"]
    end
    
    subgraph Render["渲染流程"]
        Block["Block"] --> Check{"块类型?"}
        Check -->|"内置"| Builtin
        Check -->|"Custom"| Lookup["查找注册表"]
        Lookup --> Found{"找到?"}
        Found -->|"是"| Custom
        Found -->|"否"| Default["默认占位"]
    end
```

```rust
/// 渲染器注册表
pub struct RendererRegistry {
    /// 自定义块渲染器
    custom_renderers: HashMap<String, Vec<Box<dyn BlockRenderer>>>,
    /// 内置渲染器
    builtin: BuiltinRenderers,
}

impl RendererRegistry {
    /// 注册自定义块渲染器
    pub fn register(&mut self, block_type: &str, renderer: Box<dyn BlockRenderer>) -> Result<(), RegisterError> {
        if BUILTIN_BLOCK_TYPES.contains(&block_type) {
            return Err(RegisterError::CannotOverrideBuiltin(block_type.to_string()));
        }
        
        let renderers = self.custom_renderers.entry(block_type.to_string()).or_default();
        renderers.push(renderer);
        renderers.sort_by(|a, b| b.priority().cmp(&a.priority()));
        Ok(())
    }
    
    /// 渲染块
    pub fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        match &block.kind {
            BlockKind::Custom(custom) => {
                if let Some(renderers) = self.custom_renderers.get(&custom.block_type) {
                    for renderer in renderers {
                        if renderer.supports(block) {
                            let result = renderer.render(block, ctx);
                            if !matches!(result, RenderResult::UseDefault) {
                                return result;
                            }
                        }
                    }
                }
                // 默认占位渲染
                ctx.ui.label(&format!("[未知块类型: {}]", custom.block_type));
                RenderResult::Ok
            }
            _ => self.builtin.render(block, ctx),
        }
    }
}
```

---

## 内置渲染器

### BuiltinRenderers

```rust
/// 内置渲染器集合
pub struct BuiltinRenderers {
    heading: HeadingRenderer,
    paragraph: ParagraphRenderer,
    code: CodeRenderer,
    quote: QuoteRenderer,
    list: ListRenderer,
    image: ImageRenderer,
    table: TableRenderer,
    divider: DividerRenderer,
    collapsible: CollapsibleRenderer,
    attachment: AttachmentRenderer,
}

impl BuiltinRenderers {
    /// 渲染块
    pub fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        match &block.kind {
            BlockKind::Heading { .. } => self.heading.render(block, ctx),
            BlockKind::Paragraph { .. } => self.paragraph.render(block, ctx),
            BlockKind::Code { .. } => self.code.render(block, ctx),
            BlockKind::Quote { .. } => self.quote.render(block, ctx),
            BlockKind::ListItem { .. } => self.list.render(block, ctx),
            BlockKind::Image { .. } => self.image.render(block, ctx),
            BlockKind::Table { .. } => self.table.render(block, ctx),
            BlockKind::Divider => self.divider.render(block, ctx),
            BlockKind::Collapsible { .. } => self.collapsible.render(block, ctx),
            BlockKind::Attachment { .. } => self.attachment.render(block, ctx),
            _ => RenderResult::UseDefault,
        }
    }
}
```

### 示例：HeadingRenderer

```rust
struct HeadingRenderer;

impl HeadingRenderer {
    fn render<Ctx: EguiRenderContext>(&self, block: &Block, ctx: &mut Ctx) -> RenderResult {
        if let BlockKind::Heading { level, content } = &block.kind {
            let theme = ctx.concrete_theme();
            let size = match level {
                1 => 28.0,
                2 => 24.0,
                3 => 20.0,
                4 => 18.0,
                5 => 16.0,
                _ => 14.0,
            };
            
            ctx.egui_ui().add_space(theme.spacing.paragraph_gap);
            ctx.egui_ui().label(
                egui::RichText::new(content.as_plain_text())
                    .size(size)
                    .strong()
                    .color(theme.colors.heading)
            );
            ctx.egui_ui().add_space(theme.spacing.heading_gap);
            
            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }
}
```

### 示例：CodeRenderer

```rust
struct CodeRenderer;

impl CodeRenderer {
    fn render<Ctx: EguiRenderContext>(&self, block: &Block, ctx: &mut Ctx) -> RenderResult {
        if let BlockKind::Code { language, source } = &block.kind {
            let theme = ctx.concrete_theme();
            
            egui::Frame::none()
                .fill(theme.colors.code_background)
                .inner_margin(theme.spacing.code_padding)
                .rounding(4.0)
                .show(ctx.egui_ui(), |ui| {
                    // 语言标签
                    if let Some(lang) = language {
                        ui.label(egui::RichText::new(lang).small().weak());
                    }
                    
                    // 代码内容（可滚动）
                    egui::ScrollArea::vertical()
                        .max_height(400.0)
                        .show(ui, |ui| {
                            ui.add(egui::Label::new(
                                egui::RichText::new(source)
                                    .font(egui::TextStyle::Monospace.resolve(ui.style()))
                                    .color(theme.colors.code_text)
                            ));
                        });
                });
            
            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }
}
```

---

## RenderContext trait

### 接口定义

```rust
/// 渲染上下文 trait
/// 
/// 提供渲染块所需的所有信息和操作。
/// 
/// # 设计说明
/// 这是一个抽象接口，将渲染逻辑与具体的 GUI 框架解耦。
/// 具体的实现由 pajo crate 提供，封装 egui 等框架的具体操作。
pub trait RenderContext {
    /// 获取当前主题
    fn theme(&self) -> &dyn Theme;
    
    /// 获取当前文档
    fn document(&self) -> &Document;
    
    /// 获取当前块 ID
    fn current_block_id(&self) -> &BlockId;
    
    /// 添加垂直间距
    fn add_space(&mut self, amount: f32);
    
    /// 渲染文本标签
    fn label(&mut self, text: &str);
    
    /// 获取可用宽度
    fn available_width(&self) -> f32;
    
    /// 获取可用矩形区域
    fn available_rect(&self) -> Rect;
}
```

### pajo crate 中的具体实现

在 `pajo` crate 中，`RenderContext` trait 有一个具体的实现：

```rust
/// 渲染上下文
/// 
/// 提供块渲染器访问渲染环境的能力。
pub struct RenderContext<'a> {
    /// egui UI 上下文
    pub ui: &'a mut Ui,
    /// 当前主题
    pub theme: &'a Theme,
    /// 当前文档
    pub document: &'a Document,
    /// 当前块 ID
    pub current_block_id: BlockId,
}

impl RenderContextTrait for RenderContext<'_> {
    fn theme(&self) -> &dyn ThemeTrait {
        self.theme
    }
    
    fn document(&self) -> &Document {
        self.document
    }
    
    fn current_block_id(&self) -> &BlockId {
        &self.current_block_id
    }
    
    fn add_space(&mut self, amount: f32) {
        self.ui.add_space(amount);
    }
    
    fn label(&mut self, text: &str) {
        self.ui.label(text);
    }
    
    fn available_width(&self) -> f32 {
        self.ui.available_width()
    }
    
    fn available_rect(&self) -> Rect {
        let rect = self.ui.available_rect();
        Rect::new(rect.min.x, rect.min.y, rect.max.x, rect.max.y)
    }
}
```

### EguiRenderContext 扩展 trait

内置渲染器需要访问 egui 特定的功能，因此 `pajo` crate 提供了扩展 trait：

```rust
/// egui 渲染上下文扩展
/// 
/// 提供对 egui UI 和具体 Theme 类型的访问。
/// 内置渲染器使用此 trait 来访问 egui 特定的功能。
pub trait EguiRenderContext: RenderContext {
    /// 获取 egui UI 引用
    fn egui_ui(&mut self) -> &mut Ui;
    
    /// 获取具体的 Theme 结构体引用
    fn concrete_theme(&self) -> &Theme;
}

impl EguiRenderContext for RenderContext<'_> {
    fn egui_ui(&mut self) -> &mut Ui {
        self.ui
    }
    
    fn concrete_theme(&self) -> &Theme {
        self.theme
    }
}
```

---

## 自定义块渲染流程

```mermaid
sequenceDiagram
    participant Core as 核心系统
    participant RR as 渲染器注册表
    participant Plugin as 插件渲染器
    
    Core->>RR: render(Block::Custom)
    RR->>RR: 查找 block_type 对应的渲染器
    RR->>Plugin: render(block, ctx)
    Plugin->>Plugin: 解析 custom.data
    Plugin->>Plugin: 渲染内容
    Plugin->>RR: RenderResult::Ok
    RR->>Core: 渲染完成
```

---

## 相关文档

- [架构概览](overview.md)
- [插件系统](plugin.md)
- [事件系统](event.md)
