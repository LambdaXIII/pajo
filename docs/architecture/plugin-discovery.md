# 插件发现机制

本文档描述 Pajo 的插件发现（Plugin Discovery）机制，包括插件清单格式、加载流程、状态管理和设计决策。

---

## 概述

### 设计背景

Pajo 遵循"核心极简，能力外延"的设计理念，所有业务功能通过插件实现。插件发现机制是连接核心系统与插件的桥梁，负责：

- 定位和识别有效插件
- 验证插件清单的完整性
- 管理插件的生命周期
- 处理插件间的依赖关系

### 设计目标

1. **静态优先**：Rust 生态倾向静态链接，优先采用编译期集成
2. **动态可选**：通过 feature gate 提供运行时动态加载能力
3. **部分容错**：单个插件失败不影响其他插件加载，系统尽量保持可用
4. **声明式依赖**：插件声明其依赖和提供的功能，系统进行拓扑排序

---

## 核心设计原则

### 1. 清单驱动

每个插件通过 `pajo.toml` 清单文件声明其元信息、入口点和功能接口。核心系统在加载时读取清单，无需运行时反射。

### 2. 位置约定

插件位置符合 XDG 规范，支持用户级和系统级两处部署：

| 位置 | 环境变量 | 说明 |
|------|----------|------|
| 用户插件目录 | `$PAJO_DATA_DIR/plugins/` | 用户安装的插件 |
| 系统插件目录 | `$EXECUTABLE_DIR/plugins/` | 随应用分发的插件 |

### 3. 动态加载机制

插件通过 libloading 实现运行时动态加载：

```
插件目录结构
$EXECUTABLE_DIR/plugins/
├── pajo_markdown.dll      # Windows
├── libpajo_markdown.so    # Linux
└── libpajo_markdown.dylib # macOS
```

插件编译为 cdylib，主程序在启动时扫描插件目录并通过 `create_plugin()` 入口函数动态加载。

### 4. 文件格式预注册

文件格式（FileFormat）必须在 `initialize()` 前注册，确保 UI 尽早获取格式列表供用户选择。

---

## 架构图

```mermaid
flowchart TB
    subgraph Discovery["插件发现"]
        Location["位置扫描"]
        Manifest["清单解析"]
        Validator["清单校验"]
    end

    subgraph Registry["注册表管理"]
        FR["FileFormatRegistry<br/>文件格式注册表"]
        PR["ParserRegistry<br/>解析器注册表"]
        RR["RendererRegistry<br/>渲染器注册表"]
    end

    subgraph Lifecycle["生命周期管理"]
        SM["StateMachine<br/>状态机"]
        DM["DependencyManager<br/>依赖管理器"]
    end

    Location --> Manifest
    Manifest --> Validator
    Validator --> FR
    Validator --> PR
    Validator --> RR

    FR --> DM
    PR --> DM
    RR --> DM
    DM --> SM
```

### 组件职责

| 组件 | 职责 |
|------|------|
| LocationScanner | 扫描插件目录，发现候选插件 |
| ManifestParser | 解析 pajo.toml 清单文件 |
| ManifestValidator | 校验清单完整性、版本兼容性 |
| FileFormatRegistry | 管理已注册的文件格式 |
| DependencyManager | 构建依赖图，执行拓扑排序 |
| StateMachine | 管理插件状态转换 |

---

## 数据结构设计

### PluginManifest / 插件清单

插件清单采用 TOML 格式，位于插件根目录的 `pajo.toml`：

```toml
[plugin]
id = "pajo.markdown"
name = "Markdown Parser"
version = "0.1.0"
description = "解析 Markdown 文档为 Block 序列"
entry = "pajo_markdown"  # Rust crate 名称

[plugin.dependencies]
pajo-core = "0.1.0"

[[file_formats]]
name = "Markdown Document"
extensions = ["md", "markdown"]
mime_type = "text/markdown"
```

### FileFormatDeclaration / 文件格式声明

```rust
pub struct FileFormatDeclaration {
    pub name: String,           // 格式名称，如 "Markdown Document"
    pub extensions: Vec<String>, // 支持的扩展名，如 ["md", "markdown"]
    pub mime_type: String,       // MIME 类型，如 "text/markdown"
}
```

### PluginMetadata / 插件元数据

```rust
pub struct PluginMetadata {
    pub id: PluginId,
    pub name: String,
    pub version: Version,
    pub entry: String,           // crate 名称
    pub dependencies: Vec<PluginId>,
    pub file_formats: Vec<FileFormatDeclaration>,
}
```

### PluginState / 插件状态

```rust
pub enum PluginState {
    Discovered,      // 已发现，待解析
    Resolved,       // 清单已解析，待加载
    Loading,        // 正在加载
    Initializing,   // 正在初始化
    Active,         // 已激活
    ShuttingDown,   // 正在关闭
    Unloaded,       // 已卸载
}
```

---

## 插件状态机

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
    Active --> Active: 部分功能降级
```

### 状态转换说明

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

## 流程设计

### 插件发现流程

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

### 插件加载流程

```mermaid
sequenceDiagram
    participant Orch as 协调器
    participant DM as 依赖管理器
    participant SM as 状态机
    participant Plugin as 插件实例

    Orch->>DM: 请求加载插件
    DM->>DM: 拓扑排序依赖图
    DM-->>Orch: 加载顺序

    loop 按顺序加载
        Orch->>SM: 设置状态 Loading
        Orch->>Plugin: 调用入口点
        Plugin-->>Orch: 返回 Plugin 实例

        Orch->>SM: 设置状态 Initializing
        Orch->>Plugin: 调用 initialize(api)
        Plugin-->>Orch: 注册 Parser/Renderer

        Orch->>SM: 设置状态 Active
    end

    Orch-->>App: 所有插件加载完成
```

### 文件格式注册时机

```mermaid
sequenceDiagram
    participant Core as 核心系统
    participant Plugin as 插件
    participant Registry as FileFormatRegistry

    Core->>Plugin: 调用 initialize()
    Note over Plugin: 此时可调用<br/>api.register_file_format()

    Plugin->>Registry: register_file_format(markdown)
    Registry-->>Plugin: 注册成功
    Note over Registry: UI 可立即看到<br/>新增的格式选项

    Plugin-->>Core: initialize() 返回 Ok
    Core->>Core: 继续其他插件初始化
```

---

## 接口设计

### 核心接口

```rust
/// 插件发现器
pub trait PluginDiscoverer: Send {
    /// 发现所有可用插件
    fn discover(&self) -> Result<Vec<PluginMetadata>, DiscoverError>;

    /// 扫描特定目录
    fn scan_dir(&self, path: &Path) -> Result<Vec<PluginMetadata>, DiscoverError>;
}

/// 插件加载器
pub trait PluginLoader: Send {
    /// 加载插件实例
    fn load(&self, metadata: &PluginMetadata) -> Result<Box<dyn Plugin>, LoadError>;

    /// 卸载插件
    fn unload(&self, id: &PluginId) -> Result<(), UnloadError>;
}

/// 插件初始化器
pub trait PluginInitializer: Send {
    /// 初始化插件
    fn initialize(&self, plugin: &mut dyn Plugin, api: &mut PluginApi) -> Result<(), InitError>;

    /// 关闭插件
    fn shutdown(&self, plugin: &mut dyn Plugin) -> Result<(), ShutdownError>;
}
```

### PluginApi 扩展

```rust
impl PluginApi {
    /// 注册文件格式（在 initialize() 前调用）
    pub fn register_file_format(&mut self, format: FileFormatDeclaration);

    /// 注册解析器
    pub fn register_parser(&mut self, parser: Box<dyn Parser>);

    /// 注册渲染器工厂
    pub fn register_renderer(&mut self, factory: Box<dyn BlockRendererFactory>);

    /// 注册资源处理器
    pub fn register_handler(&mut self, handler: Box<dyn ResourceHandler>);

    /// 订阅事件
    pub fn subscribe(&mut self, event_type: EventType, handler: Box<dyn EventHandler>);
}
```

### 清单解析器

```rust
pub struct TomlManifestParser;

impl TomlManifestParser {
    /// 从文件路径解析清单
    pub fn parse(path: &Path) -> Result<PluginMetadata, ManifestError>;

    /// 验证清单完整性
    pub fn validate(metadata: &PluginMetadata) -> Result<(), ManifestError>;
}
```

---

## 设计决策

### 决策 1：采用 TOML 作为清单格式

**选项**：
- TOML
- JSON
- YAML
-RON（Rust Object Notation）

**选择**：TOML

**理由**：
- Rust 生态的惯用格式，Cargo.lock 和配置文件广泛采用
- 人类可读、结构清晰
- 解析库成熟（toml crate）
- 相比 JSON 更适合配置场景，相比 YAML 无缩进敏感问题

### 决策 2：XDG 规范作为插件位置基准

**选项**：
- 固定单一目录
- XDG 规范
- Windows 注册表
- macOS Bundle

**选择**：XDG 规范 + 可执行文件同目录

**理由**：
- Linux/Unix 生态标准，Windows 和 macOS 可做适配
- 支持用户级安装（无需管理员权限）
- 支持系统级分发（随应用安装）
- `$EXECUTABLE_DIR/plugins/` 便于 portable 发行

### 决策 3：静态分发优先，动态加载可选

**选项**：
- 纯静态链接
- 纯动态加载
- 静态优先 + 动态可选

**选择**：静态优先 + `dynamic-plugins` feature

**理由**：
- Rust 生态偏好静态链接，避免 FFI 复杂度
- 静态链接保证性能，消除运行时加载失败风险
- 动态加载作为可选特性，满足第三方插件分发需求
- 通过 Cargo feature 控制，避免默认复杂度

### 决策 4：清单解析失败不阻塞其他插件

**选项**：
- 全部失败则整体失败
- 部分失败继续加载

**选择**：部分失败继续加载

**理由**：
- 用户可能安装多个插件，一个损坏不影响其他
- 提供更好的调试体验：部分插件可用
- 最终用户看到的是"部分功能缺失"而非"完全无法启动"
- 通过日志记录失败插件，供用户排查

### 决策 5：默认内置空插件

**选择**：内置一个空插件确保系统可运行

**理由**：
- 无论是否有第三方插件，应用始终可启动
- 提供功能完整的占位符
- 便于测试核心系统而不依赖插件

---

## 依赖管理

### 依赖声明

```toml
[plugin.dependencies]
pajo-core = "0.1.0"
other-plugin = ">=0.2.0"
```

### 拓扑排序

```rust
pub struct DependencyGraph {
    nodes: HashMap<PluginId, PluginMetadata>,
    edges: HashMap<PluginId, Vec<PluginId>>,  // 依赖 -> 被依赖者
}

impl DependencyGraph {
    /// 执行拓扑排序，返回加载顺序
    pub fn topological_sort(&self) -> Result<Vec<PluginId>, CycleError>;

    /// 检测循环依赖
    pub fn detect_cycles(&self) -> Option<Vec<PluginId>>;
}
```

### 加载顺序示例

假设依赖关系：
- A 无依赖
- B 依赖 A
- C 依赖 A
- D 依赖 B 和 C

拓扑排序结果：`A → B → C → D` 或 `A → C → B → D`

---

## 未来扩展

### 插件配置管理

- 插件配置文件持久化
- 插件启用/禁用状态管理
- 配置热更新（无需重启应用）

### 插件市场集成

- 从远程仓库发现和安装插件
- 版本自动更新
- 签名验证

### 插件沙箱隔离

- 资源限制（内存、CPU）
- 能力声明与授权
- 进程隔离

---

## 相关文档

- [插件系统](plugin.md)
- [架构概览](overview.md)
- [术语表](../glossary.md)
