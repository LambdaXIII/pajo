# 核心概念

本文档定义 Pajo 的核心概念，帮助理解系统的设计基础。

---

## Block / 块

**定义**：文档内容的基本单元，占据整行，垂直排列。

### 核心特征

- **唯一标识**：每个 Block 有 BlockId（UUID）
- **来源追踪**：每个 Block 携带 SourceInfo
- **类型标识**：通过 `block_type_id()` 标识类型（如 "heading", "paragraph"）
- **只读抽象**：Block 是源文件的只读抽象，不保存运行时状态

### 内置类型

| 类型 | 说明 |
|------|------|
| HeadingBlock | 标题，支持 1-6 级 |
| ParagraphBlock | 段落，包含行内内容 |
| CodeBlock | 代码块，支持语法高亮 |
| QuoteBlock | 引用块 |
| ListBlock | 列表容器 |
| ListItemBlock | 列表项 |
| ImageBlock | 图片块 |
| TableBlock | 表格 |
| ThematicBreakBlock | 分隔线 |

### 设计要点

- Block 是 trait，插件可定义自定义类型
- Block 通过 `as_any()` 支持向下转型
- Block 提供 `heading_level()` 用于大纲导航

---

## Document / 文档

**定义**：阅读区域显示的内容实体，由一组 Block 组成。

### 核心特征

- **唯一性**：一个实例只有一个 Document
- **来源多样**：可来源于单文件或多文件拼接
- **Block 存储**：使用 `Vec<Box<dyn Block>>` 存储

### 来源类型

```mermaid
graph LR
    Document --> Single[单文件]
    Document --> Composite[多文件拼接]
```

| 来源 | 说明 |
|------|------|
| Single | 单个文件解析而成 |
| Composite | 多个文件拼接而成（如文件夹浏览） |

### 生命周期

1. **创建**：通过 Parser 解析文件内容
2. **加载**：Document 加载时，为每个 Block 创建 Renderer
3. **渲染**：每帧渲染视口内的 Block
4. **销毁**：Document 关闭时，销毁所有 Renderer

---

## Plugin / 插件

**定义**：扩展 Pajo 功能的模块，通过实现特定接口与核心系统交互。

### 核心约束

**插件只与核心交互，插件之间不能直接调用。**

### 插件接口

| 接口 | 说明 |
|------|------|
| Parser | 将源文件解析为 Block 序列 |
| BlockRenderer | 将 Block 渲染为视觉输出 |
| ResourceHandler | 处理特定类型资源（如图片格式） |
| EventHandler | 响应用户交互事件 |
| PanelProvider | 提供侧边栏或底部栏面板 |
| NavigationProvider | 提供导航支持（如大纲） |
| LinkHandler | 处理链接点击 |
| FileWatcher | 监视文件变更 |
| CliExtension | 扩展命令行功能 |
| LayoutStrategy | 提供布局策略 |

### 内置插件

| 插件 | 功能 |
|------|------|
| Markdown 插件 | Markdown 解析渲染 |
| 图片格式插件 | 图片渲染支持 |
| 大纲插件 | 文档大纲导航 |
| 搜索插件 | 全文搜索 |
| 文件夹浏览插件 | 文件夹浏览与文件拼接 |
| 批注插件 | 批注功能 |
| 翻页布局插件 | 翻页布局策略 |

---

## SourceInfo / 来源信息

**定义**：记录 Block 的原始来源，包括文件路径、行号范围、提供者插件、解析者插件。

### 字段

| 字段 | 类型 | 说明 |
|------|------|------|
| file | PathBuf | 原始文件路径 |
| line_range | Range<usize> | 原始行号范围 |
| provider | PluginId | 提供者插件 |
| parser | PluginId | 解析者插件 |

### 用途

```mermaid
graph TB
    SourceInfo --> A[批注定位]
    SourceInfo --> B[来源追踪]
    SourceInfo --> C[版本检测]

    A --> A1[使用 file + line_range 定位]
    B --> B1[多文件拼接时区分来源]
    C --> C1[比对文件修改时间]
```

### 设计要点

- **持久化**：SourceInfo 基于文件内容，可持久化
- **稳定性**：不依赖运行时状态，跨会话可靠
- **精确性**：行号范围精确定位到原始内容

---

## Inline / 行内内容

**定义**：核心提供的数据结构，表示行内富文本内容。

### 类型

| 变体 | 说明 |
|------|------|
| Text | 带格式的文本 |
| Strong | 粗体（支持嵌套） |
| Emphasis | 斜体（支持嵌套） |
| Strikethrough | 删除线（支持嵌套） |
| Code | 行内代码 |
| Link | 链接 |
| Image | 行内图片 |
| Emoji | 表情符号 |
| LineBreak | 硬换行 |
| SoftBreak | 软换行 |

### 设计要点

- 使用 enum 保证编译期类型安全
- Strong/Emphasis/Strikethrough 使用 `Vec<Inline>` 支持嵌套
- 插件可选择使用或不使用 Inline

### 使用场景

- ParagraphBlock 的内容
- TableCell 的内容
- 文本选择和批注

---

## 概念关系图

```mermaid
graph TB
    Document --> Block
    Block --> BlockId
    Block --> SourceInfo
    Block --> Inline

    Plugin --> Parser
    Plugin --> BlockRenderer
    Plugin --> ResourceHandler
    Plugin --> EventHandler

    Parser --> Block
    BlockRenderer --> Block
```

---

**父文档**: [文档索引](../INDEX.md) > [概念设计](../INDEX.md#概念设计)

**相关文档**:
- [设计哲学](philosophy.md) - 核心理念和设计原则
- [用户场景](user-scenarios.md) - 阅读和批注的使用场景
- [术语表](../glossary.md) - 完整术语定义
- [数据模型](../architecture/data-model.md) - 数据结构详细设计
- [架构概览](../architecture/overview.md) - 系统架构设计
