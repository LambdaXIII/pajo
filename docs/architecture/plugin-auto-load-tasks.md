# 插件自动发现与配置面板 - 实现任务清单

本文档基于 [plugin-auto-load-spec.md](./plugin-auto-load-spec.md) 规格文档，列出具体实现任务。

---

## 任务总览

| 优先级 | 任务 | 状态 |
|--------|------|------|
| P0 | 创建 pajo-markdown 插件清单 | 待完成 |
| P0 | 实现 PluginScanner 插件扫描器 | 待完成 |
| P0 | 实现 PluginLoader 插件加载器 | 待完成 |
| P0 | 扩展 PluginSystem 增加发现方法 | 待完成 |
| P0 | 修改文件对话框使用动态过滤器 | 待完成 |
| P0 | 创建 Config 配置管理 | 待完成 |
| P1 | 创建 ConfigPanel UI 组件 | 待完成 |
| P1 | 集成配置面板到主应用 | 待完成 |
| P2 | 添加 pajo-markdown 编译后复制到 plugins 目录 | 待完成 |

---

## 任务详情

### P0 - 核心功能

#### 任务 1：创建 pajo-markdown 插件清单

**文件**：`plugins/pajo-markdown/pajo.toml`

**内容**：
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

**验收标准**：
- [ ] 文件存在于 `plugins/pajo-markdown/pajo.toml`
- [ ] TOML 格式正确，可被解析
- [ ] 包含 plugin 元信息和 file_formats 声明

---

#### 任务 2：实现 PluginScanner 插件扫描器

**文件**：`crates/pajo-core/src/plugin/scanner.rs`（新建）

**实现要点**：

1. **结构定义**：
```rust
pub struct PluginScanner {
    executable_dir: PathBuf,
    data_dir: PathBuf,
}

impl PluginScanner {
    pub fn new() -> Self;
    pub fn scan(&self) -> Result<Vec<PluginManifest>, ScanError>;
    fn scan_dir(&self, path: &Path) -> Result<Vec<PluginManifest>, ScanError>;
    fn parse_manifest(&self, path: &Path) -> Result<PluginManifest, ScanError>;
}
```

2. **扫描逻辑**：
   - 获取可执行文件目录：`std::env::current_exe()` 的父目录
   - 获取数据目录：从环境变量 `PAJO_DATA_DIR` 或 XDG 规范
   - 扫描 `$EXECUTABLE_DIR/plugins/` 和 `$PAJO_DATA_DIR/plugins/`
   - 对每个子目录，查找并解析 `pajo.toml`

3. **错误处理**：
   - 目录不存在：记录警告，返回空列表
   - 清单解析失败：记录错误，跳过该插件

**模块导出**：`crates/pajo-core/src/plugin/mod.rs` 添加 `pub mod scanner;`

**验收标准**：
- [ ] `PluginScanner::new()` 正确初始化路径
- [ ] `scan()` 返回所有发现的插件清单
- [ ] 无效清单不会导致整个扫描失败

---

#### 任务 3：实现 PluginLoader 插件加载器

**文件**：`crates/pajo-core/src/plugin/loader.rs`（新建）

**实现要点**：

1. **结构定义**：
```rust
pub struct PluginLoader {
    plugin_system: Arc<Mutex<PluginSystem>>,
}

impl PluginLoader {
    pub fn new(plugin_system: Arc<Mutex<PluginSystem>>) -> Self;

    pub fn load_from_manifest(&self, manifest: PluginManifest) -> Result<(), LoadError>;
    pub fn create_plugin_instance(&self, manifest: &PluginManifest) -> Result<Box<dyn Plugin>, LoadError>;
}
```

2. **加载逻辑**：
   - 根据插件 ID 创建实例：`create_pajo_markdown_plugin()` 或通用的工厂模式
   - 预注册文件格式（从清单）
   - 调用 `plugin.initialize(api)`

3. **与现有代码的桥接**：
   - `load_from_manifest` 最终调用 `plugin_system.load()`

**验收标准**：
- [ ] `load_from_manifest()` 成功加载插件
- [ ] 文件格式在 `initialize()` 前被注册
- [ ] 加载失败时返回错误信息

---

#### 任务 4：扩展 PluginSystem 增加发现方法

**文件**：`crates/pajo-core/src/plugin/system.rs`

**扩展内容**：

```rust
impl PluginSystem {
    /// 发现并加载所有插件
    pub fn discover_and_load(&mut self) -> Result<Vec<PluginId>, DiscoverError> {
        let scanner = PluginScanner::new();
        let manifests = scanner.scan()?;

        let loader = PluginLoader::new(Arc::new(Mutex::new(self)));
        let mut loaded_ids = Vec::new();

        for manifest in manifests {
            if let Err(e) = loader.load_from_manifest(manifest) {
                eprintln!("插件加载失败: {:?}", e);
                continue;
            }
            // 获取刚加载的插件 ID（需要从 manifest 获取）
        }

        Ok(loaded_ids)
    }

    /// 获取插件元数据列表（新增字段存储）
    pub fn plugins_metadata(&self) -> Vec<&PluginMetadata> {
        self.metadata.values().collect()
    }
}
```

**注意**：需要新增 `metadata: HashMap<PluginId, PluginMetadata>` 字段存储已加载插件的清单信息。

**验收标准**：
- [ ] `discover_and_load()` 扫描并加载所有插件
- [ ] `plugins_metadata()` 返回已加载插件的元数据
- [ ] 加载失败不影响其他插件

---

#### 任务 5：修改文件对话框使用动态过滤器

**文件**：`pajo/src/app.rs`

**修改内容**：

```rust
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
```

**调用处**：
```rust
if let Ok(Some(path)) = FileDialog::new()
    .set_title("打开文件")
    .add_filter("Markdown Files", &["md", "markdown"])  // 删除此行
    .add_filter("All Files", &["*"])                     // 删除此行
    // 改为动态构建过滤器
    .show_open_single_file()
```

**native-dialog 限制**：当前 `native-dialog` crate 的 `add_filter` 不支持动态传递多个过滤器。需要：
1. 检查 `native-dialog` 是否支持
2. 如不支持，考虑使用 `rfd` crate 或其他方案
3. 或暂时保持硬编码，作为短期方案

**验收标准**：
- [ ] 文件过滤器显示所有已注册格式
- [ ] Markdown 文件 (.md, .markdown) 可被正确过滤并打开

---

#### 任务 6：创建 Config 配置管理

**文件**：`crates/pajo-core/src/config/mod.rs`（新建）

**实现要点**：

1. **配置结构**：
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub app: AppConfig,
    pub plugins: PluginsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub window_width: u32,
    pub window_height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginsConfig {
    pub enabled: Vec<String>,
    pub disabled: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            app: AppConfig {
                window_width: 1200,
                window_height: 800,
            },
            plugins: PluginsConfig {
                enabled: vec!["pajo.markdown".to_string()],
                disabled: vec![],
            },
        }
    }
}
```

2. **配置加载**：
```rust
impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        let config_path = Self::config_path()?;

        if !config_path.exists() {
            return Ok(Config::default());
        }

        let content = std::fs::read_to_string(&config_path)?;
        toml::from_str(&content).map_err(|e| ConfigError::Parse(e.to_string()))
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        let config_path = Self::config_path()?;
        let content = toml::to_string_pretty(self).map_err(|e| ConfigError::Serialize(e.to_string()))?;
        std::fs::write(&config_path, content)?;
        Ok(())
    }

    fn config_path() -> Result<PathBuf, ConfigError> {
        let data_dir = get_data_dir()?;
        Ok(data_dir.join("config.toml"))
    }
}
```

**验收标准**：
- [ ] `Config::load()` 正确读取配置文件
- [ ] 配置文件不存在时返回默认配置
- [ ] `Config::save()` 正确保存配置到文件

---

### P1 - UI 功能

#### 任务 7：创建 ConfigPanel UI 组件

**文件**：`pajo/src/ui/config_panel.rs`（新建）

**实现要点**：

1. **结构定义**：
```rust
pub struct ConfigPanel {
    is_open: bool,
}

impl ConfigPanel {
    pub fn new() -> Self;
    pub fn show(&mut self, ui: &mut Ui, plugin_system: &PluginSystem, config: &Config);
    pub fn is_open(&self) -> bool;
    pub fn toggle(&mut self);
}
```

2. **UI 布局**：
```
+--------------------------------------------------+
|  设置                                             |
+--------------------------------------------------+
|  [启用]                                           |
|  +----------------------------------------------+|
|  | [图标] Markdown Parser     v0.1.0      [x]  ||
|  +----------------------------------------------+|
|                                                   |
|  [禁用]                                           |
|  +----------------------------------------------+|
|  | [图标] EPUB Parser           v0.1.0      [ ] ||
|  +----------------------------------------------+|
+--------------------------------------------------+
```

3. **交互逻辑**：
   - 点击开关：更新内存中的 enabled/disabled 状态
   - 点击保存：调用 `config.save()`

**验收标准**：
- [ ] 面板正确显示插件列表
- [ ] 启用/禁用状态与 config 同步
- [ ] 保存后配置持久化

---

#### 任务 8：集成配置面板到主应用

**文件**：`pajo/src/app.rs`

**修改内容**：

1. **添加字段**：
```rust
struct PajoApp {
    // ... existing fields
    config_panel: ConfigPanel,
    config: Config,
}
```

2. **初始化**：
```rust
impl PajoApp {
    fn new() -> Self {
        // 加载配置
        let config = Config::load().unwrap_or_default();

        // 发现并加载插件（根据配置过滤）
        let mut plugin_system = PluginSystem::new();
        plugin_system.discover_and_load().unwrap_or_default();

        Self {
            // ...
            config_panel: ConfigPanel::new(),
            config,
        }
    }
}
```

3. **UI 集成**：
```rust
fn update(&mut self, ctx: &egui::Context) {
    // ... existing code

    // 显示设置菜单
    self.show_settings_menu(ctx);

    // 显示配置面板
    if self.config_panel.is_open() {
        self.config_panel.show(ctx, &mut self.plugin_system, &self.config);
    }
}

fn show_settings_menu(&mut self, ctx: &egui::Context) {
    egui::TopBottomPanel::top("menu_bar").show(ctx, |ui| {
        ui.menu_button("设置", |ui| {
            if ui.button("插件配置").clicked() {
                self.config_panel.toggle();
            }
        });
    });
}
```

**验收标准**：
- [ ] 主应用启动时加载配置
- [ ] 菜单中有"设置 > 插件配置"入口
- [ ] 点击后显示配置面板

---

### P2 - 构建配置

#### 任务 9：配置插件编译后复制到 plugins 目录

**文件**：`plugins/pajo-markdown/Cargo.toml`

**修改内容**：

```toml
[package]
# ... existing fields

# 插件构建后复制到的目录（相对于可执行文件）
# Windows: ../target/debug/pajo.exe → ../pajo/plugins/
# 或在 build.rs 中处理
```

**或者在主项目 `pajo/Cargo.toml` 中添加 post-build 脚本**：

```toml
[profile.dev]
rust-version = "1.75"
incremental = true

[profile.release]
rust-version = "1.75"
lto = true
codegen-units = 1

# 构建后脚本（需要额外的 build 工具）
```

**替代方案**：在 CI/CD 或发布脚本中处理插件打包。

**验收标准**：
- [ ] 开发时插件 .dll/.so 位于可执行文件同目录的 `plugins/` 下
- [ ] 发布时所有插件打包在一起

---

## 依赖关系

```
任务 1 (pajo.toml)
    ↓
任务 2 (PluginScanner) ─→ 任务 3 (PluginLoader)
    ↓                           ↓
任务 4 (PluginSystem 扩展) ←────┘
    ↓
任务 6 (Config) ─→ 任务 7 (ConfigPanel)
    ↓                    ↓
    └──── 任务 8 (集成) ←┘
              ↓
         任务 5 (文件对话框)
              ↓
         任务 9 (构建配置)
```

---

## 预估工作量

| 任务 | 预估 | 说明 |
|------|------|------|
| 任务 1 | 0.5h | 创建清单文件 |
| 任务 2 | 2h | 扫描器实现 |
| 任务 3 | 2h | 加载器实现 |
| 任务 4 | 1h | System 扩展 |
| 任务 5 | 1h | 对话框修改 |
| 任务 6 | 2h | Config 管理 |
| 任务 7 | 3h | UI 组件 |
| 任务 8 | 1h | 集成到主应用 |
| 任务 9 | 1h | 构建配置 |
| **总计** | **~14h** | |
