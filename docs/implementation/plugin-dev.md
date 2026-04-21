# 插件开发指南

本文档指导开发者如何为 Pajo 开发插件。

---

## 快速开始

### 开发流程

```mermaid
flowchart LR
    A[创建项目] --> B[实现 Plugin trait]
    B --> C[实现功能接口]
    C --> D[编写清单文件]
    D --> E[编译测试]
    E --> F[打包发布]
```

### 最小插件示例

**步骤 1：创建项目**

```bash
cargo new --lib my-plugin
cd my-plugin
```

**步骤 2：配置 Cargo.toml**

```toml
[package]
name = "my-plugin"
version = "0.1.0"
edition = "2021"

[lib]
name = "my_plugin"
crate-type = ["cdylib"]

[dependencies]
pajo-core = "0.1"
```

**步骤 3：实现 Plugin trait**

```rust
use pajo_core::plugin::{Plugin, PluginApi};
use pajo_core::core::{PluginId, PluginError};

pub struct MyPlugin {
    id: PluginId,
}

impl MyPlugin {
    pub fn new() -> Self {
        Self { id: PluginId::new("com.example.my-plugin") }
    }
}

impl Plugin for MyPlugin {
    fn id(&self) -> &PluginId { &self.id }
    fn name(&self) -> &str { "My Plugin" }
    fn version(&self) -> &str { "0.1.0" }
    
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        Ok(())
    }
    
    fn shutdown(&mut self) -> Result<(), PluginError> {
        Ok(())
    }
}
```

**步骤 4：导出入口函数**

```rust
#[no_mangle]
pub extern "C" fn create_plugin() -> *mut dyn Plugin {
    Box::into_raw(Box::new(MyPlugin::new()))
}
```

**步骤 5：创建清单文件**

```toml
[plugin]
id = "com.example.my-plugin"
name = "My Plugin"
version = "0.1.0"
entry = "my_plugin"
```

---

## 插件接口实现

### 实现解析器

**何时实现**：需要支持新的文件格式。

```rust
use pajo_core::plugin::Parser;
use pajo_core::block::Block;
use std::path::Path;

pub struct MyParser;

impl Parser for MyParser {
    fn name(&self) -> &str { "My Parser" }
    
    fn supported_extensions(&self) -> &[&str] {
        &["myext", "mx"]
    }
    
    fn parse(&self, source: &str, path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError> {
        Ok(vec![])
    }
}

// 注册
fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    api.register_parser(Box::new(MyParser));
    Ok(())
}
```

### 实现渲染器

**何时实现**：需要自定义块的渲染方式。

```rust
use pajo_core::plugin::{BlockRendererFactory, BlockRenderer};

pub struct MyRendererFactory;

impl BlockRendererFactory for MyRendererFactory {
    fn block_type_id(&self) -> &'static str { "my_custom_block" }
    fn priority(&self) -> i32 { 10 }
    fn create(&self, block: &dyn Block) -> Box<dyn BlockRenderer> {
        Box::new(MyRenderer)
    }
}

pub struct MyRenderer;

impl BlockRenderer for MyRenderer {
    fn render(&self, block: &dyn Block, ctx: &mut RenderContext) {}
}

// 注册
fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    api.register_renderer(Box::new(MyRendererFactory));
    Ok(())
}
```

### 实现资源处理器

**何时实现**：需要加载特定类型的资源。

```rust
use pajo_core::plugin::ResourceHandler;

pub struct ImageHandler;

impl ResourceHandler for ImageHandler {
    fn mime_types(&self) -> &[&str] {
        &["image/png", "image/jpeg"]
    }
    
    fn extensions(&self) -> &[&str] {
        &["png", "jpg", "jpeg"]
    }
    
    fn load(&self, source: &ImageSource) -> Result<Vec<u8>, ResourceError> {
        Ok(std::fs::read(source.path())?)
    }
}

// 注册
fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    api.register_handler(Box::new(ImageHandler));
    Ok(())
}
```

### 实现事件处理器

**何时实现**：需要响应用户交互。

```rust
use pajo_core::plugin::EventHandler;
use pajo_core::event::{UserEvent, EventType, EventContext};

pub struct ClickHandler;

impl EventHandler for ClickHandler {
    fn handle(&mut self, event: &UserEvent, ctx: &EventContext) {
        // 处理事件
    }
    
    fn interested_events(&self) -> Vec<EventType> {
        vec![EventType::BlockClick]
    }
}

// 注册
fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    api.subscribe(EventType::BlockClick, Box::new(ClickHandler));
    Ok(())
}
```

### 实现面板提供者

**何时实现**：需要提供侧边栏或底部栏面板。

```rust
use pajo_core::plugin::PanelProvider;

pub struct OutlinePanel;

impl PanelProvider for OutlinePanel {
    fn id(&self) -> &str { "outline-panel" }
    fn title(&self) -> &str { "大纲" }
    fn render(&mut self, ctx: &mut dyn RenderContext) {}
}

// 注册
fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    api.register_panel(Box::new(OutlinePanel));
    Ok(())
}
```

---

## 插件配置文件

### 清单文件格式

`pajo.toml` 是插件的元数据声明文件。

```toml
[plugin]
id = "com.example.my-plugin"
name = "My Plugin"
version = "0.1.0"
description = "插件描述"
entry = "my_plugin"

[plugin.dependencies]
pajo-core = "0.1.0"

[[file_formats]]
name = "My Format"
extensions = ["myext", "mx"]
mime_type = "application/x-my-format"
```

### 字段说明

#### [plugin] 必需字段

| 字段 | 类型 | 说明 |
|------|------|------|
| id | string | 插件唯一标识，建议使用反向域名格式 |
| name | string | 插件显示名称 |
| version | string | 插件版本号，建议使用语义化版本 |
| entry | string | 动态库文件名（不含扩展名） |

#### [plugin] 可选字段

| 字段 | 类型 | 说明 |
|------|------|------|
| description | string | 插件描述 |
| author | string | 作者信息 |
| homepage | string | 项目主页 |

#### [plugin.dependencies]

声明插件依赖：

```toml
[plugin.dependencies]
pajo-core = "0.1.0"        # 精确版本
other-plugin = ">=0.2.0"   # 版本范围
```

#### [[file_formats]]

声明支持的文件格式：

```toml
[[file_formats]]
name = "Markdown Document"
extensions = ["md", "markdown"]
mime_type = "text/markdown"
```

---

## 开发最佳实践

### 线程安全

所有插件接口必须实现 `Send + Sync`：

```rust
pub struct MyPlugin {
    data: Arc<Mutex<MyData>>,
}
```

### 错误处理

使用 `Result` 类型返回错误：

```rust
fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    let config = load_config().map_err(|e| {
        PluginError::InitFailed(format!("Failed to load config: {}", e))
    })?;
    Ok(())
}
```

### 资源清理

在 `shutdown()` 中清理所有资源：

```rust
fn shutdown(&mut self) -> Result<(), PluginError> {
    self.cache.clear();
    Ok(())
}
```

### 日志记录

使用 `tracing` 记录日志：

```rust
use tracing::info;

fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    info!("Initializing plugin: {}", self.name());
    Ok(())
}
```

---

## 测试与发布

### 单元测试

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plugin_id() {
        let plugin = MyPlugin::new();
        assert_eq!(plugin.id().as_str(), "com.example.my-plugin");
    }
}
```

### 编译

```bash
cargo build --release
```

### 文件结构

```
my-plugin/
├── pajo.toml           # 清单文件
├── my_plugin.dll       # Windows
├── libmy_plugin.so     # Linux
└── libmy_plugin.dylib  # macOS
```

### 安装位置

- **用户级**：`$PAJO_DATA_DIR/plugins/my-plugin/`
- **系统级**：`$EXECUTABLE_DIR/plugins/my-plugin/`

---

**父文档**: [文档索引](../INDEX.md) > [实现指南](../INDEX.md#实现指南)

**相关文档**:
- [插件系统架构](../architecture/plugin-system.md) - 插件接口和生命周期详解
- [动态加载实现](dynamic-loading.md) - 动态加载机制详解
- [内置数据结构](../architecture/built-in-types.md) - 可用的 Block 类型
- [数据模型](../architecture/data-model.md) - 核心数据结构
- [术语表](../glossary.md) - 标准术语定义
