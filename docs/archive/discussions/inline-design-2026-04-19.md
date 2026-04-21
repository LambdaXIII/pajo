# Pajo Inline 设计讨论总结

**日期**: 2026-04-19  
**主题**: Inline 数据结构设计  
**状态**: 讨论完成

---

## 一、设计演进过程

### 阶段 1：Inline 作为渲染单元

最初设想 Inline 是渲染的最小单元，每个 Inline 对应一个渲染元素。

```
[这是一段**含有多种格式的**文字，🤣❤️😍]
→ 6 个 Inline：Text + Strong + Text + Emoji + Emoji + Emoji
```

**问题**：如何表示嵌套格式（粗体里的斜体）？

### 阶段 2：Inline 嵌套结构

尝试让 Inline 支持嵌套：

```rust
pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),    // 嵌套
    Emphasis(Vec<Inline>),  // 嵌套
    // ...
}
```

**问题**：
- 渲染逻辑复杂（需要递归）
- 与 Block 的设计不一致
- 插件扩展困难（enum 无法扩展）

### 阶段 3：Inline 完全平级（type_id）

参考 Block 设计，使用 type_id：

```rust
pub struct Inline {
    pub type_id: &'static str,
    pub data: Box<dyn InlineData>,
}

pub trait InlineData {
    fn render(&self, ctx: &mut dyn RenderContext);
    fn children(&self) -> &[Inline];
}
```

**问题**：
- 引入 InlineRenderer 导致职责不清
- 与 BlockRenderer 的关系混乱

### 阶段 4：简化设计（最终）

**关键洞察**：Inline 只是核心提供的数据结构，不是架构核心。

```
Block（trait）- 插件扩展点
    ├── 核心 Block：可选择使用 Inline
    └── 插件 Block：完全自由，不用 Inline 也可以

Inline - 核心提供的数据结构，仅核心 Block 可选使用
```

---

## 二、最终设计

### 2.1 核心原则

| 原则 | 说明 |
|------|------|
| **Block 是核心** | Block trait 是插件扩展的主要接口 |
| **Inline 是可选** | Inline 只是核心提供的数据结构，不强制使用 |
| **Renderer 自主** | 每个 BlockRenderer 自己决定如何渲染，无强制工具 |
| **完全自由** | 插件可以完全不用 Inline，自定义数据结构 |

### 2.2 数据结构

```rust
/// Block trait - 插件扩展点
pub trait Block: Send + Sync {
    fn id(&self) -> BlockId;
    fn block_type_id(&self) -> &'static str;
    fn as_any(&self) -> &dyn Any;
}

/// Inline - 核心提供的数据结构（仅核心使用）
pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Code(String),
    Link { text: String, target: String },
    Image { source: String, alt: String },
    Emoji(String),
    LineBreak,
}

/// 核心 Block 示例
pub struct ParagraphBlock {
    pub id: BlockId,
    pub inlines: Vec<Inline>,  // 使用 Inline
}

/// 插件 Block 示例 - 完全自定义
pub struct MermaidBlock {
    pub id: BlockId,
    pub source: String,  // 不用 Inline
}
```

### 2.3 Renderer 设计

```rust
/// BlockRenderer trait
pub trait BlockRenderer: Send {
    fn new(block: &dyn Block) -> Self where Self: Sized;
    fn render(&mut self, ctx: &mut dyn RenderContext);
    fn update(&mut self);
}

/// ParagraphRenderer - 自己处理 Inline
pub struct ParagraphRenderer {
    block: ParagraphBlock,
}

impl BlockRenderer for ParagraphRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        // 自己处理 Inline 渲染
        for inline in &self.block.inlines {
            match inline {
                Inline::Text(text) => ctx.label(text),
                Inline::Strong(children) => {
                    ctx.push_style(Style::Bold);
                    self.render_inlines(children, ctx);
                    ctx.pop_style();
                }
                // ... 其他类型
            }
        }
    }
}

/// MermaidRenderer - 完全自定义
pub struct MermaidRenderer {
    block: MermaidBlock,
}

impl BlockRenderer for MermaidRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        // 完全不使用 Inline
        ctx.draw_svg(&self.parse_to_svg());
    }
}
```

---

## 三、关键决策

### 3.1 为什么不用 InlineRenderer？

- **职责不清**：BlockRenderer 和 InlineRenderer 边界模糊
- **不够灵活**：每个 Block 可能有特殊的 Inline 处理需求
- **简单优先**：每个 BlockRenderer 自己实现，代码清晰

### 3.2 为什么 Inline 用 enum 而不是 type_id？

- **类型安全**：编译期检查，模式匹配 exhaustiveness
- **性能**：无运行时 downcast 开销
- **简单**：核心 Inline 类型固定，不需要插件扩展

### 3.3 为什么插件可以完全不用 Inline？

- **灵活性**：Mermaid、图表等复杂 Block 不需要 Inline 模型
- **无强制**：插件自由选择最适合的数据结构
- **一致性**：Block trait 是唯一的扩展点

---

## 四、使用场景

### 场景 1：简单文本块（Paragraph）

```rust
// 数据结构
ParagraphBlock {
    inlines: vec![
        Inline::Text("这是一段".to_string()),
        Inline::Strong(vec![Inline::Text("粗体".to_string())]),
        Inline::Text("文字。".to_string()),
    ]
}

// Renderer
ParagraphRenderer::render() {
    // 自己遍历 inlines，调用 ctx.label() 等
}
```

### 场景 2：复杂自定义块（Mermaid）

```rust
// 数据结构
MermaidBlock {
    source: "graph TD; A-->B;".to_string(),
}

// Renderer
MermaidRenderer::render() {
    // 解析 source 为 SVG
    // 直接调用 ctx.draw_svg()
    // 完全不使用 Inline
}
```

### 场景 3：混合块（YAML Frontmatter）

```rust
// 数据结构
YAMLBlock {
    title: "文档标题".to_string(),      // 纯文本字段
    meta: HashMap<...>,                  // 结构化数据
    description: vec![Inline::Text(...)]: // 可选使用 Inline
}

// Renderer
YAMLRenderer::render() {
    // 自定义布局：标题 + 表格 + 描述
    // 描述部分使用 Inline 渲染
}
```

---

## 五、与 Block 架构的关系

```
┌─────────────────────────────────────────┐
│  Block（trait）- 唯一扩展点               │
│  - 核心实现：Paragraph、Heading、Table    │
│  - 插件实现：Mermaid、Chart、Custom       │
├─────────────────────────────────────────┤
│  Inline（enum）- 核心提供，可选使用       │
│  - ParagraphBlock 使用                    │
│  - HeadingBlock 使用                      │
│  - MermaidBlock 不使用                    │
├─────────────────────────────────────────┤
│  BlockRenderer（trait）- 配套实现         │
│  - 自主决定如何渲染                       │
│  - 可选择使用 Inline 或完全自定义         │
└─────────────────────────────────────────┘
```

---

## 六、参考文档

- [BlockRenderer 架构设计](renderer-architecture-final-2026-04-19.md)
- [Block/Inline 架构讨论](block-renderer-architecture-2026-04-19.md)

---

## 七、待办事项

- [ ] 实现 Inline enum 定义
- [ ] 实现核心 Block：Paragraph、Heading、Table
- [ ] 实现配套 BlockRenderer
- [ ] 验证插件可以完全自定义 Block（不用 Inline）
