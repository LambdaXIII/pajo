# 内置数据结构

本文档描述 Pajo 核心提供的内置 Block 类型和 Inline 数据结构。

---

## 概述

Pajo 采用**核心极简**设计，核心只提供基础设施，所有业务功能通过插件实现。内置数据结构包括：

- **Block Trait**：所有块的基础接口
- **共享 Trait**：提取块间的共同行为
- **核心 Block 类型**：9 种内置块类型
- **Inline Enum**：行内富文本元素

```mermaid
graph TB
    subgraph "Block Trait 体系"
        Block[Block Trait]
        TextContent[TextContent Trait]
        RawContent[RawContent Trait]
        ContainerContent[ContainerContent Trait]

        Block --> TextContent
        Block --> RawContent
        Block --> ContainerContent
    end

    subgraph "核心 Block 类型"
        Heading[HeadingBlock]
        Paragraph[ParagraphBlock]
        Code[CodeBlock]
        Quote[QuoteBlock]
        List[ListBlock]
        ListItem[ListItemBlock]
        Image[ImageBlock]
        Table[TableBlock]
        ThematicBreak[ThematicBreakBlock]
    end

    TextContent -.实现.-> Heading
    TextContent -.实现.-> Paragraph
    RawContent -.实现.-> Code
    ContainerContent -.实现.-> Quote
    ContainerContent -.实现.-> List
    ContainerContent -.实现.-> ListItem
```

---

## Block Trait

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

### 设计理由

- **Send + Sync**：支持跨线程安全传递
- **block_type_id**：使用字符串标识符，便于插件扩展自定义块类型
- **heading_level 默认实现**：非标题块无需重复实现

---

## 共享 Trait

提取块间的共同行为，简化类型判断和数据访问。

```mermaid
graph LR
    subgraph "共享 Trait"
        TextContent["TextContent<br/>inlines() -> &[Inline]"]
        RawContent["RawContent<br/>content() -> &str"]
        ContainerContent["ContainerContent<br/>children() -> &[Box<dyn Block>]"]
    end

    Heading[HeadingBlock] -.-> TextContent
    Paragraph[ParagraphBlock] -.-> TextContent
    Code[CodeBlock] -.-> RawContent
    Quote[QuoteBlock] -.-> ContainerContent
    List[ListBlock] -.-> ContainerContent
    ListItem[ListItemBlock] -.-> ContainerContent
```

### Trait 定义

| Trait | 方法 | 适用 Block |
|-------|------|-----------|
| `TextContent` | `inlines() -> &[Inline]` | Heading, Paragraph |
| `RawContent` | `content() -> &str` | Code |
| `ContainerContent` | `children() -> &[Box<dyn Block>]` | Quote, List, ListItem |

### 设计理由

- **统一访问接口**：通过 Trait 判断块是否包含文本/原始内容/子块
- **避免运行时检查**：编译期类型安全
- **便于渲染器处理**：渲染器可针对不同 Trait 实现通用逻辑

---

## 核心 Block 类型

### 类型总览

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

---

## 详细结构体设计

### HeadingBlock

```rust
pub struct HeadingBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub level: u8,        // 1-6
    pub inlines: Vec<Inline>,
}
```

**字段说明**：
- `level`：标题级别，范围 1-6
- `inlines`：标题内容，支持富文本

---

### ParagraphBlock

```rust
pub struct ParagraphBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub inlines: Vec<Inline>,
}
```

**字段说明**：
- `inlines`：段落内容，支持富文本

---

### CodeBlock

```rust
pub struct CodeBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub language: Option<String>,
    pub content: String,
}
```

**字段说明**：
- `language`：代码语言标识符（如 `"rust"`, `"python"`）
- `content`：原始代码内容

**设计理由**：
- 代码块保持原始内容，不解析为 Inline
- 语言标识符用于语法高亮

---

### QuoteBlock

```rust
pub struct QuoteBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub children: Vec<Box<dyn Block>>,
}
```

**字段说明**：
- `children`：引用块内的子块

---

### ListBlock

```rust
pub struct ListBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub ordered: bool,
    pub start: usize,
    pub children: Vec<Box<dyn Block>>,  // ListItemBlock
}
```

**字段说明**：
- `ordered`：是否为有序列表
- `start`：有序列表起始序号
- `children`：列表项（ListItemBlock）

---

### ListItemBlock

```rust
pub struct ListItemBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub marker: ListItemMarker,
    pub checked: Option<bool>,
    pub children: Vec<Box<dyn Block>>,
}
```

**字段说明**：
- `marker`：列表项标记（圆点或数字）
- `checked`：任务列表的勾选状态（`None` 表示非任务列表）
- `children`：列表项内容

---

### ImageBlock

```rust
pub struct ImageBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub source: ImageSource,
    pub alt: String,
    pub title: Option<String>,
}
```

**字段说明**：
- `source`：图片来源（路径/URL/数据）
- `alt`：替代文本
- `title`：可选标题

---

### TableBlock

```rust
pub struct TableBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub headers: Vec<TableCell>,
    pub rows: Vec<Vec<TableCell>>,
    pub alignments: Vec<ColumnAlignment>,
}
```

**字段说明**：
- `headers`：表头单元格
- `rows`：数据行
- `alignments`：列对齐方式

---

### ThematicBreakBlock

```rust
pub struct ThematicBreakBlock {
    pub id: BlockId,
    pub source: SourceInfo,
}
```

**说明**：水平分割线，无额外字段。

---

### ErrorBlock

```rust
pub struct ErrorBlock {
    pub id: BlockId,
    pub source: SourceInfo,
    pub summary: String,
    pub detail: String,
}
```

**字段说明**：
- `summary`：错误摘要，默认显示的一行提示
- `detail`：错误详情，点击展开后显示的详细信息

**设计理由**：
- 解析器遇到暂时不支持的语法时，生成 ErrorBlock 保证文档结构完整性
- 提供摘要和详情两个字段，便于用户理解问题
- 渲染为可展开的错误提示，点击后查看详情

---

## Inline Enum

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

### 类型关系

```mermaid
graph TB
    Inline[Inline Enum]

    Text["Text<br/>content + format"]
    Strong["Strong<br/>Vec&lt;Inline&gt;"]
    Emphasis["Emphasis<br/>Vec&lt;Inline&gt;"]
    Strikethrough["Strikethrough<br/>Vec&lt;Inline&gt;"]
    Code["Code<br/>String"]
    Link["Link<br/>text + target"]
    Image["Image<br/>source + alt"]
    Emoji["Emoji<br/>String"]
    LineBreak["LineBreak"]
    SoftBreak["SoftBreak"]

    Inline --> Text
    Inline --> Strong
    Inline --> Emphasis
    Inline --> Strikethrough
    Inline --> Code
    Inline --> Link
    Inline --> Image
    Inline --> Emoji
    Inline --> LineBreak
    Inline --> SoftBreak

    Strong -.可嵌套.-> Inline
    Emphasis -.可嵌套.-> Inline
    Strikethrough -.可嵌套.-> Inline
```

### 变体说明

| 变体 | 说明 | 嵌套支持 |
|------|------|---------|
| `Text` | 纯文本，带格式 | 否 |
| `Strong` | 粗体 | 是 |
| `Emphasis` | 斜体 | 是 |
| `Strikethrough` | 删除线 | 是 |
| `Code` | 行内代码 | 否 |
| `Link` | 超链接 | 否 |
| `Image` | 行内图片 | 否 |
| `Emoji` | 表情符号 | 否 |
| `LineBreak` | 硬换行 | 否 |
| `SoftBreak` | 软换行 | 否 |

---

## TextFormat 结构

```rust
pub struct TextFormat {
    pub color: Option<String>,
    pub background: Option<String>,
    pub font_size: Option<u16>,
    pub font_family: Option<String>,
    pub underline: bool,
    pub superscript: bool,
    pub subscript: bool,
}
```

**字段说明**：

| 字段 | 类型 | 说明 |
|------|------|------|
| `color` | `Option<String>` | 文本颜色 |
| `background` | `Option<String>` | 背景色 |
| `font_size` | `Option<u16>` | 字号 |
| `font_family` | `Option<String>` | 字体 |
| `underline` | `bool` | 下划线 |
| `superscript` | `bool` | 上标 |
| `subscript` | `bool` | 下标 |

---

## 辅助类型

### BlockId

```rust
pub struct BlockId(Uuid);
```

**说明**：运行时生成的 UUID，用于标识块实例。每次解析文档时重新生成，不持久化。

---

### SourceInfo

```rust
pub struct SourceInfo {
    pub file: PathBuf,
    pub line_range: Range<usize>,
    pub provider: PluginId,
    pub parser: PluginId,
}
```

**字段说明**：

| 字段 | 说明 |
|------|------|
| `file` | 源文件路径 |
| `line_range` | 行号范围 |
| `provider` | 资源提供者插件 |
| `parser` | 解析器插件 |

---

### ImageSource

```rust
pub enum ImageSource {
    Path(PathBuf),
    Url(String),
    Data(Vec<u8>),
}
```

**变体说明**：

| 变体 | 说明 |
|------|------|
| `Path` | 本地文件路径 |
| `Url` | 网络地址 |
| `Data` | 内嵌数据 |

---

### LinkTarget

```rust
pub enum LinkTarget {
    Internal(BlockId),
    External(String),
    File(PathBuf),
}
```

**变体说明**：

| 变体 | 说明 |
|------|------|
| `Internal` | 文档内跳转（锚点） |
| `External` | 外部 URL |
| `File` | 本地文件 |

---

### ListItemMarker

```rust
pub enum ListItemMarker {
    Bullet(char),
    Number(usize),
}
```

**变体说明**：

| 变体 | 说明 |
|------|------|
| `Bullet` | 无序列表标记（如 `*`, `-`, `+`） |
| `Number` | 有序列表序号 |

---

### ColumnAlignment

```rust
pub enum ColumnAlignment {
    Left,
    Center,
    Right,
    None,
}
```

**说明**：表格列对齐方式。

---

### TableCell

```rust
pub struct TableCell {
    pub inlines: Vec<Inline>,
}
```

**说明**：表格单元格，包含行内富文本。

---

## 设计原则

### 1. 只读抽象

Block 是源文件的只读抽象，不保存运行时状态。

**理由**：
- 解耦数据模型与渲染状态
- 支持多次渲染同一文档
- 简化状态管理

### 2. 编译期类型安全

Inline 使用 enum 而非 trait object。

**理由**：
- 编译期保证类型安全
- 避免运行时类型检查开销
- 模式匹配更清晰

### 3. 支持嵌套

`Strong`、`Emphasis`、`Strikethrough` 使用 `Vec<Inline>` 支持嵌套。

**示例**：

```rust
// **粗体中的*斜体*文本**
Strong(vec![
    Inline::Text { content: "粗体中的".into(), format: TextFormat::default() },
    Inline::Emphasis(vec![
        Inline::Text { content: "斜体".into(), format: TextFormat::default() }
    ]),
    Inline::Text { content: "文本".into(), format: TextFormat::default() },
])
```

### 4. 来源追踪

每个块携带 `SourceInfo`，支持多文件拼接时的来源追踪。

**用途**：
- 错误定位
- 跳转到源文件
- 调试支持

---

## 相关文档

- [数据模型](model.md)
- [插件系统](plugin.md)
- [渲染系统](render.md)
