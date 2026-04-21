# 插件系统架构

本文档描述 Pajo 插件系统的整体架构设计，整合插件接口、生命周期、发现机制和动态加载。

---

## 设计理念

**核心极简，能力外延** —— 核心只提供基础设施，所有业务功能通过插件实现。

### 设计目标

1. **静态优先**：Rust 生态倾向静态链接，优先采用编译期集成
2. **动态可选**：通过 feature gate 提供运行时动态加载能力
3. **部分容错**：单个插件失败不影响其他插件加载
4. **声明式依赖**：插件声明其依赖，系统进行拓扑排序

---

## 架构概览

```mermaid
flowchart TB
    subgraph Core["核心系统"]
        PS[PluginSystem<br/>插件系统协调器]
        PR[ParserRegistry<br/>解析器注册表]
        RR[RendererRegistry<br/>渲染器注册表]
        RHR[ResourceHandlerRegistry<br/>资源处理器注册表]
        ED[EventDispatcher<br/>事件分发器]
        PM[PanelManager<br/>面板管理器]
    end

    subgraph Interfaces["插件接口"]
        Parser[Parser<br/>文件解析]
        BRF[BlockRendererFactory<br/>块渲染器工厂]
        RH[ResourceHandler<br/>资源处理]
        EH[EventHandler<br/>事件处理]
        PP[PanelProvider<br/>面板提供]
    end

    subgraph Lifecycle["生命周期管理"]
        Loader[PluginLoader<br/>加载器]
        SM[StateMachine<br/>状态机]
        DM[DependencyManager<br/>依赖管理器]
    end

    PS --> Loader
    Loader --> SM
    SM --> DM
    
    Parser --> PR
    BRF --> RR
    RH --> RHR
    EH --> ED
    PP --> PM
```

---

## 插件接口

### 接口概览

| 接口 | 职责 | 注册时机 |
|------|------|----------|
| Parser | 解析文件内容为 Block 序列 | initialize() |
| BlockRendererFactory | 创建特定类型 Block 的渲染器 | initialize() |
| ResourceHandler | 处理特定类型资源 | initialize() |
| EventHandler | 响应用户交互事件 | initialize() |
| PanelProvider | 提供侧边栏或底部栏面板 | initialize() |

### Parser / 解析器

解析文件内容为 Block 序列。

**核心方法**：
- `name()`: 解析器名称
- `supported_extensions()`: 支持的文件扩展名
- `parse()`: 解析文件内容

### BlockRendererFactory / 块渲染器工厂

创建特定类型 Block 的渲染器。

**核心方法**：
- `block_type_id()`: 支持的块类型标识符
- `priority()`: 优先级（数值越大优先级越高）
- `create()`: 创建渲染器实例

**优先级机制**：
- 内置渲染器优先级为 0
- 插件可使用更高优先级覆盖内置渲染器

### ResourceHandler / 资源处理器

处理特定类型资源。

**核心方法**：
- `mime_types()`: 支持的 MIME 类型
- `extensions()`: 支持的文件扩展名
- `load()`: 加载资源，返回原始字节数据

**设计说明**：`load()` 返回 `Vec<u8>` 而非 GUI 框架特定类型，确保核心层不依赖 GUI 框架。

### EventHandler / 事件处理器

响应用户交互事件。

**核心方法**：
- `handle()`: 处理事件
- `interested_events()`: 感兴趣的事件类型

### PanelProvider / 面板提供者

提供侧边栏或底部栏面板。

**核心方法**：
- `id()`: 面板唯一标识
- `title()`: 面板标题
- `render()`: 渲染面板

---

## 插件主接口

### Plugin Trait

所有插件必须实现的核心接口。

**核心方法**：
- `id()`: 插件唯一标识
- `name()`: 插件名称
- `version()`: 插件版本
- `initialize()`: 初始化插件，注册能力
- `shutdown()`: 卸载插件，清理资源

### PluginApi

核心提供给插件的能力集合。

**注册方法**：
- `register_parser()`: 注册解析器
- `register_renderer()`: 注册渲染器工厂
- `register_handler()`: 注册资源处理器
- `subscribe()`: 订阅事件
- `register_file_format()`: 注册文件格式

---

## 插件生命周期

### 状态机

```mermaid
stateDiagram-v2
    [*] --> Discovered
    Discovered --> Resolved: 清单解析成功
    Resolved --> Loading: 加载动态库
    Loading --> Initializing: 调用入口点
    Initializing --> Active: initialize() 完成
    Active --> ShuttingDown: shutdown() 调用
    ShuttingDown --> Unloaded: 资源释放
    Discovered --> Unloaded: 清单解析失败
    Loading --> Unloaded: 加载失败
    Initializing --> Unloaded: 初始化失败
```

### 状态说明

| 状态 | 进入条件 | 允许的操作 |
|------|----------|-----------|
| Discovered | 扫描到 pajo.toml | 解析清单 |
| Resolved | 清单解析成功 | 加载插件 |
| Loading | 开始加载 | 执行入口点 |
| Initializing | 入口点返回 | 调用 initialize() |
| Active | 初始化完成 | 提供服务 |
| ShuttingDown | 收到关闭信号 | 执行清理 |
| Unloaded | 清理完成 | 释放内存 |

---

## 插件发现机制

### 位置约定

遵循 XDG 规范，支持用户级和系统级部署：

| 位置 | 环境变量 | 说明 |
|------|----------|------|
| 用户插件目录 | `$PAJO_DATA_DIR/plugins/` | 用户安装的插件 |
| 系统插件目录 | `$EXECUTABLE_DIR/plugins/` | 随应用分发的插件 |

### 插件清单

每个插件通过 `pajo.toml` 清单文件声明元信息：

```toml
[plugin]
id = "pajo.markdown"
name = "Markdown Parser"
version = "0.1.0"
description = "解析 Markdown 文档"
entry = "pajo_markdown"

[plugin.dependencies]
pajo-core = "0.1.0"

[[file_formats]]
name = "Markdown Document"
extensions = ["md", "markdown"]
mime_type = "text/markdown"
```

### 发现流程

```mermaid
sequenceDiagram
    participant App as 应用启动
    participant Scanner as 位置扫描器
    participant Parser as 清单解析器
    participant Validator as 清单校验器
    participant Registry as 注册表

    App->>Scanner: 启动插件扫描
    Scanner->>Scanner: 扫描用户插件目录
    Scanner->>Scanner: 扫描系统插件目录
    Scanner-->>Parser: 发现候选清单

    Parser->>Parser: 解析 pajo.toml
    Parser-->>Validator: PluginMetadata

    Validator->>Validator: 校验必需字段
    Validator->>Validator: 校验版本兼容性
    Validator-->>Registry: 注册 FileFormat

    Registry-->>App: 发现完成
```

---

## 动态加载机制

动态加载允许在运行时加载第三方插件，无需重新编译主程序。

### 加载原理

1. **加载动态库**：使用平台 API 加载动态库文件
2. **查找符号**：获取 `create_plugin` 入口函数
3. **调用入口**：创建插件实例
4. **转换所有权**：管理插件实例生命周期

### 入口函数

插件必须导出标准入口函数：

```
fn create_plugin() -> *mut dyn Plugin
```

### 加载流程

```mermaid
sequenceDiagram
    participant App as 主程序
    participant Loader as PluginLoader
    participant Plugin as 插件库

    App->>Loader: load_plugin(path)
    Loader->>Plugin: 加载动态库
    Loader->>Plugin: 获取入口函数
    Loader->>Plugin: 创建插件实例
    Plugin-->>Loader: 插件实例
    Loader-->>App: 插件对象

    App->>Plugin: initialize(api)
    Plugin-->>App: 初始化完成
```

详细实现请参考 [动态加载机制](../implementation/dynamic-loading.md)。

---

## 依赖管理

### 依赖声明

插件在清单中声明依赖：

```toml
[plugin.dependencies]
pajo-core = "0.1.0"
other-plugin = ">=0.2.0"
```

### 拓扑排序

系统根据依赖关系构建依赖图，执行拓扑排序确定加载顺序。

**示例**：
- A 无依赖
- B 依赖 A
- C 依赖 A
- D 依赖 B 和 C

**加载顺序**：`A → B → C → D` 或 `A → C → B → D`

---

## 内置插件

| 插件 | 功能 | 扩展点 |
|------|------|--------|
| Markdown Parser | 解析 .md 文件 | Parser |
| 内置渲染器 | 渲染 heading/paragraph/code 等 | BlockRendererFactory |
| 批注插件 | 文本选择、批注创建 | EventHandler, PanelProvider |
| 大纲面板 | 显示文档标题结构 | PanelProvider |
| 文件浏览 | 文件夹作为 Document 展示 | Parser, BlockRendererFactory |

---

**父文档**: [文档索引](../INDEX.md) > [架构设计](../INDEX.md#架构设计) > [架构概览](overview.md)

**相关文档**:
- [插件开发指南](../implementation/plugin-dev.md) - 如何开发 Pajo 插件
- [动态加载实现](../implementation/dynamic-loading.md) - 动态加载机制详解
- [架构概览](overview.md) - 系统整体架构
- [核心概念](../concepts/core-concepts.md) - Plugin、Parser、BlockRenderer 等核心概念
- [数据模型](data-model.md) - 核心数据结构
- [术语表](../glossary.md) - 标准术语定义
