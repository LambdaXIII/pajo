# Block 类型设计文档

本文档详细说明 Pajo 内置 Block 类型的设计，包括设计目的、核心字段、特征说明和使用场景。

---

## 概述

### 类型层次结构

```mermaid
graph TB
    subgraph "Block Trait 体系"
        Block["Block Trait<br/>基础接口"]
        TextContent["TextContent Trait<br/>富文本内容"]
        RawContent["RawContent Trait<br/>原始内容"]
        ContainerContent["ContainerContent Trait<br/>容器内容"]

        Block --> TextContent
        Block --> RawContent
        Block --> ContainerContent
    end

    subgraph "文本内容块"
        Heading["HeadingBlock<br/>标题"]
        Paragraph["ParagraphBlock<br/>段落"]
    end

    subgraph "原始内容块"
        Code["CodeBlock<br/>代码块"]
    end

    subgraph "容器块"
        Quote["QuoteBlock<br/>引用"]
        List["ListBlock<br/>列表"]
        ListItem["ListItemBlock<br/>列表项"]
    end

    subgraph "独立块"
        Image["ImageBlock<br/>图片"]
        Table["TableBlock<br/>表格"]
        Break["ThematicBreakBlock<br/>分隔线"]
        Error["ErrorBlock<br/>错误"]
    end

    TextContent -.实现.-> Heading
    TextContent -.实现.-> Paragraph
    RawContent -.实现.-> Code
    ContainerContent -.实现.-> Quote
    ContainerContent -.实现.-> List
    ContainerContent -.实现.-> ListItem
```

### 类型分类

| 分类 | Block 类型 | 说明 |
|------|-----------|------|
| 文本内容 | Heading, Paragraph | 包含富文本 Inline 元素 |
| 原始内容 | Code | 保持原始字符串，不解析 |
| 容器 | Quote, List, ListItem | 包含子 Block |
| 独立 | Image, Table, ThematicBreak, Error | 自包含数据 |

---

## 基础 Trait

### Block Trait

所有 Block 类型实现的基础接口：

```
trait Block:
    id() -> BlockId              // 唯一标识符
    source() -> SourceInfo       // 来源信息
    block_type_id() -> String    // 类型标识符
    heading_level() -> Option<u8> // 标题级别
    as_any() -> Any              // 支持向下转型
```

### 共享 Trait

| Trait | 方法 | 说明 |
|-------|------|------|
| `TextContent` | `inlines() -> [Inline]` | 获取富文本内容 |
| `RawContent` | `content() -> String` | 获取原始内容 |
| `ContainerContent` | `children() -> [Block]` | 获取子块 |

---

## 文本内容块

### HeadingBlock（标题）

**设计目的**：表示文档标题层级结构，支持目录生成和导航。

**核心字段**：

```
struct HeadingBlock:
    id: BlockId
    source: SourceInfo
    level: u8              // 1-6，表示 h1-h6
    inlines: [Inline]      // 标题内容，支持富文本
```

**特征说明**：

- `level` 范围 1-6，对应 HTML h1-h6
- 内容使用 Inline 数组，支持加粗、斜体、链接等格式
- 通过 `heading_level()` 方法暴露级别信息

**使用场景**：

```markdown
# 一级标题
## 二级标题 **加粗**
### 三级标题 [链接](url)
```

---

### ParagraphBlock（段落）

**设计目的**：表示普通文本段落，文档的基本组成单元。

**核心字段**：

```
struct ParagraphBlock:
    id: BlockId
    source: SourceInfo
    inlines: [Inline]      // 段落内容
```

**特征说明**：

- 最基础的文本块类型
- 内容支持完整的 Inline 格式
- 渲染时自动处理换行和间距

**使用场景**：

```markdown
这是一个普通段落，包含**加粗**和*斜体*文本。

这是另一个段落，支持[链接](https://example.com)。
```

---

## 原始内容块

### CodeBlock（代码块）

**设计目的**：展示源代码，保持原始格式，支持语法高亮。

**核心字段**：

```
struct CodeBlock:
    id: BlockId
    source: SourceInfo
    language: String?      // 编程语言标识
    content: String        // 原始代码内容
```

**特征说明**：

- 内容保持原始字符串，不解析为 Inline
- `language` 用于语法高亮（如 "rust", "python"）
- 实现 `RawContent` trait

**使用场景**：

````markdown
```rust
fn main() {
    println!("Hello, Pajo!");
}
```

```python
# 无语言标识
print("Hello")
```
````

---

## 容器块

### QuoteBlock（引用块）

**设计目的**：表示引用内容，可嵌套其他块。

**核心字段**：

```
struct QuoteBlock:
    id: BlockId
    source: SourceInfo
    children: [Block]      // 引用的内容块
```

**特征说明**：

- 实现 `ContainerContent` trait
- 可包含任意 Block 类型（段落、列表、代码块等）
- 支持嵌套引用

**使用场景**：

```markdown
> 这是一段引用。
> 
> 引用中的**加粗**文本。
> 
> > 嵌套引用
```

---

### ListBlock（列表）

**设计目的**：表示有序或无序列表。

**核心字段**：

```
struct ListBlock:
    id: BlockId
    source: SourceInfo
    ordered: bool          // true=有序, false=无序
    start: usize           // 有序列表起始序号
    children: [Block]      // ListItemBlock
```

**特征说明**：

- `ordered` 区分有序/无序列表
- `start` 控制有序列表起始数字
- 子项必须是 `ListItemBlock`

**使用场景**：

```markdown
- 无序项 1
- 无序项 2
  - 嵌套项

1. 有序项 1
2. 有序项 2
5. 从 5 开始的有序项
```

---

### ListItemBlock（列表项）

**设计目的**：表示列表中的单个项目，支持任务列表。

**核心字段**：

```
struct ListItemBlock:
    id: BlockId
    source: SourceInfo
    marker: ListItemMarker // 标记类型
    checked: bool?         // 任务列表状态
    children: [Block]      // 列表项内容
```

**特征说明**：

- `marker` 记录原始标记（`-`, `*`, `+` 或数字）
- `checked` 用于任务列表：`Some(true)` 勾选，`Some(false)` 未勾选，`None` 非任务
- 可包含多个 Block（段落、代码块等）

**使用场景**：

```markdown
- [x] 已完成任务
- [ ] 未完成任务
- 普通列表项

1. 有序列表项
   多行内容
```

---

## 独立块

### ImageBlock（图片）

**设计目的**：显示图片资源，支持多种图片来源。

**核心字段**：

```
struct ImageBlock:
    id: BlockId
    source: SourceInfo
    image_source: ImageSource  // 图片来源
    alt: String                 // 替代文本
    title: String?              // 可选标题
```

**特征说明**：

- `image_source` 支持路径、URL、内嵌数据
- `alt` 用于无障碍访问和图片加载失败时显示
- `title` 鼠标悬停时显示

**使用场景**：

```markdown
![替代文本](image.png "标题")
![网络图片](https://example.com/img.jpg)
```

---

### TableBlock（表格）

**设计目的**：展示结构化表格数据。

**核心字段**：

```
struct TableBlock:
    id: BlockId
    source: SourceInfo
    headers: [TableCell]        // 表头行
    rows: [[TableCell]]         // 数据行
    alignments: [ColumnAlignment] // 列对齐方式
```

**特征说明**：

- 表头和单元格都包含 Inline 内容
- `alignments` 控制每列对齐（左/中/右）
- 单元格支持富文本格式

**使用场景**：

```markdown
| 名称 | 年龄 | 城市 |
|------|:----:|-----:|
| 张三 | 25   | 北京 |
| 李四 | 30   | 上海 |
```

---

### ThematicBreakBlock（分隔线）

**设计目的**：表示内容分隔，视觉上区分文档段落。

**核心字段**：

```
struct ThematicBreakBlock:
    id: BlockId
    source: SourceInfo
```

**特征说明**：

- 无额外字段，纯语义标记
- 渲染为水平分割线
- 不承载内容

**使用场景**：

```markdown
段落一

---

段落二

***

段落三
```

---

### ErrorBlock（错误块）

**设计目的**：解析失败时的降级处理，保证文档结构完整性。

**核心字段**：

```
struct ErrorBlock:
    id: BlockId
    source: SourceInfo
    summary: String    // 错误摘要，默认显示
    detail: String     // 错误详情，可展开
```

**特征说明**：

- 解析器遇到不支持语法时生成
- 提供摘要和详情，便于用户理解问题
- 渲染为可展开的错误提示

**使用场景**：解析器遇到无法识别的语法时生成 ErrorBlock，渲染为可展开的错误提示。

---

## 辅助类型

| 类型 | 定义 | 说明 |
|------|------|------|
| **ListItemMarker** | `enum { Bullet(char), Number(usize) }` | 列表标记：无序标记(-, *, +)或有序序号 |
| **ColumnAlignment** | `enum { Left, Center, Right, None }` | 表格列对齐方式 |
| **TableCell** | `struct { inlines: [Inline] }` | 表格单元格 |
| **ImageSource** | `enum { Path, Url, Data }` | 图片来源：本地路径、网络地址、内嵌数据 |

---

## 设计原则

| 原则 | 说明 |
|------|------|
| **只读抽象** | Block 是源文件的只读表示，不保存运行时状态 |
| **编译期类型安全** | 通过 Trait 系统实现类型安全访问 |
| **来源追踪** | 每个块携带 SourceInfo，支持多文件拼接和批注定位 |
| **降级处理** | 解析失败时生成 ErrorBlock，保证文档结构完整 |
| **语义分离** | 折叠、选中状态由渲染器管理，不保存在 Block 中 |

---

## 相关文档

- [数据模型](../architecture/data-model.md) - 核心数据模型
- [内置数据结构](../architecture/built-in-types.md) - 完整类型定义
- [渲染系统设计](renderer-design.md) - Block 渲染机制
