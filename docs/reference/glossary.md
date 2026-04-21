# 术语表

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

**说明**：Block 是插件扩展的主要接口。每个 Block 都有唯一标识（BlockId）、类型标识（block_type_id）和来源信息（SourceInfo）。Block 是源文件的只读抽象，不保存运行时状态。

**方法**：
- `id()` - 获取块 ID
- `source()` - 获取来源信息
- `block_type_id()` - 获取类型标识（如 "heading", "paragraph"）
- `heading_level()` - 获取标题层级（用于大纲导航）
- `as_any()` - 向下转型为具体类型

**内置类型**：HeadingBlock、ParagraphBlock、CodeBlock、QuoteBlock、ListBlock、ListItemBlock、ImageBlock、TableBlock、ThematicBreakBlock。

**决策记录**：[Block 为什么使用抽象接口](../decisions/why-block-trait.md)

---

### BlockId / 块标识

| 属性 | 值 |
|------|-----|
| 英文 | BlockId |
| 中文 | 块标识 |
| 定义 | 块的唯一标识符。用于运行时引用和状态管理。 |
| 使用场景 | 事件处理、状态管理、渲染器关联 |

**说明**：BlockId 仅用于运行时，不用于持久化。批注使用 SourceInfo（file + line_range）定位。

---

### SourceInfo / 来源信息

| 属性 | 值 |
|------|-----|
| 英文 | SourceInfo |
| 中文 | 来源信息 |
| 定义 | 记录 Block 的原始来源，包括文件路径、行号范围、提供者插件、解析者插件。 |
| 使用场景 | 批注追踪、来源定位、多文件拼接 |

**字段**：
- `file` - 原始文件路径
- `line_range` - 原始行号范围
- `provider` - 提供者插件（如文件夹浏览插件）
- `parser` - 解析者插件（如 Markdown 插件）

**重要**：批注使用 SourceInfo 定位，而非 BlockId。

---

### Document / 文档

| 属性 | 值 |
|------|-----|
| 英文 | Document |
| 中文 | 文档 |
| 定义 | 阅读区域显示的内容实体，由一组 Block 组成。一个实例只有一个 Document。 |
| 使用场景 | 文档加载、内容管理 |

**说明**：Document 可以来源于单个文件，也可以由多个文件拼接而成（如文件夹浏览插件）。

---

### Source / 来源

| 属性 | 值 |
|------|-----|
| 英文 | Source |
| 中文 | 来源 |
| 定义 | 文档的来源类型，区分单文件和多文件组合。 |
| 使用场景 | 文档加载、来源追踪 |

**变体**：
- `Single` - 单文件来源
- `Composite` - 多文件组合来源

---

### Inline / 行内内容

| 属性 | 值 |
|------|-----|
| 英文 | Inline |
| 中文 | 行内内容 |
| 定义 | 核心提供的数据结构，表示行内富文本内容。插件可以选择使用或不使用。 |
| 使用场景 | 富文本渲染、文本选择 |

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

**说明**：使用枚举保证编译期类型安全。Strong/Emphasis/Strikethrough 使用 `Vec<Inline>` 支持嵌套。

**决策记录**：[Inline 为什么使用枚举](../decisions/why-inline-enum.md)

---

## 插件系统

### Plugin / 插件

| 属性 | 值 |
|------|-----|
| 英文 | Plugin |
| 中文 | 插件 |
| 定义 | 扩展 Pajo 功能的模块，通过实现特定接口与核心系统交互。 |
| 使用场景 | 功能扩展、格式支持 |

**关键约束**：插件只与核心系统交互，插件之间不能直接调用。

**决策记录**：[插件生命周期设计](../decisions/plugin-lifecycle.md)

---

### PluginId / 插件标识

| 属性 | 值 |
|------|-----|
| 英文 | PluginId |
| 中文 | 插件标识 |
| 定义 | 插件的唯一标识符。 |
| 使用场景 | 插件注册、来源追踪 |

---

### Parser / 解析器

| 属性 | 值 |
|------|-----|
| 英文 | Parser |
| 中文 | 解析器 |
| 定义 | 将源文件解析为 Block 序列的插件接口。 |
| 使用场景 | 文件解析、格式支持 |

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

**方法**：
- `render(ctx)` - 渲染块
- `needs_update()` - 是否需要更新
- `update()` - 更新状态（每帧调用，包括视口外）
- `estimate_height(width)` - 预估高度（用于虚拟化）

**说明**：每个 Block 有独立的 Renderer 实例，生命周期与文档相同。

---

### BlockRendererFactory / 块渲染器工厂

| 属性 | 值 |
|------|-----|
| 英文 | BlockRendererFactory |
| 中文 | 块渲染器工厂 |
| 定义 | 为特定块类型创建 Renderer 实例的工厂接口。 |
| 使用场景 | 渲染器注册、插件扩展 |

**方法**：
- `block_type_id()` - 支持的块类型标识符
- `priority()` - 优先级（高优先级覆盖低优先级）
- `create(block)` - 创建渲染器实例

**说明**：允许插件通过更高优先级覆盖内置渲染器。

---

### ResourceHandler / 资源处理器

| 属性 | 值 |
|------|-----|
| 英文 | ResourceHandler |
| 中文 | 资源处理器 |
| 定义 | 处理特定类型资源（如图片格式）的插件接口。 |
| 使用场景 | 图片格式支持、资源加载 |

**方法**：
- `mime_types()` - 支持的 MIME 类型
- `extensions()` - 支持的文件扩展名
- `load(source)` - 加载资源，返回原始字节数据

**说明**：`load()` 返回原始字节数据而非 GUI 框架特定的类型，因为核心不能依赖任何 GUI 框架。上层负责将字节数据转换为具体的纹理或图片对象。

---

### EventHandler / 事件处理器

| 属性 | 值 |
|------|-----|
| 英文 | EventHandler |
| 中文 | 事件处理器 |
| 定义 | 响应用户交互事件的插件接口。 |
| 使用场景 | 批注功能、交互响应 |

---

### PanelProvider / 面板提供者

| 属性 | 值 |
|------|-----|
| 英文 | PanelProvider |
| 中文 | 面板提供者 |
| 定义 | 提供侧边栏或底部栏面板的插件接口。 |
| 使用场景 | 大纲面板、搜索面板、批注面板 |

---

## 事件系统

### AppEvent / 应用事件

| 属性 | 值 |
|------|-----|
| 英文 | AppEvent |
| 中文 | 应用事件 |
| 定义 | 应用级别的事件，如文档打开/关闭、主题变化等。 |
| 使用场景 | 应用生命周期管理 |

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

---

## 渲染系统

### RenderContext / 渲染上下文

| 属性 | 值 |
|------|-----|
| 英文 | RenderContext |
| 中文 | 渲染上下文 |
| 定义 | 传递给渲染器的上下文信息，提供基础绘制能力。 |
| 使用场景 | 块渲染 |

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

---

### RendererManager / 渲染器管理器

| 属性 | 值 |
|------|-----|
| 英文 | RendererManager |
| 中文 | 渲染器管理器 |
| 定义 | 管理所有 Block 的 Renderer 实例，处理更新和渲染。 |
| 使用场景 | 渲染调度、虚拟化 |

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

**变体**：
- `Path` - 本地文件路径
- `Url` - 网络链接
- `Data` - 内嵌数据

---

### Attachment / 附件

| 属性 | 值 |
|------|-----|
| 英文 | Attachment |
| 中文 | 附件 |
| 定义 | 文档中引用的外部资源，可以是文件、链接或内嵌数据。 |
| 使用场景 | 附件管理、资源引用 |

---

## 主题系统

### Theme / 主题

| 属性 | 值 |
|------|-----|
| 英文 | Theme |
| 中文 | 主题 |
| 定义 | 定义应用视觉风格的配置，包括颜色、字体、间距等。 |
| 使用场景 | 视觉定制、主题切换 |

---

### ThemeManager / 主题管理器

| 属性 | 值 |
|------|-----|
| 英文 | ThemeManager |
| 中文 | 主题管理器 |
| 定义 | 管理主题加载、切换的核心组件。 |
| 使用场景 | 主题管理 |

---

## 主程序架构

### Framework / 框架层

| 属性 | 值 |
|------|-----|
| 英文 | Framework |
| 中文 | 框架层 |
| 定义 | 提供基础设施，不处理业务逻辑。包括窗口管理、事件系统、主题系统、配置管理。 |
| 使用场景 | 基础设施 |

---

### Engine / 引擎层

| 属性 | 值 |
|------|-----|
| 英文 | Engine |
| 中文 | 引擎层 |
| 定义 | 核心能力引擎。包括渲染引擎、布局引擎、资源管理、虚拟化。 |
| 使用场景 | 核心能力 |

---

### Orchestrator / 协调层

| 属性 | 值 |
|------|-----|
| 英文 | Orchestrator |
| 中文 | 协调层 |
| 定义 | 连接框架、引擎和插件。包括插件生命周期、事件路由、文档加载协调、面板管理。 |
| 使用场景 | 协调管理 |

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

## 相关文档

- [架构概览](../architecture/overview.md)
- [数据模型](../architecture/model.md)
- [插件系统](../architecture/plugin.md)
- [事件系统](../architecture/event-system.md)
