# 决策：Block 为什么使用抽象接口（Trait）

**状态**: 已确定  
**日期**: 2026-04-19  
**影响范围**: 核心数据模型、插件系统

---

## 问题背景

Pajo 需要支持多种文档格式（Markdown、Org-mode、reStructuredText 等），并允许插件定义自定义块类型。核心问题：

- 如何设计 Block 类型系统，既能表达丰富的文档结构，又能支持插件扩展？
- 如何处理不同格式特有的块类型（如 Markdown 的 YAML Frontmatter、Org 的 Drawers）？

---

## 替代方案对比

### 方案 A：枚举（Enum）

```rust
pub enum Block {
    Heading { level: u8, content: Vec<Inline> },
    Paragraph { content: Vec<Inline> },
    Code { language: Option<String>, content: String },
    // ... 更多类型
}
```

**优点**：
- 编译期类型安全
- 模式匹配 exhaustiveness 检查
- 内存布局紧凑

**缺点**：
- 无法扩展：插件无法添加新类型
- 核心与格式耦合：每新增一种格式，核心枚举需修改
- 违背"核心极简"原则

### 方案 B：抽象接口（Trait）

```rust
pub trait Block: Send + Sync {
    fn id(&self) -> BlockId;
    fn source(&self) -> &SourceInfo;
    fn block_type_id(&self) -> &'static str;
    fn as_any(&self) -> &dyn Any;
}
```

**优点**：
- 完全可扩展：插件自由实现
- 核心与格式解耦：新格式通过插件实现
- 符合"能力外延"设计理念

**缺点**：
- 运行时类型检查（需 downcast）
- 动态分发开销
- 模式匹配需手动实现

---

## 决策：选择抽象接口

### 核心原因

| 因素 | 分析 |
|------|------|
| **插件扩展** | Trait 允许插件定义任意 Block 类型，无需修改核心代码 |
| **多格式支持** | 每种格式作为独立插件实现，核心保持通用 |
| **解耦渲染** | Block 只描述数据，渲染逻辑在 BlockRenderer 中实现 |
| **渐进式支持** | 核心提供常用 Block，插件补充专用类型 |

### 架构契合度

```mermaid
flowchart TB
    subgraph Core["核心层"]
        BT[Block Trait<br/>抽象接口]
        SI[SourceInfo<br/>来源追溯]
    end

    subgraph BuiltIn["核心内置"]
        HB[HeadingBlock]
        PB[ParagraphBlock]
        CB[CodeBlock]
    end

    subgraph Plugins["插件扩展"]
        MB[MermaidBlock<br/>图表插件]
        YB[YAMLBlock<br/>Frontmatter]
        XB[自定义块]
    end

    BT --> HB
    BT --> PB
    BT --> CB
    BT -.-> MB
    BT -.-> YB
    BT -.-> XB

    HB --> SI
    PB --> SI
    MB --> SI
```

---

## 权衡与代价

### 接受的代价

| 代价 | 缓解措施 |
|------|----------|
| 运行时 downcast | 使用 `as_any()` + `downcast_ref`，仅在渲染路径使用 |
| 动态分发开销 | 渲染是 IO 密集型，此开销可忽略 |
| 模式匹配繁琐 | 核心 Block 提供共享 Trait（如 `TextContent`）简化处理 |

### 共享 Trait 设计

为减少重复 downcast，核心提供能力 Trait：

```rust
pub trait TextContent {
    fn inlines(&self) -> &[Inline];
}

pub trait ContainerContent {
    fn children(&self) -> &[Box<dyn Block>];
}
```

渲染器可按能力处理，无需关心具体类型：

```rust
// 处理所有含文本的 Block
if let Some(text_block) = block.as_any().downcast_ref::<dyn TextContent>() {
    render_inlines(text_block.inlines());
}
```

---

## 相关决策

- [why-inline-enum.md](./why-inline-enum.md) - Inline 为何使用枚举
- [plugin-lifecycle.md](./plugin-lifecycle.md) - 插件生命周期设计

---

## 结论

Block 使用抽象接口（Trait）是支持插件扩展的必要选择。虽然牺牲了部分编译期类型安全，但换来了架构的开放性和可扩展性，符合 Pajo "核心极简，能力外延"的设计理念。
