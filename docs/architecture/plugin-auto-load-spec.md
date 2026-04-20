# 插件自动发现与配置面板 - 规格文档

## 1. 概述

### 1.1 目标

实现插件自动发现机制和配置面板，使 Pajo 能够：

1. **自动加载 markdown 插件**：启动时扫描插件目录，自动加载并初始化插件
2. **正确打开 markdown 文件**：通过文件对话框选择或拖拽打开 markdown 文件
3. **配置面板**：显示已加载插件列表，支持启用/禁用插件

### 1.2 需求背景

当前问题：
- `PluginSystem::load()` 需要手动传入 `Box<dyn Plugin>`，无自动发现机制
- 文件过滤器硬编码为 `[".md", ".markdown"]`，未从 `FileFormatRegistry` 动态获取
- 打开 markdown 文件时报错 "无解析器"

## 2. 系统架构

### 2.1 组件关系

```mermaid
flowchart TB
    subgraph Core["核心系统 (pajo-core)"]
        PS["PluginSystem<br/>插件系统"]
        FR["FileFormatRegistry<br/>文件格式注册表"]
        PR["ParserRegistry<br/>解析器注册表"]
    end

    subgraph Discovery["插件发现 (新增)"]
        Scanner["PluginScanner<br/>插件扫描器"]
        Loader["PluginLoader<br/>插件加载器"]
        Manifest["PluginManifest<br/>插件清单"]
    end

    subgraph UI["UI 层 (pajo)"]
        App["PajoApp<br/>应用"]
        Config["ConfigPanel<br/>配置面板"]
        Dialog["FileDialog<br/>文件对话框"]
    end

    subgraph Plugin["插件"]
        Markdown["pajo-markdown<br/>Markdown 插件"]
    end

    Scanner --> Loader
    Loader --> PS
    PS --> PR
    PS --> FR
    Markdown --> PS

    App --> Dialog
    App --> Config
    App --> PS
    FR --> Dialog
```

### 2.2 插件清单格式

每个插件目录下包含 `pajo.toml` 清单文件：

```toml
[plugin]
id = "pajo.markdown"
name = "Markdown Parser"
version = "0.1.0"
description = "提供 Markdown 文档的解析和渲染支持"

[[file_formats]]
name = "Markdown Document"
extensions = ["md", "markdown"]
mime_type = "text/markdown"
```

### 2.3 插件目录结构

```
$EXECUTABLE_DIR/plugins/       # 系统插件目录（随应用分发）
    pajo-markdown/
        pajo.toml
        target/release/libpajo_markdown.dll   # Windows
        # target/release/libpajo_markdown.so  # Linux
        # target/release/libpajo_markdown.dylib # macOS

$PAJO_DATA_DIR/plugins/        # 用户插件目录
    pajo-epub/ (future)
        pajo.toml
```

## 3. 功能规格

### 3.1 插件自动发现

#### 3.1.1 扫描策略

| 步骤 | 操作 | 说明 |
|------|------|------|
| 1 | 扫描 `$EXECUTABLE_DIR/plugins/` | 加载随应用分发的插件 |
| 2 | 扫描 `$PAJO_DATA_DIR/plugins/` | 加载用户安装的插件 |
| 3 | 解析每个目录下的 `pajo.toml` | 读取插件清单 |
| 4 | 验证清单格式和必需字段 | 确保清单有效 |
| 5 | 按依赖顺序加载插件 | 拓扑排序 |

#### 3.1.2 清单解析

```rust
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PluginManifest {
    pub plugin: PluginMeta,
    pub file_formats: Vec<FileFormatSpec>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PluginMeta {
    pub id: PluginId,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FileFormatSpec {
    pub name: String,
    pub extensions: Vec<String>,
    pub mime_type: Option<String>,
}
```

#### 3.1.3 插件加载流程

```mermaid
sequenceDiagram
    participant PS as PluginSystem
    participant Scanner as PluginScanner
    participant Loader as PluginLoader
    participant Plugin as MarkdownPlugin

    PS->>Scanner: discover_plugins()
    Scanner->>Scanner: 扫描插件目录
    Scanner->>Scanner: 解析 pajo.toml
    Scanner-->>PS: Vec<PluginManifest>

    PS->>Loader: load_plugin(manifest)
    Loader->>Plugin: create_plugin_instance()
    Note over Plugin: 调用 create_plugin()<br/>创建插件实例
    Plugin-->>Loader: Box<dyn Plugin>

    Loader->>Loader: 注册文件格式
    Note right of Loader: 从清单预注册<br/>file_formats.register()
    Loader->>Plugin: initialize(api)
    Plugin-->>Loader: Ok(())

    Loader-->>PS: Ok(())
```

### 3.2 文件对话框集成

#### 3.2.1 动态文件过滤器

文件过滤器从 `FileFormatRegistry` 动态获取：

```rust
impl PajoApp {
    fn build_file_filters(&self) -> Vec<(String, Vec<String>)> {
        let mut filters = Vec::new();

        // 从 FileFormatRegistry 获取所有注册的格式
        for format in self.plugin_system.file_formats().formats() {
            filters.push((format.name.clone(), format.extensions.clone()));
        }

        // 添加"所有文件"过滤器
        filters.push(("所有文件".to_string(), vec!["*".to_string()]));

        filters
    }
}
```

#### 3.2.2 文件打开流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Dialog as FileDialog
    participant App as PajoApp
    participant PS as PluginSystem
    participant Parser as MarkdownParser

    User->>Dialog: 点击"打开文件"
    Dialog->>App: 请求文件过滤器
    App->>PS: file_formats()
    PS-->>App: Vec<FileFormat>
    App-->>Dialog: 过滤器列表
    Dialog-->>User: 显示文件选择器

    User->>Dialog: 选择 .md 文件
    Dialog->>App: open_file(path)
    App->>PS: parse(source, path)
    PS->>Parser: parse(source)
    Parser-->>PS: Vec<Block>
    PS-->>App: Document
    App-->>User: 显示文档
```

### 3.3 配置面板

#### 3.3.1 布局设计

```
+--------------------------------------------------+
|  设置                                             |
+--------------------------------------------------+
|  [+plugin_name]  ...   [v0.1.0]              [x]  |
|                                                   |
|  [已启用]                                           |
|                                                   |
|  [plugin_name]  ...   [v0.1.0]              [x]  |
|                                                   |
|  [已禁用]                                           |
|                                                   |
+--------------------------------------------------+
```

#### 3.3.2 面板功能

| 功能 | 说明 |
|------|------|
| 显示插件列表 | 显示已加载插件的名称、版本、状态 |
| 启用插件 | 勾选启用，保存到配置，重启后生效 |
| 禁用插件 | 取消勾选禁用，保存到配置，重启后生效 |
| 分组显示 | 按已启用/已禁用分组显示 |

#### 3.3.3 配置持久化

```toml
# $PAJO_DATA_DIR/config.toml

[plugins]
enabled = ["pajo.markdown"]
disabled = []
```

### 3.4 插件开关流程

```mermaid
flowchart TB
    A[用户点击配置面板] --> B[读取配置文件]
    B --> C[显示插件列表]
    C --> D{用户切换开关}
    D -->|启用| E[添加到 enabled 列表]
    D -->|禁用| F[添加到 disabled 列表]
    E --> G[保存配置文件]
    F --> G
    G --> H[重启应用生效]
```

## 4. 接口设计

### 4.1 新增模块

#### 4.1.1 PluginScanner

```rust
pub struct PluginScanner;

impl PluginScanner {
    pub fn new() -> Self;

    pub fn scan(&self) -> Result<Vec<PluginManifest>, ScanError>;

    pub fn scan_dir(&self, path: &Path) -> Result<Vec<PluginManifest>, ScanError>;
}

#[derive(Error, Debug)]
pub enum ScanError {
    #[error("目录不存在: {0}")]
    DirNotFound(PathBuf),

    #[error("清单解析失败: {path} - {source}")]
    ManifestParse { path: PathBuf, source: String },
}
```

#### 4.1.2 PluginLoader

```rust
pub struct PluginLoader;

impl PluginLoader {
    pub fn new(plugin_system: Arc<Mutex<PluginSystem>>) -> Self;

    pub fn load_from_manifest(&self, manifest: PluginManifest) -> Result<(), LoadError>;

    pub fn create_plugin_instance(&self, manifest: &PluginManifest) -> Result<Box<dyn Plugin>, LoadError>;
}
```

### 4.2 扩展现有模块

#### 4.2.1 PluginSystem 扩展

```rust
impl PluginSystem {
    /// 新增：发现并加载所有插件
    pub fn discover_and_load(&mut self) -> Result<Vec<PluginId>, DiscoverError> {
        // 1. 扫描插件目录
        // 2. 解析清单
        // 3. 依赖排序
        // 4. 按序加载
    }

    /// 新增：获取插件元数据列表
    pub fn plugins_metadata(&self) -> Vec<PluginMetadata>;

    /// 新增：根据 ID 获取插件元数据
    pub fn plugin_metadata(&self, id: &PluginId) -> Option<PluginMetadata>;
}
```

#### 4.2.2 ConfigPanel 组件

```rust
pub struct ConfigPanel {
    is_open: bool,
    enabled_plugins: Vec<PluginId>,
    disabled_plugins: Vec<PluginId>,
}

impl ConfigPanel {
    pub fn new() -> Self;

    pub fn show(&mut self, ui: &mut Ui, plugin_system: &PluginSystem);

    fn load_config(&mut self);
    fn save_config(&self);
}
```

## 5. 数据流

### 5.1 启动数据流

```
App::new()
  └── PluginSystem::new()
  └── PluginScanner::new()
  └── Config::load()  ──→ 读取 enabled/disabled 列表
  └── PluginScanner::scan()  ──→ 发现 pajo.toml
  └── Filter by config  ──→ 只加载 enabled 的插件
  └── PluginSystem::load(plugin)
       └── manifest.file_formats.register()
       └── plugin.initialize()
  └── App::setup_ui()
```

### 5.2 文件打开数据流

```
FileDialog::show_open_single_file()
  └── PajoApp::build_file_filters()
       └── FileFormatRegistry::formats()
  └── PajoApp::open_file(path)
       └── std::fs::read_to_string(path)
       └── PluginSystem::parse(content, path)
            └── ParserRegistry::find(extension)
            └── Parser::parse(content, path)
  └── Document::new(blocks)
  └── Render::render(document)
```

## 6. 错误处理

| 场景 | 处理方式 |
|------|----------|
| 插件目录不存在 | 跳过，创建日志记录 |
| 清单解析失败 | 跳过该插件，继续加载其他插件 |
| 插件初始化失败 | 跳过该插件，清理已注册内容 |
| 文件无解析器 | 显示错误提示："不支持的文件格式" |
| 解析失败 | 显示错误提示，包含错误详情 |

## 7. 配置格式

```toml
# $PAJO_DATA_DIR/config.toml

[app]
window_width = 1200
window_height = 800

[plugins]
enabled = ["pajo.markdown"]
disabled = []
```

## 8. 验收标准

### 8.1 插件自动发现

- [ ] 启动时扫描 `$EXECUTABLE_DIR/plugins/` 目录
- [ ] 启动时扫描 `$PAJO_DATA_DIR/plugins/` 目录
- [ ] 解析每个目录下的 `pajo.toml` 清单
- [ ] 按清单中声明的文件格式注册到 `FileFormatRegistry`

### 8.2 Markdown 文件打开

- [ ] 文件对话框显示动态获取的文件过滤器
- [ ] 选择 `.md` 或 `.markdown` 文件可以正常打开
- [ ] 打开文件时调用对应 Parser 的 `parse()` 方法
- [ ] 无可用解析器时显示友好错误提示

### 8.3 配置面板

- [ ] 在设置菜单中显示"插件"选项
- [ ] 面板列出所有已加载插件
- [ ] 显示插件名称、版本、状态
- [ ] 启用/禁用开关正常工作
- [ ] 配置变更保存到 `$PAJO_DATA_DIR/config.toml`
- [ ] 重启后配置生效

## 9. 未来扩展

- 插件依赖管理和拓扑排序
- 插件市场集成
- 插件配置界面（各插件自定义设置）
