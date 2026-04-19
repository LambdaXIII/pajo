# Block 类型设计讨论

**日期**: 2026-04-19
**类型**: 架构设计决策
**状态**: 已确定

**关键词**: Block, Trait, 类型系统, SourceInfo, 内容抽象, 源文件映射

---

## 1. Block Trait 最终定义

```rust
pub trait Block: Send + Sync {
    fn id(&self) -> BlockId;
    fn source(&self) -> &SourceInfo;
    fn block_type_id(&self) -> &'static str;
    fn heading_level(&self) -> Option<u8> { None }
    fn as_any(&self) -> &dyn Any;
}
```

### 关键决策

- **Block 不包含元数据属性**：BlockMeta 已移除
- **Block 是源文件的只读抽象**：不保存运行时状态
- **SourceInfo 用于来源追溯**：支持批注定位和多文件拼接

---

## 2. 共享 Trait 设计

采用方案 C：保持具体类型，用 trait 关联

```rust
pub trait TextContent {
    fn inlines(&self) -> &[Inline];
}

pub trait RawContent {
    fn content(&self) -> &str;
}

pub trait ContainerContent {
    fn children(&self) -> &[Box<dyn Block>];
}
```

---

## 3. 具体 Block 类型详细设计

### 3.1 类型总览

| Block 类型 | 内容 Trait | 特有字段 |
|-----------|-----------|---------|
| HeadingBlock | TextContent | `level: u8` |
| ParagraphBlock | TextContent | - |
| CodeBlock | RawContent | `language: Option<String>` |
| QuoteBlock | ContainerContent | - |
| ListBlock | ContainerContent | `ordered: bool` |
| ImageBlock | - | `image_source`, `alt` |
| TableBlock | - | `headers`, `rows` |
| ThematicBreakBlock | - | - |

### 3.2 详细结构体定义

#### HeadingBlock - 标题

```rust
pub struct HeadingBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub level: u8,
    pub inlines: Vec<Inline>,
}
```

- `level`: 标题级别（1-6）
- `inlines`: 标题内容，支持富文本格式

#### ParagraphBlock - 段落

```rust
pub struct ParagraphBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub inlines: Vec<Inline>,
}
```

- `inlines`: 段落内容，支持富文本格式

#### CodeBlock - 代码块

```rust
pub struct CodeBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub language: Option<String>,
    pub content: String,
}
```

- `language`: 编程语言（如 `"rust"`, `"python"`），可选
- `content`: 原始代码内容

#### QuoteBlock - 引用块

```rust
pub struct QuoteBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub children: Vec<Box<dyn Block>>,
}
```

- `children`: 引用块内的子块

#### ListBlock - 列表

```rust
pub struct ListBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub ordered: bool,
    pub children: Vec<Box<dyn Block>>,
}
```

- `ordered`: 是否为有序列表
- `children`: 列表项

#### ImageBlock - 图片

```rust
pub struct ImageBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub image_source: String,
    pub alt: String,
}
```

- `image_source`: 图片来源（URL 或文件路径）
- `alt`: 替代文本（用于无障碍访问）

#### TableBlock - 表格

```rust
pub struct TableBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub headers: Vec<Vec<Inline>>,
    pub rows: Vec<Vec<Vec<Inline>>>,
}
```

- `headers`: 表头（每列的 Inline 内容）
- `rows`: 表格行（每行每列的 Inline 内容）

#### ThematicBreakBlock - 分隔线

```rust
pub struct ThematicBreakBlock {
    pub id: BlockId,
    pub source: SourceInfo,
}
```

- 无额外字段

---

## 4. 关键设计决策

### 4.1 折叠不是 Block 类型

**决策**：折叠是渲染器的交互能力，不是 Block 类型

**理由**：
- 折叠是 UI 层面的交互状态
- 不应污染数据模型

### 4.2 Block 不保存渲染状态

**决策**：Block 是源文件结构的抽象，不保存运行时状态

**理由**：
- 保持数据模型的纯粹性
- 状态由渲染器或状态管理层管理

### 4.3 来源追溯用 SourceInfo

**决策**：批注通过 SourceInfo（file + line_range）定位，而非 BlockId

**理由**：
- 支持多文件拼接场景
- 批注需要精确定位到源文件位置
- BlockId 可能因编辑而变化

### 4.4 抽象层次

**决策**：Block 应该足够抽象，不绑定到特定格式（Markdown）

**理由**：
- 支持多种文档格式
- 提高系统的扩展性

---

## 5. 已废弃的设计

| 废弃内容 | 原因 |
|---------|------|
| BlockMeta 结构体 | 包含 attributes, interactive, collapsed，与 Block 只读抽象理念冲突 |
| CollapsibleBlock 类型 | 折叠是渲染器能力，不是数据类型 |
| 折叠状态保存在 BlockMeta 中 | 状态应由渲染器管理 |

---

## 相关文档

- [inline-design-2026-04-19.md](./inline-design-2026-04-19.md) - Inline 设计讨论
- [renderer-architecture-final-2026-04-19.md](./renderer-architecture-final-2026-04-19.md) - 渲染器架构最终方案
- [model.md](../architecture/model.md) - 核心模型文档

---

## 后续任务

- [ ] 实现 Block trait 及具体类型
- [ ] 实现 SourceInfo 结构体
- [ ] 编写 Block 类型测试用例
