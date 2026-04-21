# 架构图表索引

本文档是 Pajo 架构设计的图表索引，按类别组织所有核心图表。

---

## 架构图

### 系统架构

**说明**：展示 Pajo 的整体架构层次，从用户层到插件层的依赖关系。

```mermaid
flowchart TB
    subgraph User["用户层"]
        UI["阅读界面"]
    end

    subgraph App["应用层"]
        WM["窗口管理"]
        IS["输入系统"]
        ED["事件分发器"]
    end

    subgraph Core["核心层"]
        PS["插件系统"]
        PR["解析器注册表"]
        RR["渲染器注册表"]
        RH["资源处理器注册表"]
        DM["文档模型"]
    end

    subgraph Plugins["插件层"]
        FB["文件夹浏览插件"]
        MD["Markdown插件"]
        IMG["图片插件"]
        AN["批注插件"]
    end

    User --> UI
    UI --> App
    App --> Core
    Core --> Plugins
```

**来源**：[架构概览](../architecture/overview.md)

---

### 三层架构

**说明**：展示主程序内部的三层架构：框架层、引擎层、协调层。

```mermaid
flowchart TB
    subgraph Pajo["Pajo 主程序"]
        subgraph Layers["三层架构"]
            Framework["框架层 Framework<br/>基础设施"]
            Engine["引擎层 Engine<br/>核心能力"]
            Orchestrator["协调层 Orchestrator<br/>业务协调"]
        end

        PluginSystem["插件系统"]
    end

    subgraph Plugins["插件生态"]
        Parser["解析插件"]
        Renderer["渲染插件"]
        Panel["面板插件"]
    end

    Framework --> Engine
    Engine --> Orchestrator
    Orchestrator --> PluginSystem

    PluginSystem --> Parser
    PluginSystem --> Renderer
    PluginSystem --> Panel
```

**来源**：[架构概览](../architecture/overview.md)

---

## 流程图

### 插件生命周期

**说明**：展示插件从加载到卸载的完整生命周期状态转换。

```mermaid
stateDiagram-v2
    [*] --> Discovered: 扫描发现
    Discovered --> Resolved: 清单解析成功
    Discovered --> Unloaded: 清单解析失败

    Resolved --> Loading: 开始加载
    Loading --> Initializing: 库加载成功
    Loading --> Unloaded: 加载失败

    Initializing --> Active: initialize() 成功
    Initializing --> Unloaded: 初始化失败

    Active --> ShuttingDown: 关闭信号
    ShuttingDown --> Unloaded: 清理完成

    Unloaded --> [*]
```

**来源**：[插件生命周期决策](../decisions/plugin-lifecycle.md)

---

### 事件分发流程

**说明**：展示事件从产生到分发给处理器的完整流程。

```mermaid
flowchart TB
    subgraph Sources["事件源"]
        UI["用户界面"]
        Plugin["插件系统"]
        Core["核心系统"]
    end

    subgraph Dispatcher["事件分发器"]
        Queue["事件队列"]
        Registry["处理器注册表"]
        Router["事件路由器"]
    end

    subgraph Handlers["事件处理器"]
        H1["批注插件"]
        H2["系统处理器"]
        H3["其他插件"]
    end

    UI -->|"UserEvent"| Queue
    Plugin -->|"AppEvent"| Queue
    Core -->|"AppEvent"| Queue

    Queue --> Router
    Router --> Registry
    Registry --> H1
    Registry --> H2
    Registry --> H3
```

**来源**：[事件系统](../architecture/event-system.md)

---

### 多文件拼接流程

**说明**：展示文件夹浏览插件如何协调多个文件拼接成一个 Document。

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心系统
    participant FB as 文件夹浏览插件
    participant MD as Markdown插件

    User->>Core: 打开文件夹 notes/
    Core->>FB: parse(notes/)

    Note over FB: 扫描目录结构

    FB->>Core: 请求解析 intro.md
    Core->>MD: parse(intro.md)
    MD-->>Core: Vec&lt;Block&gt; + SourceInfo
    Core-->>FB: Vec&lt;Block&gt; + SourceInfo

    FB->>Core: 请求解析 main.md
    Core->>MD: parse(main.md)
    MD-->>Core: Vec&lt;Block&gt; + SourceInfo
    Core-->>FB: Vec&lt;Block&gt; + SourceInfo

    Note over FB: 拼接所有 Block

    FB-->>Core: Document

    Core->>Core: 设置当前 Document
```

**来源**：[插件协作](../architecture/collaboration.md)

---

### 批注创建流程

**说明**：展示用户创建批注的完整事件流程。

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as 用户界面
    participant ED as 事件分发器
    participant AP as 批注插件
    participant Core as 核心系统

    User->>UI: 选中文本
    UI->>ED: TextSelect 事件
    ED->>AP: 通知订阅者

    AP->>Core: 获取 Block 信息
    Core-->>AP: Block + SourceInfo

    AP->>AP: 显示批注对话框
    User->>AP: 输入批注内容
    AP->>AP: 保存批注
```

**来源**：[事件系统](../architecture/event-system.md)

---

## 状态图

### 文档生命周期

**说明**：展示 Document 从创建到销毁的状态变化。

```mermaid
stateDiagram-v2
    [*] --> Creating: 开始解析
    Creating --> Loading: 解析完成
    Loading --> Ready: 渲染器创建完成

    Ready --> Rendering: 开始渲染
    Rendering --> Ready: 渲染完成

    Ready --> Scrolling: 用户滚动
    Scrolling --> Rendering: 视口变化

    Ready --> Closing: 关闭文档
    Closing --> [*]: 资源释放
```

---

## 时序图

### 自定义块渲染流程

**说明**：展示核心系统如何通过渲染器注册表调用插件渲染器。

```mermaid
sequenceDiagram
    participant Core as 核心系统
    participant RR as 渲染器注册表
    participant Plugin as 插件渲染器

    Core->>RR: render(Block::Custom)
    RR->>RR: 查找 block_type 对应的渲染器
    RR->>Plugin: render(block, ctx)
    Plugin->>Plugin: 解析 custom.data
    Plugin->>Plugin: 渲染内容
    Plugin->>RR: RenderResult::Ok
    RR->>Core: 渲染完成
```

**来源**：[渲染系统](../architecture/render.md)

---

### 图片处理流程

**说明**：展示图片从解析到渲染的完整流程。

```mermaid
sequenceDiagram
    participant MD as Markdown插件
    participant Core as 核心系统
    participant RR as 资源处理器注册表
    participant SVG as SVG插件
    participant Cache as 缓存

    Note over MD,Core: 阶段1：解析
    MD->>Core: Block::Image { source: "diagram.svg" }

    Note over Core,Cache: 阶段2：渲染时加载
    Core->>RR: load("diagram.svg")
    RR->>Cache: 检查缓存
    Cache-->>RR: 未命中
    RR->>RR: 查找处理器
    RR->>SVG: load(source)
    SVG->>SVG: 解析 SVG
    SVG->>SVG: 渲染为纹理
    SVG-->>RR: TextureHandle
    RR->>Cache: 存入缓存
    RR-->>Core: TextureHandle
    Core->>Core: 渲染图片
```

**来源**：[资源处理](../architecture/resource-system.md)

---

### 完整协作场景

**说明**：展示多个插件协作处理复杂场景的完整流程。

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心系统
    participant FB as 文件夹浏览插件
    participant MD as Markdown插件
    participant IMG as 图片插件
    participant AN as 批注插件

    User->>Core: 打开文件夹 notes/
    Core->>FB: parse(notes/)

    FB->>Core: 请求解析 intro.md
    Core->>MD: parse(intro.md)
    MD-->>Core: Vec&lt;Block&gt;
    Core-->>FB: Vec&lt;Block&gt;

    Note over MD: intro.md 包含图片引用

    FB->>Core: 请求解析 main.md
    Core->>MD: parse(main.md)
    MD-->>Core: Vec&lt;Block&gt; (含 Block::Image)
    Core-->>FB: Vec&lt;Block&gt;

    FB-->>Core: Document

    Note over Core,IMG: 渲染时加载图片
    Core->>IMG: load(diagram.svg)
    IMG-->>Core: TextureHandle

    Note over User,AN: 用户创建批注
    User->>AN: 选中文本，添加批注
    AN->>Core: 获取 Block
    Core-->>AN: Block + SourceInfo
    AN->>AN: 保存批注到 main.md.annotation
```

**来源**：[插件协作](../architecture/collaboration.md)

---

## 类图

### Document 结构

**说明**：展示 Document 及其相关数据结构的关系。

```mermaid
classDiagram
    class Document {
        +DocumentId id
        +Source source
        +Block[] blocks
        +Metadata metadata
    }

    class Source {
        <<enum>>
        Single: PathBuf
        Composite: SubDocument[]
    }

    class SubDocument {
        +PathBuf path
        +Range block_range
        +PluginId parser
    }

    Document --> Source
    Source --> SubDocument
```

**来源**：[数据模型](../architecture/model.md)

---

### Block 结构

**说明**：展示 Block 及其相关数据结构的关系。

```mermaid
classDiagram
    class Block {
        +BlockId id
        +BlockKind kind
        +BlockMeta meta
        +SourceInfo source
    }

    class BlockId {
        +Uuid value
    }

    class BlockKind {
        <<enum>>
        Heading
        Paragraph
        Code
        Quote
        ListItem
        Image
        Table
        Divider
        Collapsible
        Attachment
        Custom
    }

    class BlockMeta {
        +HashMap attributes
        +bool interactive
        +bool collapsed
    }

    class SourceInfo {
        +PathBuf file
        +Range line_range
        +PluginId provider
        +PluginId parser
    }

    Block --> BlockId
    Block --> BlockKind
    Block --> BlockMeta
    Block --> SourceInfo
```

**来源**：[数据模型](../architecture/model.md)

---

## 图表索引表

| 图表 | 类别 | 所在文档 | 说明 |
|------|------|----------|------|
| 系统架构 | 架构图 | [架构概览](../architecture/overview.md) | 整体架构层次 |
| 三层架构 | 架构图 | [架构概览](../architecture/overview.md) | 主程序内部层次 |
| 插件生命周期 | 流程图 | [插件生命周期决策](../decisions/plugin-lifecycle.md) | 插件加载到卸载 |
| 事件分发流程 | 流程图 | [事件系统](../architecture/event-system.md) | 事件分发机制 |
| 多文件拼接流程 | 流程图 | [插件协作](../architecture/collaboration.md) | 文件夹浏览场景 |
| 批注创建流程 | 流程图 | [事件系统](../architecture/event-system.md) | 批注功能流程 |
| 文档生命周期 | 状态图 | - | 文档状态变化 |
| 自定义块渲染流程 | 时序图 | [渲染系统](../architecture/render.md) | 渲染分发机制 |
| 图片处理流程 | 时序图 | [资源处理](../architecture/resource-system.md) | 资源加载机制 |
| 完整协作场景 | 时序图 | [插件协作](../architecture/collaboration.md) | 多插件协作 |
| Document 结构 | 类图 | [数据模型](../architecture/model.md) | 文档数据结构 |
| Block 结构 | 类图 | [数据模型](../architecture/model.md) | 块数据结构 |

---

## 相关文档

- [术语表](./glossary.md) - 标准术语定义
- [架构概览](../architecture/overview.md) - 架构设计概览
- [设计图表集](../design-diagrams.md) - 完整图表集合
