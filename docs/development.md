# Pajo 开发指南

## 1. 开发环境

### 1.1 前置要求

- **Rust**: 1.75+ (推荐最新稳定版)
- **操作系统**: Windows 10/11, macOS 10.15+, Linux
- **Git**: 用于版本控制

### 1.2 安装 Rust

```bash
# 使用 rustup 安装
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 更新到最新稳定版
rustup update stable

# 验证安装
rustc --version  # 应显示 1.75.0 或更高
cargo --version
```

### 1.3 克隆项目

```bash
git clone https://github.com/yourusername/pajo.git
cd pajo
```

### 1.4 构建项目

```bash
# 开发构建
cargo build

# 发布构建（优化）
cargo build --release

# 运行测试
cargo test

# 运行应用
cargo run
```

---

## 2. 项目结构

```
pajo/
├── Cargo.toml          # 项目配置
├── src/
│   ├── main.rs         # 入口点
│   ├── lib.rs          # 库入口
│   ├── core/           # 核心层
│   │   ├── mod.rs
│   │   ├── window.rs   # 窗口管理
│   │   ├── input.rs    # 输入系统
│   │   ├── event.rs    # 事件分发
│   │   ├── layout/     # 布局管理
│   │   │   ├── mod.rs
│   │   │   ├── manager.rs
│   │   │   └── scroll.rs
│   │   └── plugin.rs   # 插件系统
│   ├── theme/          # 主题系统
│   │   ├── mod.rs
│   │   ├── manager.rs
│   │   └── theme.rs
│   ├── shared/         # 共享能力引擎
│   │   ├── mod.rs
│   │   ├── discovery.rs
│   │   ├── search.rs
│   │   └── settings.rs
│   ├── render/         # 渲染基础设施
│   │   ├── mod.rs
│   │   ├── canvas.rs
│   │   └── decoration.rs
│   ├── model/          # 数据模型
│   │   ├── mod.rs
│   │   ├── document.rs
│   │   ├── block.rs
│   │   └── position.rs
│   └── plugins/        # 内置插件
│       ├── mod.rs
│       ├── markdown/
│       ├── image/
│       ├── outline/
│       ├── search/
│       ├── folder/
│       ├── annotation/
│       └── pagination/
├── plugins/            # 第三方插件目录
├── themes/             # 主题目录
├── docs/               # 文档
└── tests/              # 集成测试
```

---

## 3. 核心开发

### 3.1 添加新插件接口

1. 在 `src/core/plugin.rs` 中定义接口：

```rust
/// 新接口定义
pub trait NewInterface: Send + Sync {
    fn do_something(&self) -> Result<(), Error>;
}

/// 在 PluginApi 中注册
pub struct PluginApi {
    // ... 其他字段
    new_interfaces: Vec<Box<dyn NewInterface>>,
}

impl PluginApi {
    pub fn register_new_interface(&mut self, interface: Box<dyn NewInterface>) {
        self.new_interfaces.push(interface);
    }
}
```

2. 在插件中使用：

```rust
impl Plugin for MyPlugin {
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        api.register_new_interface(Box::new(MyInterfaceImpl));
        Ok(())
    }
}
```

### 3.2 添加新布局策略

1. 实现 `LayoutStrategy` trait：

```rust
use pajo::core::layout::{LayoutStrategy, LayoutContext, NavigationAction, ViewportChange};
use pajo::model::Document;
use pajo::render::Canvas;
use pajo::theme::Theme;

pub struct MyLayout {
    // 布局状态
}

impl LayoutStrategy for MyLayout {
    fn id(&self) -> &str { "my_layout" }
    fn name(&self) -> &str { "我的布局" }
    
    fn calculate_visible_range(&self, doc: &Document, viewport: &Viewport) -> Range<usize> {
        // 实现可见范围计算
        0..doc.content.len()
    }
    
    fn render(&self, doc: &Document, viewport: &Viewport, canvas: &mut Canvas, theme: &Theme) {
        // 实现渲染逻辑
    }
    
    fn navigate(&self, action: NavigationAction, ctx: &LayoutContext) -> ViewportChange {
        // 实现导航逻辑
        ViewportChange::default()
    }
    
    fn on_viewport_change(&mut self, viewport: &Viewport) {
        // 处理视口变化
    }
}
```

2. 在插件中注册：

```rust
impl Plugin for MyLayoutPlugin {
    fn activate(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        api.register_layout_strategy(
            "my_layout".into(),
            Box::new(MyLayout::new())
        );
        Ok(())
    }
}
```

### 3.3 添加新主题

1. 创建主题文件 `themes/my_theme.json`：

```json
{
    "id": "my_theme",
    "name": "我的主题",
    "colors": {
        "background": "#1a1a2e",
        "surface": "#16213e",
        "primary": "#e94560",
        "text": {
            "primary": "#eaeaea",
            "secondary": "#a0a0a0"
        }
    },
    "typography": {
        "font_family": "Source Han Sans",
        "font_size": {
            "small": 14,
            "medium": 16,
            "large": 18
        },
        "line_height": 1.8,
        "chinese_optimization": true
    },
    "spacing": {
        "paragraph_gap": 16.0,
        "heading_gap": 24.0,
        "list_indent": 24.0
    }
}
```

2. 主题自动加载，无需代码修改。

---

## 4. 插件开发

### 4.1 创建新插件

1. 创建插件目录 `plugins/my_plugin/`：

```
plugins/my_plugin/
├── Cargo.toml
├── src/
│   └── lib.rs
└── plugin.toml    # 插件元数据
```

2. `Cargo.toml`：

```toml
[package]
name = "my_plugin"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
pajo-plugin-api = "0.1.0"
```

3. `plugin.toml`：

```toml
[plugin]
id = "my_plugin"
name = "我的插件"
version = "0.1.0"
api_version = "1.0"
description = "插件描述"
author = "你的名字"
```

4. `src/lib.rs`：

```rust
use pajo_plugin_api::*;

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            id: "my_plugin".into(),
            name: "我的插件".into(),
            version: Version::new(0, 1, 0),
            api_version: ApiVersion::new(1, 0),
            description: "插件描述".into(),
            author: "你的名字".into(),
        }
    }
    
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        // 注册能力
        api.register_file_handler(Box::new(MyFileHandler));
        Ok(())
    }
    
    fn activate(&mut self) -> Result<(), PluginError> {
        Ok(())
    }
    
    fn deactivate(&mut self) {}
    fn shutdown(&mut self) {}
}

// 导出插件
#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin> {
    Box::new(MyPlugin)
}
```

### 4.2 实现文件处理器

```rust
use pajo_plugin_api::FileHandler;
use std::path::Path;

pub struct MyFileHandler;

impl FileHandler for MyFileHandler {
    fn extensions(&self) -> &[&str] {
        &["myext", "my"]
    }
    
    fn mime_types(&self) -> &[&str] {
        &["application/x-myformat"]
    }
    
    fn can_open(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e == "myext" || e == "my")
            .unwrap_or(false)
    }
    
    fn priority(&self) -> i32 {
        100  // 高优先级
    }
}
```

### 4.3 实现文档解析器

```rust
use pajo_plugin_api::{DocumentParser, Document, ParseContext, ParseError};

pub struct MyParser;

impl DocumentParser for MyParser {
    fn parse(&self, source: &Source, ctx: &ParseContext) -> Result<Document, ParseError> {
        // 读取文件内容
        let content = std::fs::read_to_string(source.path()?)?;
        
        // 解析为文档模型
        let mut blocks = Vec::new();
        
        // 解析逻辑...
        for line in content.lines() {
            blocks.push(Block::Paragraph(InlineContent::from(line)));
        }
        
        Ok(Document {
            id: DocumentId::new(),
            version: DocumentVersion::new(),
            source: source.clone(),
            metadata: Metadata::default(),
            content: Arc::new(blocks),
            navigation: Navigation::default(),
            render_cache: RenderCache::new(),
        })
    }
    
    fn supported_sources(&self) -> &[SourceType] {
        &[SourceType::File]
    }
}
```

### 4.4 实现面板提供者

```rust
use pajo_plugin_api::{PanelProvider, PanelContext, PanelPosition};
use egui::{Ui, Vec2};

pub struct MyPanel {
    state: PanelState,
}

impl PanelProvider for MyPanel {
    fn panel_id(&self) -> &str {
        "my_panel"
    }
    
    fn title(&self) -> &str {
        "我的面板"
    }
    
    fn default_position(&self) -> PanelPosition {
        PanelPosition::Right
    }
    
    fn render(&mut self, ui: &mut Ui, ctx: &PanelContext) {
        ui.heading("我的面板");
        
        if let Some(doc) = ctx.document {
            ui.label(format!("当前文档: {:?}", doc.metadata.title));
        }
        
        // 更多 UI...
    }
    
    fn on_resize(&mut self, size: Vec2) {
        // 处理尺寸变化
    }
}
```

### 4.5 实现 CLI 扩展

```rust
use pajo_plugin_api::{CliExtension, CliContext, CliResult};
use clap::{Command, Arg, ArgMatches};

pub struct MyCliExtension;

impl CliExtension for MyCliExtension {
    fn register_args(&self, app: &mut Command) -> &mut Command {
        app.arg(
            Arg::new("my-option")
                .long("my-option")
                .help("我的选项")
        )
    }
    
    fn handle_args(&self, matches: &ArgMatches, ctx: &mut CliContext) -> CliResult {
        if matches.get_flag("my-option") {
            // 处理选项
            println!("我的选项被激活!");
            
            // 可以控制应用退出
            // ctx.app_control.exit_with_output("输出内容");
        }
        
        CliResult::Continue
    }
}
```

---

## 5. 调试与测试

### 5.1 日志记录

```rust
use tracing::{info, debug, error, warn};

fn my_function() {
    info!("执行 my_function");
    
    debug!("调试信息: {:?}", some_data);
    
    if let Err(e) = some_operation() {
        error!("操作失败: {}", e);
    }
}
```

运行时使用日志级别：

```bash
# 显示所有日志
RUST_LOG=debug cargo run

# 只显示 info 及以上
RUST_LOG=info cargo run

# 只显示特定模块
RUST_LOG=pajo::core=debug cargo run
```

### 5.2 单元测试

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_my_function() {
        let result = my_function();
        assert_eq!(result, expected);
    }
    
    #[test]
    fn test_with_fixture() {
        let doc = create_test_document();
        assert!(doc.content.len() > 0);
    }
}
```

### 5.3 集成测试

```rust
// tests/integration_test.rs
use pajo::*;

#[test]
fn test_open_document() {
    let app = TestApp::new();
    let doc = app.open_document("test.md").unwrap();
    
    assert_eq!(doc.metadata.title, Some("Test".into()));
}
```

### 5.4 插件测试

```rust
#[cfg(test)]
mod tests {
    use pajo_plugin_api::testing::*;
    
    #[test]
    fn test_my_plugin() {
        let mut plugin = MyPlugin::new();
        let mut api = MockPluginApi::new();
        
        plugin.initialize(&mut api).unwrap();
        
        assert!(api.has_file_handler(".myext"));
    }
}
```

---

## 6. 发布

### 6.1 构建发布版本

```bash
# 优化构建
cargo build --release

# 二进制位置
target/release/pajo
```

### 6.2 打包插件

```bash
cd plugins/my_plugin

# 构建 WASM 版本
cargo build --target wasm32-unknown-unknown --release

# 打包
zip my_plugin-0.1.0.pajoplugin \
    target/wasm32-unknown-unknown/release/my_plugin.wasm \
    plugin.toml
```

### 6.3 发布主题

```bash
# 主题目录打包
cd themes/my_theme
zip my_theme-1.0.0.pajotheme \
    theme.json \
    fonts/ \
    assets/
```

---

## 7. 最佳实践

### 7.1 错误处理

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MyError {
    #[error("IO错误: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("解析错误: {message}")]
    Parse { message: String },
    
    #[error("无效配置")]
    InvalidConfig,
}

pub type Result<T> = std::result::Result<T, MyError>;

// 使用
fn do_something() -> Result<()> {
    let content = std::fs::read_to_string(path)?;  // 自动转换 IO 错误
    
    if content.is_empty() {
        return Err(MyError::InvalidConfig);
    }
    
    Ok(())
}
```

### 7.2 性能优化

```rust
// 使用 Arc 共享只读数据
use std::sync::Arc;

pub struct Document {
    pub content: Arc<Vec<Block>>,  // 共享，避免克隆
}

// 缓存计算结果
use std::cell::RefCell;

pub struct MyRenderer {
    cache: RefCell<HashMap<CacheKey, RenderResult>>,
}

// 延迟加载
pub struct LazyLoader<T> {
    loader: Box<dyn Fn() -> T>,
    value: OnceCell<T>,
}
```

### 7.3 并发安全

```rust
use std::sync::{Arc, RwLock};

// 共享状态
pub struct SharedState {
    data: RwLock<HashMap<String, Value>>,
}

impl SharedState {
    pub fn get(&self, key: &str) -> Option<Value> {
        self.data.read().unwrap().get(key).cloned()
    }
    
    pub fn set(&self, key: String, value: Value) {
        self.data.write().unwrap().insert(key, value);
    }
}

// 线程安全的发送
pub fn process_parallel(items: Vec<Item>) -> Vec<Result> {
    items.into_par_iter()
        .map(|item| process(item))
        .collect()
}
```

---

## 8. 常见问题

### Q: 插件如何访问主应用数据？

A: 通过 `PluginApi` 提供的接口，不要直接访问核心内部状态。

### Q: 如何处理插件间的依赖？

A: 使用事件系统进行松耦合通信，或通过能力查询发现其他插件。

### Q: 布局策略如何响应窗口大小变化？

A: 实现 `on_viewport_change` 方法，核心会在视口变化时调用。

### Q: 如何调试插件崩溃？

A: 核心会自动捕获 panic 并禁用插件，查看日志了解详情。

### Q: 插件可以使用异步代码吗？

A: 可以，但需要在插件内部管理运行时。推荐使用 `tokio` 的 `LocalSet`。

---

## 9. 贡献指南

1. Fork 项目
2. 创建特性分支 (`git checkout -b feature/amazing-feature`)
3. 提交更改 (`git commit -m 'Add amazing feature'`)
4. 推送到分支 (`git push origin feature/amazing-feature`)
5. 创建 Pull Request

### 代码规范

- 遵循 `rustfmt` 格式
- 通过 `clippy` 检查
- 添加单元测试
- 更新文档

```bash
# 格式化代码
cargo fmt

# 运行检查
cargo clippy -- -D warnings

# 运行测试
cargo test
```

---

*文档版本：1.0*  
*更新日期：2026-04-17*
