# 三层架构详解

本文档详细描述 Pajo 主程序的三层架构：框架层、引擎层和协调层。

---

## 架构总览

```mermaid
flowchart TB
    subgraph Framework["框架层 Framework"]
        FW_Window["窗口管理"]
        FW_Event["事件系统"]
        FW_Theme["主题系统"]
        FW_Config["配置管理"]
    end

    subgraph Engine["引擎层 Engine"]
        EN_Render["渲染引擎"]
        EN_Layout["布局引擎"]
        EN_Resource["资源管理"]
        EN_Virtual["虚拟化"]
    end

    subgraph Orchestrator["协调层 Orchestrator"]
        OR_Plugin["插件生命周期"]
        OR_Route["事件路由"]
        OR_Doc["文档加载协调"]
        OR_Panel["面板管理"]
    end

    Framework --> Engine
    Engine --> Orchestrator
    Orchestrator --> Plugin["插件系统"]

    style Framework fill:#e3f2fd
    style Engine fill:#e8f5e9
    style Orchestrator fill:#fff3e0
```

---

## 框架层 (Framework)

框架层提供基础设施，不处理业务逻辑。它是整个应用的基石，为上层提供通用能力。

### 窗口管理

负责应用程序窗口的创建、配置和生命周期管理。

**核心职责**：窗口创建与初始化、窗口配置、生命周期事件处理、GUI 框架集成

**设计要点**：窗口管理器是单例，提供窗口状态查询接口，支持窗口事件回调注册

### 事件系统

提供事件的定义、分发和订阅机制，是应用内通信的基础设施。

**核心职责**：事件类型定义、事件分发机制、事件订阅管理、事件队列处理

**事件分类**：

| 类型 | 说明 | 示例 |
|------|------|------|
| AppEvent | 应用级别事件 | 文档打开/关闭、主题变化 |
| UserEvent | 用户交互事件 | 点击、选择、折叠 |

**设计要点**：支持同步和异步事件处理，事件处理器可按优先级排序，避免事件循环

> 详细设计见 [事件系统](event.md)

### 主题系统

负责主题的加载、管理和样式查询，支持界面外观的定制。

**核心职责**：主题文件加载、样式规则管理、样式查询接口、主题切换支持

**设计要点**：支持多主题并存，样式继承和覆盖机制，运行时主题切换

### 配置管理

负责应用配置的读写、验证和默认值管理。

**核心职责**：配置文件读写、配置项验证、默认值管理、配置变更通知

**设计要点**：配置项分层（全局配置、项目配置），支持配置热重载，配置变更触发事件

---

## 引擎层 (Engine)

引擎层提供核心能力引擎，是应用的功能核心。

### 渲染引擎

负责 Block 的渲染管理和绘制调度。

**核心职责**：BlockRenderer 实例管理、RenderContext 提供、绘制调度和优化、渲染缓存管理

**渲染流程**：

```mermaid
sequenceDiagram
    participant Doc as 文档
    participant RM as RendererManager
    participant R as Renderer

    Doc->>RM: 加载文档
    loop 每个 Block
        RM->>R: 创建 Renderer 实例
    end

    loop 每帧
        RM->>RM: update_all()
        Note over RM: 更新所有 Renderer（包括视口外）
        RM->>RM: render_viewport()
        Note over RM: 仅渲染视口内 Renderer
    end
```

**设计要点**：每个 Block 对应一个 Renderer 实例，视口外不渲染但继续更新，支持增量渲染和缓存

> 详细设计见 [渲染系统](render.md)

### 布局引擎

负责文档的布局计算和视口管理。

**核心职责**：布局计算、视口管理、滚动处理、高度估算

**设计要点**：支持动态布局调整，高度估算用于虚拟化，布局变化触发重新渲染

### 资源管理

负责图片、字体等资源的加载和缓存。

**核心职责**：图片加载和缓存、字体管理、资源生命周期、异步加载支持

**设计要点**：资源按需加载，支持内存缓存和磁盘缓存，异步加载不阻塞 UI

> 详细设计见 [资源管理](resource.md)

### 虚拟化

负责可见性计算和性能优化，确保大文档流畅滚动。

**核心职责**：可见性计算、高度估算、滚动优化、内存管理

**虚拟化原理**：

```mermaid
flowchart LR
    subgraph Viewport["视口"]
        V1["Block 1"]
        V2["Block 2"]
        V3["Block 3"]
    end

    subgraph Outside["视口外"]
        O1["Block 4"]
        O2["Block 5"]
        O3["..."]
    end

    V1 -->|"render()"| Render["渲染"]
    V2 -->|"render()"| Render
    V3 -->|"render()"| Render

    O1 -->|"update() only"| Update["更新"]
    O2 -->|"update() only"| Update

    style Viewport fill:#e8f5e9
    style Outside fill:#f5f5f5
```

**设计要点**：仅渲染视口内的 Block，视口外的 Block 继续更新（支持动画、异步任务），高度估算用于滚动条计算

---

## 协调层 (Orchestrator)

协调层连接框架、引擎和插件，负责业务协调和生命周期管理。

### 插件生命周期

负责插件的加载、初始化、启用/禁用和卸载。

**生命周期阶段**：

```mermaid
stateDiagram-v2
    [*] --> Discovered: 发现插件
    Discovered --> Loaded: 加载插件
    Loaded --> Initialized: 初始化
    Initialized --> Enabled: 启用
    Enabled --> Disabled: 禁用
    Disabled --> Enabled: 启用
    Enabled --> Unloaded: 卸载
    Disabled --> Unloaded: 卸载
    Unloaded --> [*]
```

**核心职责**：插件发现和加载、插件初始化和配置、插件启用/禁用状态管理、插件卸载和资源清理

**设计要点**：支持动态加载和卸载，插件依赖管理，插件隔离和错误处理

> 详细设计见 [插件系统](plugin.md)

### 事件路由

负责用户输入到插件处理再到界面更新的事件流转。

**事件流转流程**：

```mermaid
flowchart LR
    Input["用户输入"] --> ED["事件分发器"]
    ED --> P1["插件 1"]
    ED --> P2["插件 2"]
    ED --> P3["系统处理器"]
    P1 --> Update["界面更新"]
    P2 --> Update
    P3 --> Update
```

**核心职责**：事件分发策略、插件事件订阅管理、事件优先级处理、事件传播控制

**设计要点**：支持事件拦截和消费，插件可订阅特定事件类型，避免事件循环

### 文档加载协调

负责文档加载的完整流程协调。

**加载流程**：

```mermaid
sequenceDiagram
    participant User as 用户
    participant OR as 协调层
    participant PR as 解析器注册表
    participant Parser as 解析器
    participant RM as 渲染管理器

    User->>OR: 打开文档
    OR->>PR: 查找解析器（按扩展名）
    PR-->>OR: 返回解析器
    OR->>Parser: 解析文档
    Parser-->>OR: 返回 Block 序列
    loop 每个 Block
        OR->>RM: 创建 Renderer 实例
    end
    OR-->>User: 文档加载完成
```

**核心职责**：文件读取和格式识别、解析器选择和调用、Block 构建和验证、Renderer 创建和初始化

**设计要点**：支持多格式文档，解析器按扩展名匹配，渲染器按优先级选择

### 面板管理

负责侧边栏、底部栏、浮动面板的注册和布局。

**核心职责**：面板注册和管理、面板布局计算、面板显示/隐藏控制、面板交互协调

**面板类型**：

| 类型 | 说明 | 示例 |
|------|------|------|
| 侧边栏 | 左侧或右侧固定面板 | 大纲、文件浏览 |
| 底部栏 | 底部固定面板 | 状态栏 |
| 浮动面板 | 可拖动的浮动窗口 | 搜索、批注 |

**设计要点**：面板可由插件提供，支持面板拖动和调整大小，面板状态持久化

---

## 层次依赖关系

```mermaid
flowchart TB
    subgraph Layers["层次依赖"]
        F["框架层"]
        E["引擎层"]
        O["协调层"]
        P["插件系统"]
    end

    F -->|"提供基础设施"| E
    E -->|"提供核心能力"| O
    O -->|"协调插件"| P

    style F fill:#e3f2fd
    style E fill:#e8f5e9
    style O fill:#fff3e0
    style P fill:#f3e5f5
```

**依赖原则**：上层依赖下层，下层不依赖上层；同层模块间通过接口通信；插件系统是协调层的扩展点

---

**父文档**: [文档索引](../INDEX.md) > [架构设计](../INDEX.md#架构设计) > [架构概览](overview.md)

**相关文档**:
- [架构概览](overview.md) - 架构入口和设计哲学
- [数据模型](data-model.md) - 核心数据结构
- [事件系统](event-system.md) - 事件分类和处理
- [渲染系统](render-system.md) - 渲染引擎设计
- [插件系统架构](plugin-system.md) - 插件接口和生命周期
- [资源系统](resource-system.md) - 资源加载和缓存
