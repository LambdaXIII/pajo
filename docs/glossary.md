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
| 使用场景 | 文档内容组织、渲染、交互 |
| 代码映射 | `trait Block` |

**说明**：Block 是插件扩展的主要接口。每个 Block 都有唯一标识（BlockId）、类型标识（block_type_id）和来源信息（SourceInfo）。Block 是源文件的只读抽象，不保存运行时状态。

**方法**：
- `id()` - 获取块 ID
- `source()` - 获取来源信息
- `block_type_id()` - 获取类型标识（如 "heading", "paragraph"）
- `heading_level()` - 获取标题层级（用于大纲导航）
- `as_any()` - 向下转型为具体类型

**内置类型**：HeadingBlock、ParagraphBlock、CodeBlock、QuoteBlock、ListBlock、ListItemBlock、ImageBlock、TableBlock、ThematicBreakBlock。详见 [内置数据结构](architecture/built-in-types.md)。

---

### BlockId / 块标识

| 属性 | 值 |
|------|-----|
| 英文 | BlockId |
| 中文 | 块标识 |
| 定义 | 块的唯一标识符，使用 UUID 实现。用于运行时引用和状态管理。 |
| 使用场景 | 事件处理、状态管理、渲染器关联 |
| 代码映射 | `struct BlockId(Uuid)` |

**说明**：BlockId 仅用于运行时，不用于持久化。批注使用 SourceInfo（file + line_range）定位。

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

**重要**：批注使用 SourceInfo 定位，而非 BlockId。

| 属性 | 值 |
|------|-----|
| 英文 | Document |
| 中文 | 文档 |
| 定义 | 阅读区域显示的内容实体，由一组 Block 组成。一个实例只有一个 Document。 |
| 使用场景 | 文档加载、内容管理 |
| 代码映射 | `struct Document` |

**说明**：Document 可以来源于单个文件，也可以由多个文件拼接而成（如文件夹浏览插件）。blocks 使用 `Vec<Box<dyn Block>>` 存储。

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

**重要**：批注使用 SourceInfo 定位，而非 BlockId。

---

### Inline / 行内内容

| 属性 | 值 |
|------|-----|
| 英文 | Inline |
| 中文 | 行内内容 |
| 定义 | 核心提供的数据结构，表示行内富文本内容。插件可以选择使用或不使用。 |
| 使用场景 | 富文本渲染、文本选择 |
| 代码映射 | `enum Inline` |

**变体**：
- `Text { content, format }` - 带格式的文本
- `Strong(Vec<Inline>)` - 粗体（支持嵌套）
- `Emphasis(Vec<Inline>)` - 斜体（支持嵌套）
- `Strikethrough(Vec<Inline>)` - 删除线（支持嵌套）
- `Code(String)` - 行内代码
- `Link { text, target }` - 链接
- `Image { source, alt }` - 行内图片
- `Emoji(String)` - 表情符号
- `LineBreak` - 硬换行
- `SoftBreak` - 软换行

**说明**：使用 enum 保证编译期类型安全。Strong/Emphasis/Strikethrough 使用 `Vec<Inline>` 支持嵌套。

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
- `name()` - 解析器名称
- `supported_extensions()` - 支持的文件扩展名
- `parse(source, path)` - 解析文件内容，返回 Block 序列

---

### BlockRenderer / 块渲染器

| 属性 | 值 |
|------|-----|
| 英文 | BlockRenderer |
| 中文 | 块渲染器 |
| 定义 | 将 Block 渲染为视觉输出的接口。每个 Block 对应一个独立实例。 |
| 使用场景 | 块渲染、自定义渲染逻辑 |
| 代码映射 | `trait BlockRenderer` |

**方法**：
- `render(ctx)` - 渲染块
- `needs_update()` - 是否需要更新
- `update()` - 更新状态（每帧调用，包括视口外）
- `estimate_height(width)` - 预估高度（用于虚拟化）

**说明**：新架构中每个 Block 有独立的 Renderer 实例，生命周期与文档相同。Renderer 实例由 `BlockRendererFactory.create()` 创建，而非直接调用构造方法（Rust trait 无法定义构造方法）。

---

### BlockRendererFactory / 块渲染器工厂

| 属性 | 值 |
|------|-----|
| 英文 | BlockRendererFactory |
| 中文 | 块渲染器工厂 |
| 定义 | 为特定块类型创建 Renderer 实例的工厂接口。 |
| 使用场景 | 渲染器注册、插件扩展 |
| 代码映射 | `trait BlockRendererFactory` |

**方法**：
- `block_type_id()` - 支持的块类型标识符
- `priority()` - 优先级（高优先级覆盖低优先级）
- `create(block)` - 创建渲染器实例

**说明**：新架构允许插件通过更高优先级覆盖内置渲染器。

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
- `load(source)` - 加载资源，返回原始字节数据（`Vec<u8>`）

**说明**：`load()` 返回 `Vec<u8>` 而非 GUI 框架特定的类型，因为 pajo-core 不能依赖任何 GUI 框架。上层负责将字节数据转换为具体的纹理或图片对象。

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

### PanelProvider / 面板提供者

| 属性 | 值 |
|------|-----|
| 英文 | PanelProvider |
| 中文 | 面板提供者 |
| 定义 | 提供侧边栏或底部栏面板的插件接口。 |
| 使用场景 | 大纲面板、搜索面板、批注面板 |
| 代码映射 | `trait PanelProvider` |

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
| 定义 | 传递给渲染器的上下文信息，提供基础绘制能力。 |
| 使用场景 | 块渲染 |
| 代码映射 | `trait RenderContext` |

**方法**：
- `label(text)` - 渲染文本标签
- `image(data)` - 渲染图片
- `button(text)` - 渲染按钮，返回点击状态
- `push_style(style)` - 推送样式（粗体、斜体等）
- `pop_style()` - 弹出样式
- `available_width()` - 获取可用宽度
- `theme()` - 获取当前主题
- `emit_event(event)` - 触发事件

---

### RendererRegistry / 渲染器注册表

| 属性 | 值 |
|------|-----|
| 英文 | RendererRegistry |
| 中文 | 渲染器注册表 |
| 定义 | 管理块渲染器工厂注册和查找的核心组件。 |
| 使用场景 | 渲染器管理、渲染分发 |
| 代码映射 | `struct RendererRegistry` |

---

### RendererManager / 渲染器管理器

| 属性 | 值 |
|------|-----|
| 英文 | RendererManager |
| 中文 | 渲染器管理器 |
| 定义 | 管理所有 Block 的 Renderer 实例，处理更新和渲染。 |
| 使用场景 | 渲染调度、虚拟化 |
| 代码映射 | `struct RendererManager` |

**方法**：
- `load_document(doc)` - 文档加载时为每个 Block 创建 Renderer
- `update_all()` - 每帧更新所有 Renderer（包括视口外）
- `render_viewport(ctx)` - 每帧仅渲染视口内的 Renderer
- `on_scroll(range, blocks)` - 滚动时更新可见 Block 列表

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

## 主程序架构

### Framework / 框架层

| 属性 | 值 |
|------|-----|
| 英文 | Framework |
| 中文 | 框架层 |
| 定义 | 提供基础设施，不处理业务逻辑。包括窗口管理、事件系统、主题系统、配置管理。 |
| 使用场景 | 基础设施 |
| 代码映射 | `pajo/src/framework/` |

---

### Engine / 引擎层

| 属性 | 值 |
|------|-----|
| 英文 | Engine |
| 中文 | 引擎层 |
| 定义 | 核心能力引擎。包括渲染引擎、布局引擎、资源管理、虚拟化。 |
| 使用场景 | 核心能力 |
| 代码映射 | `pajo/src/engine/` |

---

### Orchestrator / 协调层

| 属性 | 值 |
|------|-----|
| 英文 | Orchestrator |
| 中文 | 协调层 |
| 定义 | 连接框架、引擎和插件。包括插件生命周期、事件路由、文档加载协调、面板管理。 |
| 使用场景 | 协调管理 |
| 代码映射 | `pajo/src/orchestrator/` |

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

## 与旧架构的区别

| 术语 | 旧架构 | 新架构 |
|------|--------|--------|
| Block | struct with BlockKind enum | trait |
| Inline | struct with Vec<Span> | enum |
| 批注定位 | BlockId | SourceInfo (file + line_range) |
| 渲染器 | 共享实例 | 每个 Block 独立 |
| 内置覆盖 | 不允许 | 允许（通过优先级） |

---

## 废弃术语

以下术语已废弃，不应再使用：

| 废弃术语 | 替代术语 | 说明 |
|----------|----------|------|
| BlockMeta | - | 已从设计中移除，Block 不再保存运行时状态 |
| BlockKind | block_type_id() | Block 改为 trait，使用方法获取类型 |
| Span | Inline enum | Inline 改为 enum，不再需要 Span |
| BlockContent | Inline | 统一使用 Inline |

---

## 新增术语

### TextFormat / 文本格式

| 属性 | 值 |
|------|-----|
| 英文 | TextFormat |
| 中文 | 文本格式 |
| 定义 | 文本的样式格式，包括颜色、背景、字体大小等。 |
| 使用场景 | Inline 渲染 |
| 代码映射 | `struct TextFormat` |

**字段**：`color`、`background`、`font_size`、`font_family`、`underline`、`superscript`、`subscript`

---

### TableCell / 表格单元格

| 属性 | 值 |
|------|-----|
| 英文 | TableCell |
| 中文 | 表格单元格 |
| 定义 | 表格的单元格，包含行内富文本内容。 |
| 使用场景 | 表格渲染 |
| 代码映射 | `struct TableCell` |

---

### ListItemMarker / 列表项标记

| 属性 | 值 |
|------|-----|
| 英文 | ListItemMarker |
| 中文 | 列表项标记 |
| 定义 | 列表项的标记类型，区分有序和无序列表。 |
| 使用场景 | 列表渲染 |
| 代码映射 | `enum ListItemMarker` |

**变体**：
- `Bullet(char)` - 无序列表标记（如 `*`, `-`, `+`）
- `Number(usize)` - 有序列表序号

---

### ColumnAlignment / 列对齐

| 属性 | 值 |
|------|-----|
| 英文 | ColumnAlignment |
| 中文 | 列对齐 |
| 定义 | 表格列的对齐方式。 |
| 使用场景 | 表格渲染 |
| 代码映射 | `enum ColumnAlignment` |

**变体**：`Left`、`Center`、`Right`、`None`

---

## 相关文档

- [架构概览](architecture/overview.md)
- [数据模型](architecture/model.md)
- [插件系统](architecture/plugin.md)
