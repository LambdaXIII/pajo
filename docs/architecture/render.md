# 渲染系统

本文档描述 Pajo 的渲染系统基础架构。各类型 Block 的渲染器详细设计见 [渲染器设计](renderer-design.md)。

---

## 核心架构

```mermaid
flowchart TD
    Load["文档加载"] --> Create["为每个 Block 创建独立的 Renderer 实例"]
    Create --> Frame["每帧执行"]
    Frame --> Update["update() 所有 Renderer"]
    Frame --> Render["render() 仅视口内的 Renderer"]
    
    style Update fill:#e1f5fe
    style Render fill:#e8f5e9
```

---

## BlockRenderer Trait

每个 Block 对应一个 Renderer 实例，生命周期与文档相同。

> **设计说明**：Rust trait 无法定义构造方法（如 `new()`），因此 Renderer 实例的创建由 [BlockRendererFactory](#blockrendererfactory) 工厂负责。这是一种**工厂模式**，将实例创建逻辑与 trait 定义分离。

### 定义

```rust
/// 块渲染器 - 每个 Block 对应一个实例
pub trait BlockRenderer: Send {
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

### 设计原理

| 方法 | 说明 |
|------|------|
| `render(ctx)` | 渲染到屏幕，仅在视口内调用 |
| `needs_update()` | 是否需要每帧更新 |
| `update()` | 每帧更新，视口外也调用 |
| `estimate_height(width)` | 预估高度，用于虚拟化 |

### 实例创建

Renderer 实例通过 `BlockRendererFactory.create()` 创建，而非直接调用构造方法：

```rust
// 由 RendererManager 调用工厂创建实例
let renderer = factory.create(block);
```

### 示例：ParagraphRenderer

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
            Inline::LineBreak => { /* 处理换行 */ }
        }
    }
    
    fn estimate_height(&self, available_width: f32) -> f32 {
        // 根据文本长度和宽度计算行数
        24.0
    }
}
```

---

## RenderContext Trait

渲染上下文提供基础绘制能力。

### 定义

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

### 设计原理

| 方法 | 说明 |
|------|------|
| `label(text)` | 渲染文本标签 |
| `image(data)` | 渲染图片 |
| `button(text)` | 渲染按钮，返回点击状态 |
| `push_style(style)` | 推送样式（粗体、斜体等） |
| `pop_style()` | 弹出样式 |
| `available_width()` | 获取可用宽度 |
| `theme()` | 获取当前主题 |
| `emit_event(event)` | 触发事件 |

---

## RendererManager

RendererManager 管理所有 Block 的 Renderer 实例。

### 定义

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

### 设计原理

| 方法 | 说明 |
|------|------|
| `load_document(doc)` | 文档加载时为每个 Block 创建 Renderer |
| `update_all()` | 每帧更新所有 Renderer（包括视口外） |
| `render_viewport(ctx)` | 每帧仅渲染视口内的 Renderer |
| `on_scroll(range, blocks)` | 滚动时更新可见 Block 列表 |

---

## BlockRendererFactory

BlockRendererFactory 用于创建特定类型 Block 的 Renderer。

### 定义

```rust
/// 块渲染器工厂
pub trait BlockRendererFactory: Send + Sync {
    /// 支持的块类型标识符
    fn block_type_id(&self) -> &'static str;
    
    /// 优先级（数值越大优先级越高）
    fn priority(&self) -> i32;
    
    /// 创建渲染器实例
    fn create(&self, block: &dyn Block) -> Box<dyn BlockRenderer>;
}
```

### 设计原理

| 方法 | 说明 |
|------|------|
| `block_type_id()` | 返回支持的块类型（如 "heading", "paragraph"） |
| `priority()` | 优先级，高优先级可覆盖低优先级 |
| `create(block)` | 为指定 Block 创建 Renderer 实例 |

---

## 视口外更新机制

视口外的 Block 不调用 `render()`，但仍然调用 `update()`：

### 原因

1. **性能**: 避免绘制不可见内容，减少 GPU 负载
2. **功能完整性**: GIF 动画、异步加载等任务在后台继续执行
3. **用户体验**: 滚动回来时内容已准备就绪，无需等待加载

### 示例场景

- **GIF 动画块**: 视口外继续解码帧，视口内直接显示当前帧
- **网页摘要块**: 视口外继续异步加载，加载完成后立即显示

---

## 相关文档

- [架构概览](overview.md)
- [数据模型](model.md)
- [插件系统](plugin.md)
