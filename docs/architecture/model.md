# 数据模型

本文档描述 Pajo 的核心数据模型。详细定义见 [内置数据结构](built-in-types.md)。

---

## Block Trait

Block 是插件扩展的主要接口，表示文档内容的基本单元。

### 定义

```rust
pub trait Block: Send + Sync {
    fn id(&self) -> BlockId;
    fn source(&self) -> &SourceInfo;
    fn block_type_id(&self) -> &'static str;
    fn heading_level(&self) -> Option<u8> { None }
    fn as_any(&self) -> &dyn Any;
}
```

### 方法说明

| 方法 | 返回类型 | 说明 |
|------|---------|------|
| `id()` | `BlockId` | 块的唯一标识符 |
| `source()` | `&SourceInfo` | 块的原始来源信息 |
| `block_type_id()` | `&'static str` | 块类型标识符 |
| `heading_level()` | `Option<u8>` | 标题级别（仅标题块有值） |
| `as_any()` | `&dyn Any` | 支持向下转型为具体类型 |

### 设计原则

- **只读抽象**：Block 是源文件的只读抽象，不保存运行时状态
- **来源追溯**：通过 SourceInfo 支持批注定位和多文件拼接
- **可扩展**：插件可通过 Block trait 定义新的块类型

---

## 共享 Trait

提取块间的共同行为，简化类型判断和数据访问。

| Trait | 方法 | 适用 Block |
|-------|------|-----------|
| `TextContent` | `inlines() -> &[Inline]` | Heading, Paragraph |
| `RawContent` | `content() -> &str` | Code |
| `ContainerContent` | `children() -> &[Box<dyn Block>]` | Quote, List, ListItem |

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

## 核心 Block 类型

Pajo 内置 9 种核心 Block 类型：

| Block 类型 | 内容 Trait | 特有字段 | block_type_id |
|-----------|-----------|---------|---------------|
| HeadingBlock | TextContent | `level: u8` | `"heading"` |
| ParagraphBlock | TextContent | - | `"paragraph"` |
| CodeBlock | RawContent | `language: Option<String>` | `"code"` |
| QuoteBlock | ContainerContent | - | `"quote"` |
| ListBlock | ContainerContent | `ordered: bool`, `start: usize` | `"list"` |
| ListItemBlock | ContainerContent | `marker`, `checked` | `"list_item"` |
| ImageBlock | - | `source`, `alt`, `title` | `"image"` |
| TableBlock | - | `headers`, `rows`, `alignments` | `"table"` |
| ThematicBreakBlock | - | - | `"thematic_break"` |
| ErrorBlock | - | `summary`, `detail` | `"error"` |

详细结构定义见 [内置数据结构 - Block 类型](built-in-types.md#核心-block-类型)。

---

## Inline Enum

Inline 是核心提供的数据结构，表示行内富文本内容。

### 定义

```rust
pub enum Inline {
    Text { content: String, format: TextFormat },
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Strikethrough(Vec<Inline>),
    Code(String),
    Link { text: String, target: LinkTarget },
    Image { source: ImageSource, alt: String },
    Emoji(String),
    LineBreak,
    SoftBreak,
}
```

### 变体说明

| 变体 | 嵌套支持 | 说明 |
|------|---------|------|
| `Text` | 否 | 带格式的文本 |
| `Strong` | **是** | 粗体 |
| `Emphasis` | **是** | 斜体 |
| `Strikethrough` | **是** | 删除线 |
| `Code` | 否 | 行内代码 |
| `Link` | 否 | 超链接 |
| `Image` | 否 | 行内图片 |
| `Emoji` | 否 | 表情符号 |
| `LineBreak` | 否 | 硬换行 |
| `SoftBreak` | 否 | 软换行 |

详细定义见 [内置数据结构 - Inline Enum](built-in-types.md#inline-enum)。

---

## 辅助类型

### BlockId

```rust
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(pub Uuid);
```

运行时生成的 UUID，用于标识块实例。每次解析文档时重新生成，不持久化。

### SourceInfo

```rust
pub struct SourceInfo {
    pub file: PathBuf,
    pub line_range: Range<usize>,
    pub provider: PluginId,
    pub parser: PluginId,
}
```

记录 Block 的原始来源，用于批注定位和多文件拼接。

### ImageSource

```rust
pub enum ImageSource {
    Path(PathBuf),
    Url(String),
    Data(Vec<u8>),
}
```

图片资源的来源类型。

### LinkTarget

```rust
pub enum LinkTarget {
    Internal(BlockId),
    External(String),
    File(PathBuf),
}
```

链接目标类型。

详细定义见 [内置数据结构 - 辅助类型](built-in-types.md#辅助类型)。

---

## Document

```rust
pub struct Document {
    pub blocks: Vec<Box<dyn Block>>,
}
```

Document 是块的容器，代表阅读区域显示的内容。可以来源于单个文件，也可以由多个文件拼接而成。

---

## 相关文档

- [内置数据结构](built-in-types.md) - Block 和 Inline 详细定义
- [渲染系统](render.md) - BlockRenderer 基础架构
- [插件系统](plugin.md) - 插件扩展点
