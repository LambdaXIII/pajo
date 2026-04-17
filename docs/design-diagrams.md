# Pajo 设计图表集

本文档是 Pajo 架构设计的图表索引，包含所有核心图表。各模块文档中也有相关图表，图文就近便于阅读。

---

## 1. 架构概览

### 1.1 系统架构

> 来源：[架构概览](architecture/overview.md)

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

---

## 2. 核心层

### 2.1 插件生命周期

> 来源：[核心层设计](architecture/core.md)

```mermaid
flowchart LR
    A[加载] --> B[初始化]
    B --> C[运行]
    C --> D[卸载]
```

---

## 3. 数据模型

### 3.1 Document 结构

> 来源：[数据模型](architecture/model.md)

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

### 3.2 Block 结构

> 来源：[数据模型](architecture/model.md)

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

---

## 4. 插件系统

### 4.1 插件接口概览

> 来源：[插件系统](architecture/plugin.md)

```mermaid
flowchart TB
    subgraph Interfaces["插件接口"]
        P["Parser<br/>文件解析"]
        BR["BlockRenderer<br/>块渲染"]
        RH["ResourceHandler<br/>资源处理"]
        EH["EventHandler<br/>事件处理"]
    end
    
    subgraph Core["核心系统"]
        PR["解析器注册表"]
        RR["渲染器注册表"]
        RHR["资源处理器注册表"]
        ED["事件分发器"]
    end
    
    P --> PR
    BR --> RR
    RH --> RHR
    EH --> ED
```

### 4.2 插件生命周期

> 来源：[插件系统](architecture/plugin.md)

```mermaid
flowchart LR
    A[加载插件] --> B[调用 initialize]
    B --> C{成功?}
    C -->|是| D[插件运行]
    C -->|否| E[卸载插件]
    D --> F[调用 shutdown]
    F --> E
```

---

## 5. 渲染系统

### 5.1 渲染器注册表

> 来源：[渲染系统](architecture/render.md)

```mermaid
flowchart TB
    subgraph Registry["渲染器注册表"]
        Builtin["内置渲染器<br/>HeadingRenderer<br/>ParagraphRenderer<br/>CodeRenderer<br/>..."]
        Custom["自定义渲染器<br/>yaml_front_matter → YamlRenderer<br/>mermaid → MermaidRenderer"]
    end
    
    subgraph Render["渲染流程"]
        Block["Block"] --> Check{"块类型?"}
        Check -->|"内置"| Builtin
        Check -->|"Custom"| Lookup["查找注册表"]
        Lookup --> Found{"找到?"}
        Found -->|"是"| Custom
        Found -->|"否"| Default["默认占位"]
    end
```

### 5.2 自定义块渲染流程

> 来源：[渲染系统](architecture/render.md)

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

---

## 6. 事件系统

### 6.1 事件分发器

> 来源：[事件系统](architecture/event.md)

```mermaid
flowchart TB
    subgraph Source["事件源"]
        UI["用户界面"]
        Plugin["插件"]
        Core["核心系统"]
    end
    
    subgraph Dispatcher["事件分发器"]
        Queue["事件队列"]
        Handlers["处理器映射"]
    end
    
    subgraph Handlers2["事件处理器"]
        H1["批注插件"]
        H2["系统处理器"]
        H3["其他插件"]
    end
    
    Source -->|"发送事件"| Queue
    Queue -->|"分发"| Handlers
    Handlers --> H1
    Handlers --> H2
    Handlers --> H3
```

### 6.2 批注创建流程

> 来源：[事件系统](architecture/event.md)

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as 界面
    participant ED as 事件分发器
    participant AN as 批注插件
    participant Core as 核心系统
    
    User->>UI: 选中文本
    UI->>ED: TextSelect 事件
    ED->>AN: 通知订阅者
    AN->>Core: 获取 Block 信息
    Core-->>AN: Block + SourceInfo
    AN->>AN: 显示批注对话框
    User->>AN: 输入批注内容
    AN->>AN: 保存批注
```

---

## 7. 资源处理

### 7.1 资源处理器注册表

> 来源：[资源处理](architecture/resource.md)

```mermaid
flowchart TB
    subgraph Registry["资源处理器注册表"]
        MIME["MIME 类型映射<br/>image/jpeg → JpegHandler<br/>image/svg+xml → SvgHandler"]
        EXT["扩展名映射<br/>jpg → JpegHandler<br/>svg → SvgHandler"]
    end
    
    subgraph Handlers["资源处理器"]
        Jpeg["JpegHandler"]
        Png["PngHandler"]
        Svg["SvgHandler"]
        WebP["WebPHandler"]
    end
    
    Registry --> Handlers
```

### 7.2 图片处理流程

> 来源：[资源处理](architecture/resource.md)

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

---

## 8. 插件协作

### 8.1 插件通信原则

> 来源：[插件协作](architecture/collaboration.md)

```mermaid
flowchart LR
    subgraph Valid["✓ 正确"]
        P1["插件A"] -->|"请求"| C["核心"]
        C -->|"调用"| P2["插件B"]
    end
    
    subgraph Invalid["✗ 错误"]
        PA["插件A"] -.->|"直接调用"| PB["插件B"]
    end
    
    style Invalid fill:#ffe0e0
```

### 8.2 多文件拼接流程

> 来源：[插件协作](architecture/collaboration.md)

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
    MD-->>Core: Vec<Block> + SourceInfo
    Core-->>FB: Vec<Block> + SourceInfo
    
    FB->>Core: 请求解析 main.md
    Core->>MD: parse(main.md)
    MD-->>Core: Vec<Block> + SourceInfo
    Core-->>FB: Vec<Block> + SourceInfo
    
    Note over FB: 拼接所有 Block
    
    FB-->>Core: Document {<br/>  source: Composite([...]),<br/>  blocks: [...]<br/>}
    
    Core->>Core: 设置当前 Document
```

### 8.3 来源追踪链

> 来源：[插件协作](architecture/collaboration.md)

```mermaid
flowchart TB
    subgraph Scenario["场景：文件夹浏览"]
        FB["文件夹浏览插件<br/>provider"]
        MD["Markdown插件<br/>parser"]
        File["notes/chapter1/main.md<br/>file"]
        Lines["第 42-45 行<br/>line_range"]
    end
    
    subgraph Result["SourceInfo"]
        S1["provider: folder_browser"]
        S2["parser: markdown"]
        S3["file: notes/chapter1/main.md"]
        S4["line_range: 42..45"]
    end
    
    FB --> S1
    MD --> S2
    File --> S3
    Lines --> S4
```

### 8.4 完整协作场景

> 来源：[插件协作](architecture/collaboration.md)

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
    MD-->>Core: Vec<Block>
    Core-->>FB: Vec<Block>
    
    Note over MD: intro.md 包含图片引用
    
    FB->>Core: 请求解析 main.md
    Core->>MD: parse(main.md)
    MD-->>Core: Vec<Block> (含 Block::Image)
    Core-->>FB: Vec<Block>
    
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

---

## 图表索引

| 图表 | 所在文档 | 说明 |
|------|----------|------|
| 系统架构 | [架构概览](architecture/overview.md) | 整体架构层次 |
| 插件生命周期 | [核心层设计](architecture/core.md) | 插件加载到卸载 |
| Document 结构 | [数据模型](architecture/model.md) | 文档数据结构 |
| Block 结构 | [数据模型](architecture/model.md) | 块数据结构 |
| 插件接口概览 | [插件系统](architecture/plugin.md) | 四大接口 |
| 渲染器注册表 | [渲染系统](architecture/render.md) | 渲染分发机制 |
| 事件分发器 | [事件系统](architecture/event.md) | 事件分发机制 |
| 资源处理器注册表 | [资源处理](architecture/resource.md) | 资源加载机制 |
| 多文件拼接流程 | [插件协作](architecture/collaboration.md) | 文件夹浏览场景 |
| 来源追踪链 | [插件协作](architecture/collaboration.md) | 批注追踪原理 |
