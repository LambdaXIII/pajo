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
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Heading { level, content } = &block.kind {
            let theme = ctx.theme;
            let size = match level {
                1 => 28.0,
                2 => 24.0,
                3 => 20.0,
                4 => 18.0,
                5 => 16.0,
                _ => 14.0,
            };
            
            ctx.ui.add_space(theme.spacing.paragraph_gap);
            ctx.ui.label(
                egui::RichText::new(content.as_plain_text())
                    .size(size)
                    .strong()
                    .color(theme.colors.heading)
            );
            ctx.ui.add_space(theme.spacing.heading_gap);
            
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
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Code { language, source } = &block.kind {
            let theme = ctx.theme;
            
            egui::Frame::none()
                .fill(theme.colors.code_background)
                .inner_margin(theme.spacing.code_padding)
                .rounding(4.0)
                .show(ctx.ui, |ui| {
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

## RenderContext

```rust
/// 渲染上下文
pub struct RenderContext<'a> {
    /// egui UI 上下文
    pub ui: &'a mut egui::Ui,
    /// 当前主题
    pub theme: &'a Theme,
    /// 文档引用
    pub document: &'a Document,
    /// 当前块 ID
    pub current_block_id: BlockId,
    /// 事件分发器
    pub events: &'a mut EventDispatcher,
    /// 渲染器注册表
    pub renderers: &'a RendererRegistry,
}

impl<'a> RenderContext<'a> {
    /// 发送用户事件
    pub fn emit(&mut self, event: UserEvent) {
        self.events.dispatch(event);
    }
    
    /// 渲染子块
    pub fn render_children(&mut self, blocks: &[Block]) {
        for block in blocks {
            self.renderers.render(block, self);
        }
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
