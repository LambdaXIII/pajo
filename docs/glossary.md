# Pajo 术语表

本文档定义 Pajo 项目的核心术语，用于统一规划、文档、代码注释和沟通中的用词。

---

## 核心概念

### Block / 块

| 属性 | 值 |
|------|-----|
| 英文 | Block |
| 中文 | 块 |
| 定义 | 文档内容的基本单元，占据整行，垂直排列。类似 Markdown 的块级元素。 |
| 使用场景 | 文档内容组织、渲染、批注绑定 |
| 代码映射 | `struct Block` |

**说明**：Block 是 Pajo 文档模型的唯一内容单元。每个 Block 都有唯一标识（BlockId）、内容类型（BlockKind）、元数据（BlockMeta）和来源信息（SourceInfo）。

---

### BlockId / 块标识

| 属性 | 值 |
|------|-----|
| 英文 | BlockId |
| 中文 | 块标识 |
| 定义 | 块的唯一标识符，使用 UUID 实现。用于批注绑定、点击定位、状态管理。 |
| 使用场景 | 批注系统、事件处理、状态持久化 |
| 代码映射 | `struct BlockId(Uuid)` |

---

### BlockKind / 块类型

| 属性 | 值 |
|------|-----|
| 英文 | BlockKind |
| 中文 | 块类型 |
| 定义 | 块的内容类型枚举，定义块的具体形式（标题、段落、代码块、图片等）。 |
| 使用场景 | 渲染分发、内容解析 |
| 代码映射 | `enum BlockKind` |

**注意**：统一使用 `BlockKind`，不使用 `BlockContent`。

**内置类型**：
- `Heading` - 标题
- `Paragraph` - 段落
- `Code` - 代码块
- `Quote` - 引用块
- `ListItem` - 列表项
- `Image` - 图片
- `Table` - 表格
- `Divider` - 分隔线
- `Collapsible` - 可折叠容器
- `Attachment` - 附件
- `Custom` - 自定义块（插件扩展）

---

### Document / 文档

| 属性 | 值 |
|------|-----|
| 英文 | Document |
| 中文 | 文档 |
| 定义 | 阅读区域显示的内容实体，由一组 Block 组成。一个实例只有一个 Document。 |
| 使用场景 | 文档加载、内容管理 |
| 代码映射 | `struct Document` |

**说明**：Document 可以来源于单个文件，也可以由多个文件拼接而成（如文件夹浏览插件）。

---

### Source / 来源

| 属性 | 值 |
|------|-----|
| 英文 | Source |
| 中文 | 来源 |
| 定义 | 文档的来源类型，区分单文件和多文件组合。 |
| 使用场景 | 文档加载、来源追踪 |
| 代码映射 | `enum Source` |

**变体**：
- `Single` - 单文件来源
- `Composite` - 多文件组合来源

---

### SourceInfo / 来源信息

| 属性 | 值 |
|------|-----|
| 英文 | SourceInfo |
| 中文 | 来源信息 |
| 定义 | 记录 Block 的原始来源，包括文件路径、行号范围、提供者插件、解析者插件。 |
| 使用场景 | 批注追踪、来源定位、多文件拼接 |
| 代码映射 | `struct SourceInfo` |

**字段**：
- `file: PathBuf` - 原始文件路径
- `line_range: Range<usize>` - 原始行号范围
- `provider: PluginId` - 提供者插件（如文件夹浏览插件）
- `parser: PluginId` - 解析者插件（如 Markdown 插件）

---

### Inline / 行内内容

| 属性 | 值 |
|------|-----|
| 英文 | Inline |
| 中文 | 行内内容 |
| 定义 | 块内部的文本内容，由一组 Span 组成。只在 Block 内部出现。 |
| 使用场景 | 富文本渲染、文本选择 |
| 代码映射 | `struct Inline` |

---

### Span / 行内片段

| 属性 | 值 |
|------|-----|
| 英文 | Span |
| 中文 | 行内片段 |
| 定义 | 行内内容的基本单元，可以是纯文本、强调、加粗、链接等。 |
| 使用场景 | 富文本渲染、文本选择 |
| 代码映射 | `enum Span` |

---

## 插件系统

### Plugin / 插件

| 属性 | 值 |
|------|-----|
| 英文 | Plugin |
| 中文 | 插件 |
| 定义 | 扩展 Pajo 功能的模块，通过实现特定接口与核心系统交互。 |
| 使用场景 | 功能扩展、格式支持 |
| 代码映射 | `trait Plugin` |

**关键约束**：插件只与核心系统交互，插件之间不能直接调用。

---

### PluginId / 插件标识

| 属性 | 值 |
|------|-----|
| 英文 | PluginId |
| 中文 | 插件标识 |
| 定义 | 插件的唯一标识符。 |
| 使用场景 | 插件注册、来源追踪 |
| 代码映射 | `struct PluginId(String)` |

---

### Parser / 解析器

| 属性 | 值 |
|------|-----|
| 英文 | Parser |
| 中文 | 解析器 |
| 定义 | 将源文件解析为 Block 序列的插件接口。 |
| 使用场景 | 文件解析、格式支持 |
| 代码映射 | `trait Parser` |

**方法**：
- `extensions()` - 支持的文件扩展名
- `parse(path, ctx)` - 解析文件，返回 Block 序列

---

### BlockRenderer / 块渲染器

| 属性 | 值 |
|------|-----|
| 英文 | BlockRenderer |
| 中文 | 块渲染器 |
| 定义 | 将 Block 渲染为视觉输出的插件接口。 |
| 使用场景 | 自定义块渲染 |
| 代码映射 | `trait BlockRenderer` |

**关键约束**：内置块类型（Heading、Paragraph 等）使用内置渲染器，插件不可覆盖。插件只能为 `BlockKind::Custom` 注册渲染器。

---

### ResourceHandler / 资源处理器

| 属性 | 值 |
|------|-----|
| 英文 | ResourceHandler |
| 中文 | 资源处理器 |
| 定义 | 处理特定类型资源（如图片格式）的插件接口。 |
| 使用场景 | 图片格式支持、资源加载 |
| 代码映射 | `trait ResourceHandler` |

**方法**：
- `mime_types()` - 支持的 MIME 类型
- `extensions()` - 支持的文件扩展名
- `load(source)` - 加载资源，返回纹理句柄

---

### EventHandler / 事件处理器

| 属性 | 值 |
|------|-----|
| 英文 | EventHandler |
| 中文 | 事件处理器 |
| 定义 | 响应用户交互事件的插件接口。 |
| 使用场景 | 批注功能、交互响应 |
| 代码映射 | `trait EventHandler` |

---

## 事件系统

### AppEvent / 应用事件

| 属性 | 值 |
|------|-----|
| 英文 | AppEvent |
| 中文 | 应用事件 |
| 定义 | 应用级别的事件，如文档打开/关闭、主题变化等。 |
| 使用场景 | 应用生命周期管理 |
| 代码映射 | `enum AppEvent` |

**示例**：
- `DocumentOpened` - 文档已打开
- `DocumentClosed` - 文档已关闭
- `ThemeChanged` - 主题已切换

---

### UserEvent / 用户交互事件

| 属性 | 值 |
|------|-----|
| 英文 | UserEvent |
| 中文 | 用户交互事件 |
| 定义 | 用户交互产生的事件，如点击、选择、折叠等。 |
| 使用场景 | 交互响应、批注功能 |
| 代码映射 | `enum UserEvent` |

**示例**：
- `BlockClick` - 块被点击
- `TextSelect` - 文本被选择
- `CollapseToggle` - 折叠状态变化
- `LinkClick` - 链接被点击
- `AttachmentTrigger` - 附件被触发

**注意**：区分 `AppEvent`（应用事件）和 `UserEvent`（用户交互事件）。

---

### EventDispatcher / 事件分发器

| 属性 | 值 |
|------|-----|
| 英文 | EventDispatcher |
| 中文 | 事件分发器 |
| 定义 | 负责事件订阅和分发的核心组件。 |
| 使用场景 | 事件处理、插件通信 |
| 代码映射 | `struct EventDispatcher` |

---

## 渲染系统

### RenderContext / 渲染上下文

| 属性 | 值 |
|------|-----|
| 英文 | RenderContext |
| 中文 | 渲染上下文 |
| 定义 | 传递给渲染器的上下文信息，包含 UI 上下文、主题、事件分发器等。 |
| 使用场景 | 块渲染 |
| 代码映射 | `struct RenderContext` |

---

### RendererRegistry / 渲染器注册表

| 属性 | 值 |
|------|-----|
| 英文 | RendererRegistry |
| 中文 | 渲染器注册表 |
| 定义 | 管理块渲染器注册和查找的核心组件。 |
| 使用场景 | 渲染器管理、渲染分发 |
| 代码映射 | `struct RendererRegistry` |

---

## 资源系统

### ImageSource / 图片来源

| 属性 | 值 |
|------|-----|
| 英文 | ImageSource |
| 中文 | 图片来源 |
| 定义 | 图片资源的来源类型。 |
| 使用场景 | 图片加载 |
| 代码映射 | `enum ImageSource` |

**变体**：
- `Path(PathBuf)` - 本地文件路径
- `Url(String)` - 网络链接
- `Data(Vec<u8>)` - 内嵌数据

---

### Attachment / 附件

| 属性 | 值 |
|------|-----|
| 英文 | Attachment |
| 中文 | 附件 |
| 定义 | 文档中引用的外部资源，可以是文件、链接或内嵌数据。 |
| 使用场景 | 附件管理、资源引用 |
| 代码映射 | `struct Attachment` |

---

## 主题系统

### Theme / 主题

| 属性 | 值 |
|------|-----|
| 英文 | Theme |
| 中文 | 主题 |
| 定义 | 定义应用视觉风格的配置，包括颜色、字体、间距等。 |
| 使用场景 | 视觉定制、主题切换 |
| 代码映射 | `struct Theme` |

---

### ThemeManager / 主题管理器

| 属性 | 值 |
|------|-----|
| 英文 | ThemeManager |
| 中文 | 主题管理器 |
| 定义 | 管理主题加载、切换的核心组件。 |
| 使用场景 | 主题管理 |
| 代码映射 | `struct ThemeManager` |

---

## 术语使用规范

### 文档编写

- 使用术语表中的标准术语
- 首次出现时可附带英文对照
- 不使用非标准术语或别名

### 代码注释

- 使用中文注释时，使用术语表中的中文术语
- 使用英文注释时，使用术语表中的英文术语
- 结构体、枚举、方法命名使用英文术语

### 沟通讨论

- 使用术语表中的标准术语
- 必要时可同时使用中英文对照
- 避免使用模糊或歧义的表述

---

## 废弃术语

以下术语已废弃，不应再使用：

| 废弃术语 | 替代术语 | 说明 |
|----------|----------|------|
| BlockContent | BlockKind | 统一使用 BlockKind |
| Event | AppEvent 或 UserEvent | 根据上下文区分 |
| EventType | AppEventType 或 UserEventType | 根据上下文区分 |
| Position | InlinePosition 或 BlockId | 根据上下文区分 |
