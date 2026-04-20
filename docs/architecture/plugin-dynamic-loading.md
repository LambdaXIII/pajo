# 插件动态加载技术文档

**日期**: 2026-04-20
**状态**: 已确认

---

## 概述

本文档描述 Pajo 基于 `libloading` 库的插件动态加载机制。

### 核心库选择

| 方案 | 成熟度 | 跨平台 | 依赖 | 类型安全 |
|------|--------|--------|------|----------|
| **libloading** | ⭐⭐⭐⭐⭐ | Windows/Linux/macOS | 零额外依赖 | ❌ 无编译时检查 |
| dynamic-plugin | ⭐⭐⭐ | 同上 | 较多 | ✅ 有 |
| 直接用 libc | ⭐⭐⭐ | 同上 | 无 | ❌ 无 |

**推荐方案**：`libloading` - 最成熟稳定，零额外依赖。

---

## 动态加载原理

### libloading 简介

`libloading` 是 Rust 生态中用于封装 `dlopen`（Linux/macOS）和 `LoadLibrary`（Windows）的标准库。

### 类比：餐厅和菜单

```
动态库 = 一家餐厅
入口函数 = 餐厅的招牌菜

1. 找到餐厅（dlopen/LoadLibrary）
2. 翻开菜单找招牌菜（dlsym/GetProcAddress）
3. 点菜（调用函数）
```

### 加载步骤

#### 步骤 1：加载动态库

```rust
use libloading::Library;

let lib = Library::new("pajo-markdown.dll")?;
// 此时 dll 被加载到内存，但还没有执行任何代码
```

#### 步骤 2：找到函数指针

```rust
// 定义函数签名（必须是 extern "C"）
type CreatePluginFn = unsafe extern "C" fn() -> *mut dyn Plugin;

// 从库中查找符号
let create_fn: Symbol<CreatePluginFn> = lib.get(b"create_plugin")?;
// b"create_plugin" 是 C 字符串，即函数名
```

#### 步骤 3：调用函数

```rust
let plugin_ptr = create_fn();  // 调用 create_plugin()
// 现在插件实例创建出来了
```

#### 步骤 4：转换为 Rust 所有权

```rust
let plugin = Box::from_raw(plugin_ptr);  // 转为 Box<dyn Plugin>
```

---

## 插件接口设计

### 核心概念

动态库加载后，如何调用里面的函数？

```mermaid
flowchart TB
    subgraph Host["主程序 (Host)"]
        Loader[PluginLoader<br/>libloading]
        System[PluginSystem]
        Loader --> System
    end
    
    subgraph Plugin["插件库 (Plugin)"]
        Entry[create_plugin<br/>#[no_mangle]]
        Impl[MarkdownPlugin]
        Entry --> Impl
    end
    
    System -->|"load_plugin()"| Loader
    Loader -->|"dlopen/LoadLibrary"| Plugin
    Plugin -->|"*mut dyn Plugin"| Loader
    Loader -->|"Box<dyn Plugin>"| System
```

### 插件入口函数（C ABI）

插件库必须导出这个函数：

```rust
// plugins/pajo-markdown/src/lib.rs

// 必须用 #[no_mangle] 确保函数名不被 Rust 改名
// 必须用 extern "C" 确保 ABI 兼容
#[no_mangle]
pub extern "C" fn create_plugin() -> *mut dyn Plugin {
    // 返回原始指针，所有权交给调用者
    Box::into_raw(Box::new(MarkdownPlugin::new()))
}
```

### 为什么必须是这些类型？

| 类型 | 原因 |
|------|------|
| `extern "C"` | C ABI 跨编译器兼容 |
| `*mut dyn Plugin` | 不能直接返回 `Box<dyn Plugin>`，需要传输原始指针 |
| `#[no_mangle]` | Rust 默认会 "mangle" 函数名，加此属性保持原名 |

---

## 插件加载器实现

### PluginLoader 结构

```rust
// crates/pajo-core/src/plugin/loader.rs

use libloading::{Library, Symbol};
use std::path::{Path, PathBuf};
use std::collections::HashMap;

pub struct PluginLoader {
    search_dirs: Vec<PathBuf>,
    loaded_libs: HashMap<PluginId, Library>,
}

impl PluginLoader {
    pub fn new() -> Self {
        Self {
            search_dirs: Self::default_search_dirs(),
            loaded_libs: Default::default(),
        }
    }

    fn default_search_dirs() -> Vec<PathBuf> {
        let exe_dir = std::env::current_exe()
            .map(|p| p.parent().map(|p| p.to_path_buf()))
            .ok()
            .flatten();
        
        let mut dirs = Vec::new();
        
        // 系统插件目录：可执行文件同目录
        if let Some(exe_dir) = exe_dir {
            dirs.push(exe_dir.join("plugins"));
        }
        
        // 用户插件目录
        if let Some(data_dir) = dirs::data_local_dir() {
            dirs.push(data_dir.join("Pajo").join("plugins"));
        }
        
        dirs
    }

    pub fn scan_plugins(&self) -> Vec<PathBuf> {
        let mut plugins = Vec::new();
        
        for dir in &self.search_dirs {
            if dir.is_dir() {
                for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                    let path = entry.path();
                    if Self::is_plugin_lib(&path) {
                        plugins.push(path);
                    }
                }
            }
        }
        
        plugins
    }

    fn is_plugin_lib(path: &Path) -> bool {
        match path.extension().and_then(|e| e.to_str()) {
            Some("dll") | Some("so") | Some("dylib") => true,
            _ => false,
        }
    }

    pub unsafe fn load_plugin(&mut self, path: &Path) -> Result<Box<dyn Plugin>, PluginError> {
        let lib = Library::new(path)
            .map_err(|e| PluginError::LoadFailed(e.to_string()))?;
        
        type CreatePluginFn = unsafe extern "C" fn() -> *mut dyn Plugin;
        let create_fn: Symbol<CreatePluginFn> = lib
            .get(b"create_plugin")
            .map_err(|e| PluginError::SymbolNotFound(e.to_string()))?;
        
        let plugin_ptr = create_fn();
        if plugin_ptr.is_null() {
            return Err(PluginError::CreateFailed("null pointer".into()));
        }
        
        let plugin = Box::from_raw(plugin_ptr);
        let plugin_id = plugin.id().clone();
        
        self.loaded_libs.insert(plugin_id, lib);
        
        Ok(plugin)
    }

    pub fn unload_plugin(&mut self, plugin_id: &PluginId) -> Result<(), PluginError> {
        self.loaded_libs
            .remove(plugin_id)
            .ok_or(PluginError::NotFound)?;
        Ok(())
    }
}
```

---

## 错误处理

### 错误类型

加载非插件文件（如 abc.dll）时可能发生的情况：

| 情况 | 原因 | 结果 |
|------|------|------|
| 1 | 文件不存在 | `Library::new()` 返回 `Err` |
| 2 | 没有 `create_plugin` 符号 | `lib.get()` 返回 `Err(SymbolNotFound)` |
| 3 | 有符号但签名不对 | 调用时未定义行为或 panic |
| 4 | 有正确的符号 | 返回 `*mut dyn Plugin` |

### 防御措施

```rust
pub fn load_plugin(&mut self, path: &Path) -> Result<Box<dyn Plugin>, PluginError> {
    unsafe {
        let lib = Library::new(path)
            .map_err(|e| PluginError::LoadFailed(format!(
                "failed to load {}: {}", path.display(), e
            )))?;
        
        type CreatePluginFn = unsafe extern "C" fn() -> *mut dyn Plugin;
        let create_fn = match lib.get(b"create_plugin") {
            Ok(f) => f,
            Err(e) => {
                return Err(PluginError::NotPlugin(format!(
                    "{} is not a Pajo plugin: create_plugin symbol not found",
                    path.display()
                )));
            }
        };
        
        let plugin_ptr = create_fn();
        
        if plugin_ptr.is_null() {
            return Err(PluginError::CreateFailed("create_plugin returned null".into()));
        }
        
        Ok(Box::from_raw(plugin_ptr))
    }
}
```

### 错误枚举

```rust
#[derive(Error, Debug)]
pub enum PluginError {
    #[error("不是 Pajo 插件: {0}")]
    NotPlugin(String),
    
    #[error("插件加载失败: {0}")]
    LoadFailed(String),
    
    #[error("符号未找到: {0}")]
    SymbolNotFound(String),
    
    #[error("插件创建失败: {0}")]
    CreateFailed(String),
    
    #[error("插件未找到: {0}")]
    NotFound(String),
    
    #[error("插件初始化失败: {0}")]
    InitFailed(String),
}
```

---

## 插件系统集成

### PluginSystem 结构

```rust
pub struct PluginSystem {
    plugins: Vec<LoadedPlugin>,
    loader: PluginLoader,
    parsers: ParserRegistry,
    renderers: RendererRegistry,
}

struct LoadedPlugin {
    id: PluginId,
    plugin: Box<dyn Plugin>,
}

impl PluginSystem {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
            loader: PluginLoader::new(),
            parsers: ParserRegistry::new(),
            renderers: RendererRegistry::new(),
        }
    }

    pub fn discover_and_load(&mut self) -> Result<(), PluginError> {
        let plugin_paths = self.loader.scan_plugins();
        
        for path in plugin_paths {
            unsafe {
                match self.loader.load_plugin(&path) {
                    Ok(plugin) => {
                        let id = plugin.id().clone();
                        self.plugins.push(LoadedPlugin {
                            id: id.clone(),
                            plugin,
                        });
                        tracing::info!("Loaded plugin: {}", id);
                    }
                    Err(e) => {
                        tracing::warn!("Failed to load plugin {:?}: {}", path, e);
                    }
                }
            }
        }
        
        Ok(())
    }

    pub fn initialize_all(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        for loaded in &mut self.plugins {
            loaded.plugin.initialize(api)?;
        }
        Ok(())
    }
}
```

---

## 插件注册流程

### 完整工作流程

```mermaid
sequenceDiagram
    participant App as 主程序
    participant Loader as PluginLoader
    participant System as PluginSystem
    participant Plugin as pajo-markdown.dll
    participant API as PluginApi
    
    App->>System: discover_and_load()
    System->>Loader: scan_plugins()
    Loader-->>System: ["/path/to/pajo-markdown.dll"]
    
    loop 每个插件
        System->>Loader: load_plugin(path)
        Loader->>Plugin: dlopen("pajo-markdown.dll")
        Plugin-->>Loader: library handle
        Loader->>Plugin: dlsym("create_plugin")
        Plugin-->>Loader: create_plugin fn
        Loader->>Plugin: create_plugin()
        Plugin-->>Loader: *mut dyn Plugin
        Loader-->>System: Box<dyn Plugin>
    end
    
    System->>System: initialize_all(api)
    
    loop 每个插件初始化
        System->>Plugin: initialize(api)
        
        Note over Plugin: api.register_parser(Box::new(MarkdownParser))<br/>api.register_file_format("Markdown", ["md"], ...)<br/>api.subscribe(EventType::FileOpen, ...)
        
        Plugin-->>System: Ok
    end
    
    System-->>App: 加载完成
```

### 插件如何注册功能

步骤 1：插件被加载

```rust
let plugin = Box::new(MarkdownPlugin::new());
```

步骤 2：主程序调用 initialize

```rust
for loaded in &mut self.plugins {
    loaded.plugin.initialize(api)?;
}
```

步骤 3：插件在 initialize 中注册功能

```rust
impl Plugin for MarkdownPlugin {
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        api.register_parser(Box::new(MarkdownParser::new()));
        api.register_file_format(
            "Markdown Document",
            &["md", "markdown"],
            Some("text/markdown"),
        );
        api.subscribe(EventType::FileOpened, Box::new(MyHandler));
        Ok(())
    }
}
```

步骤 4：PluginApi 将注册信息存储

```rust
pub struct PluginApi {
    parsers: Vec<Box<dyn Parser>>,
    file_formats: Vec<FileFormat>,
    event_handlers: Vec<Box<dyn Handler>>,
}
```

步骤 5：主程序通过注册表使用功能

```rust
fn open_file(path: &Path) -> Result<Document, Error> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap();
    let parser = self.plugin_api.find_parser_for_extension(ext)?;
    let blocks = parser.parse(content, path)?;
    Ok(Document::new(blocks))
}
```

---

## 插件库配置

### Cargo.toml 配置

插件需要单独编译为 cdylib：

```toml
# plugins/pajo-markdown/Cargo.toml

[lib]
name = "pajo_markdown"
crate-type = ["cdylib"]
```

### 编译产物

| 平台 | 产物 |
|------|------|
| Windows | `pajo_markdown.dll` |
| Linux | `libpajo_markdown.so` |
| macOS | `libpajo_markdown.dylib` |

---

## 设计要点总结

| 要点 | 说明 |
|------|------|
| **ABI 兼容** | 使用 `extern "C"` 确保跨编译器兼容 |
| **内存安全** | 通过 `Box::into_raw` 和 `Box::from_raw` 管理生命周期 |
| **平台适配** | 自动识别 .dll/.so/.dylib |
| **延迟加载** | 插件在需要时才加载 |
| **显式卸载** | 通过 `unload_plugin` 控制生命周期 |
| **错误隔离** | 单个插件失败不影响其他插件 |

---

## 相关文档

- [插件系统](../architecture/plugin.md)
- [插件发现机制](../architecture/plugin-discovery.md)
- [技术决策记录](../../.trae/documents/technical_decisions.md)