# 决策：Inline 为什么使用枚举（Enum）

**状态**: 已确定  
**日期**: 2026-04-19  
**影响范围**: 核心数据模型、行内内容渲染

---

## 问题背景

Inline 表示行内内容（如粗体、斜体、链接、代码等）。设计问题：

- Inline 是否需要支持插件扩展？
- 如何平衡类型安全与灵活性？

与 Block 不同，Inline 是**核心内部数据结构**，不是插件扩展点。

---

## 替代方案对比

### 方案 A：抽象接口（Trait）

```rust
pub trait InlineData: Send + Sync {
    fn render(&self, ctx: &mut dyn RenderContext);
    fn children(&self) -> &[Inline];
}

pub struct Inline {
    pub type_id: &'static str,
    pub data: Box<dyn InlineData>,
}
```

**优点**：
- 插件可扩展新 Inline 类型
- 与 Block 设计一致

**缺点**：
- 引入 InlineRenderer，与 BlockRenderer 职责冲突
- 运行时 downcast 开销
- 核心 Inline 类型固定，无需扩展

### 方案 B：枚举（Enum）

```rust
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
```

**优点**：
- 编译期类型安全
- 模式匹配 exhaustiveness 检查
- 无运行时开销
- 实现简单

**缺点**：
- 插件无法添加新 Inline 类型

---

## 决策：选择枚举

### 核心原因

| 因素 | 分析 |
|------|------|
| **编译期类型安全** | 模式匹配确保处理所有类型，编译器检查完整性 |
| **性能** | 无动态分发，内存布局确定，缓存友好 |
| **简单性** | 无需额外的 Trait 和 downcast 逻辑 |
| **无需扩展** | Inline 是核心内部结构，插件不直接扩展 |

### 架构定位

```mermaid
flowchart TB
    subgraph Core["核心层"]
        BT[Block Trait<br/>插件扩展点]
        IE[Inline Enum<br/>核心内部结构]
    end

    subgraph Blocks["Block 实现"]
        HB[HeadingBlock]
        PB[ParagraphBlock]
    end

    subgraph Renderers["渲染器"]
        PR[ParagraphRenderer<br/>处理 Inline]
        MR[MermaidRenderer<br/>不用 Inline]
    end

    BT -.-> HB
    BT -.-> PB
    HB --> IE
    PB --> IE
    IE -.-> PR
    PR -.-> MR
```

关键洞察：**Inline 只是核心提供的数据结构，不是架构核心**。

- Block Trait 是唯一的插件扩展点
- 插件 Block 可自由选择是否使用 Inline
- 渲染器自主决定如何渲染，无强制工具

---

## 权衡与代价

### 接受的限制

| 限制 | 说明 |
|------|------|
| 插件无法添加 Inline 类型 | 有意为之，保持核心 Inline 稳定 |
| 嵌套结构复杂 | 使用递归处理，代码清晰 |

### 与 Block 的对比

| 特性 | Block | Inline |
|------|-------|--------|
| 类型系统 | Trait（抽象接口） | Enum（枚举） |
| 扩展性 | 插件可扩展 | 核心固定 |
| 类型安全 | 运行时检查 | 编译期检查 |
| 性能 | 动态分发 | 静态分发 |
| 角色 | 架构核心扩展点 | 核心内部数据结构 |

---

## 使用场景

### 场景 1：核心 Block 使用 Inline

```rust
pub struct ParagraphBlock {
    pub id: BlockId,
    pub inlines: Vec<Inline>,
}

// ParagraphRenderer 自己处理 Inline
impl BlockRenderer for ParagraphRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        for inline in &self.block.inlines {
            match inline {
                Inline::Text(text) => ctx.label(text),
                Inline::Strong(children) => { /* ... */ }
                // ... 其他类型
            }
        }
    }
}
```

### 场景 2：插件 Block 不用 Inline

```rust
pub struct MermaidBlock {
    pub id: BlockId,
    pub source: String,  // 不用 Inline
}

impl BlockRenderer for MermaidRenderer {
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        // 直接解析 source 为 SVG，完全不使用 Inline
        ctx.draw_svg(&self.parse_to_svg());
    }
}
```

---

## 相关决策

- [why-block-trait.md](./why-block-trait.md) - Block 为何使用抽象接口
- [plugin-lifecycle.md](./plugin-lifecycle.md) - 插件生命周期设计

---

## 结论

Inline 使用枚举是因为它是**核心内部数据结构**，不需要插件扩展。枚举提供编译期类型安全、更好性能和更简单的实现，符合"简单优先"的设计原则。

Block 与 Inline 采用不同策略，体现了分层设计的思想：扩展点用 Trait，内部结构用 Enum。
