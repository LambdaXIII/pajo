# 数据模型

本文档描述 Pajo 的核心数据模型，定义文档内容的抽象表示。

---

## 概述

Pajo 采用**核心极简**设计，核心数据模型包括：

- **Block Trait**：文档内容的基本单元抽象接口
- **Document**：块的容器
- **Inline**：行内富文本元素
- **SourceInfo**：来源追踪信息

```mermaid
graph TB
    Document[Document<br/>文档容器]
    Block[Block Trait<br/>块抽象接口]
    Inline[Inline Enum<br/>行内元素]
    SourceInfo[SourceInfo<br/>来源信息]

    Document -->|"Vec<Block>"| Block
    Block -->|"携带"| SourceInfo
    Block -->|"包含"| Inline

    subgraph "内置 Block 类型"
        Heading[HeadingBlock]
        Paragraph[ParagraphBlock]
        Code[CodeBlock]
        Quote[QuoteBlock]
        List[ListBlock]
        Image[ImageBlock]
        Table[TableBlock]
    end

    Block -.实现.-> Heading
    Block -.实现.-> Paragraph
    Block -.实现.-> Code
    Block -.实现.-> Quote
    Block -.实现.-> List
    Block -.实现.-> Image
    Block -.实现.-> Table
```

---

## Block Trait

Block 是文档内容的基本单元，定义为抽象接口（Trait）。

### 为什么是抽象接口？

**设计原因**：

1. **插件扩展**：核心不预设所有块类型，插件可定义自定义块（如数学公式、图表、嵌入内容）
2. **多格式支持**：不同解析器可生成不同块类型，核心无需修改
3. **解耦渲染**：渲染器通过 trait 方法访问块，不依赖具体类型
4. **来源追踪**：每个块携带 SourceInfo，支持多文件拼接和批注定位

### 接口定义

```
trait Block:
    id() -> BlockId              // 唯一标识符
    source() -> SourceInfo       // 来源信息
    block_type_id() -> String    // 类型标识符（如 "heading", "code"）
    heading_level() -> Option<u8> // 标题级别（可选）
    as_any() -> Any              // 支持向下转型
```

### 核心方法说明

| 方法 | 说明 |
|------|------|
| `id()` | 运行时生成的 UUID，用于标识块实例 |
| `source()` | 记录块的原始来源（文件、行号、解析器） |
| `block_type_id()` | 字符串标识符，便于插件扩展自定义类型 |
| `heading_level()` | 仅标题块返回级别（1-6），其他块返回空 |
| `as_any()` | 支持向下转型为具体类型，便于类型判断 |

### 设计原则

- **只读抽象**：Block 是源文件的只读表示，不保存运行时状态
- **来源追溯**：通过 SourceInfo 支持批注定位和多文件拼接
- **可扩展**：插件可通过 Block trait 定义新的块类型

---

## 共享 Trait

提取块间的共同行为，简化类型判断和数据访问。

```mermaid
graph LR
    subgraph "共享 Trait"
        TextContent["TextContent<br/>inlines()"]
        RawContent["RawContent<br/>content()"]
        ContainerContent["ContainerContent<br/>children()"]
    end

    Heading[HeadingBlock] -.实现.-> TextContent
    Paragraph[ParagraphBlock] -.实现.-> TextContent
    Code[CodeBlock] -.实现.-> RawContent
    Quote[QuoteBlock] -.实现.-> ContainerContent
    List[ListBlock] -.实现.-> ContainerContent
```

| Trait | 方法 | 适用 Block |
|-------|------|-----------|
| `TextContent` | `inlines() -> [Inline]` | Heading, Paragraph |
| `RawContent` | `content() -> String` | Code |
| `ContainerContent` | `children() -> [Block]` | Quote, List, ListItem |

**设计理由**：
- 统一访问接口，避免运行时类型检查
- 渲染器可针对不同 Trait 实现通用逻辑
- 编译期类型安全

---

## 内置 Block 类型

Pajo 内置 10 种核心 Block 类型：

| Block 类型 | 内容 Trait | 特有字段 | 说明 |
|-----------|-----------|---------|------|
| HeadingBlock | TextContent | `level: u8` | 1-6级标题 |
| ParagraphBlock | TextContent | - | 段落 |
| CodeBlock | RawContent | `language: String?` | 代码块，保持原始内容 |
| QuoteBlock | ContainerContent | - | 引用块 |
| ListBlock | ContainerContent | `ordered: bool` | 有序/无序列表 |
| ListItemBlock | ContainerContent | `checked: bool?` | 列表项，支持任务列表 |
| ImageBlock | - | `source`, `alt` | 图片块 |
| TableBlock | - | `headers`, `rows` | 表格块 |
| ThematicBreakBlock | - | - | 分隔线 |
| ErrorBlock | - | `summary`, `detail` | 错误块，解析降级用 |

**设计要点**：
- CodeBlock 保持原始内容不解析，语言标识符用于语法高亮
- ErrorBlock 用于解析器遇到不支持的语法时，保证文档结构完整性

详细 Block 类型定义请参考 [Block 类型设计](../implementation/block-types.md)。

---

## Inline Enum

Inline 是行内富文本元素，使用枚举定义。

```mermaid
graph TB
    Inline[Inline Enum]

    Text["Text<br/>content + format"]
    Strong["Strong<br/>[Inline]"]
    Emphasis["Emphasis<br/>[Inline]"]
    Strikethrough["Strikethrough<br/>[Inline]"]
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

### 定义

```
enum Inline:
    Text { content: String, format: TextFormat }
    Strong([Inline])              // 粗体，支持嵌套
    Emphasis([Inline])            // 斜体，支持嵌套
    Strikethrough([Inline])       // 删除线，支持嵌套
    Code(String)                  // 行内代码
    Link { text: String, target: LinkTarget }
    Image { source: ImageSource, alt: String }
    Emoji(String)
    LineBreak                     // 硬换行
    SoftBreak                     // 软换行
```

### 嵌套示例

```
// **粗体中的*斜体*文本**
Strong([
    Text { content: "粗体中的", format: default },
    Emphasis([
        Text { content: "斜体", format: default }
    ]),
    Text { content: "文本", format: default }
])
```

**设计理由**：
- 使用枚举而非 trait object，编译期保证类型安全
- `Strong`、`Emphasis`、`Strikethrough` 使用数组支持嵌套
- 模式匹配更清晰，避免运行时类型检查开销

---

## Document

```
struct Document:
    blocks: [Block]    // 块的有序集合
```

Document 是块的容器，代表阅读区域显示的内容。可以来源于单个文件，也可以由多个文件拼接而成。

---

## SourceInfo

```
struct SourceInfo:
    file: Path              // 源文件路径
    line_range: Range<usize> // 行号范围
    provider: PluginId      // 资源提供者插件
    parser: PluginId        // 解析器插件
```

记录 Block 的原始来源，用于：
- **批注定位**：将批注关联到源文件的具体位置
- **多文件拼接**：追踪每个块的来源文件
- **错误定位**：提供精确的错误位置信息
- **跳转功能**：支持从块跳转到源文件

---

## 辅助类型

| 类型 | 定义 | 说明 |
|------|------|------|
| **BlockId** | `struct BlockId(Uuid)` | 运行时生成的唯一标识符 |
| **ImageSource** | `enum { Path, Url, Data }` | 图片来源：本地文件、网络地址、内嵌数据 |
| **LinkTarget** | `enum { Internal, External, File }` | 链接目标：文档内、外部URL、本地文件 |

详细辅助类型定义请参考 [Block 类型设计](../implementation/block-types.md)。

---

## 设计原则总结

| 原则 | 说明 |
|------|------|
| **只读抽象** | Block 是源文件的只读表示，不保存运行时状态 |
| **编译期类型安全** | Inline 使用枚举而非 trait object |
| **支持嵌套** | `Strong`、`Emphasis` 等使用数组支持嵌套 |
| **来源追踪** | 每个块携带 SourceInfo，支持多文件拼接 |
| **插件扩展** | Block 是抽象接口，插件可定义自定义块类型 |

---

**父文档**: [文档索引](../INDEX.md) > [架构设计](../INDEX.md#架构设计) > [架构概览](overview.md)

**相关文档**:
- [架构概览](overview.md) - 系统整体架构
- [核心概念](../concepts/core-concepts.md) - Block、Document、Plugin 等核心概念
- [内置数据结构](built-in-types.md) - 内置 Block 类型详解
- [插件系统架构](plugin-system.md) - 插件扩展点
- [渲染系统](render-system.md) - BlockRenderer 基础架构
- [事件系统](event-system.md) - 事件处理机制
- [术语表](../glossary.md) - 标准术语定义
