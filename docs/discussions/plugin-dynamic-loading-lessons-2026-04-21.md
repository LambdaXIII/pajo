# 插件动态加载踩坑记录

**日期**: 2026-04-21
**类型**: 问题排查与经验总结
**相关模块**: `pajo-core/plugin/loader`, `pajo-core/plugin/system`, `plugins/pajo-markdown`

---

## 问题现象

1. 设置面板提示"没有已加载的插件"
2. 打开 Markdown 文件时崩溃：`exit code: 0xc000041d` / `STATUS_ACCESS_VIOLATION`
3. 关闭窗口时崩溃

---

## 根因与修复

### 1. Library 生命周期问题

**现象**: 插件加载成功，但调用方法时崩溃

**原因**: `PluginLoader` 是 `discover_and_load` 中的局部变量，函数返回后被销毁，`loaded_libs` 中的 `Library` 被释放，插件 vtable 失效

```rust
// 错误代码
pub fn discover_and_load(&mut self) -> Result<Vec<PluginId>, PluginError> {
    let mut loader = PluginLoader::new();  // 局部变量
    // ... 加载插件 ...
    // loader 在这里被销毁，DLL 被释放，vtable 失效！
}
```

**修复**: `PluginLoader` 不再持有 `Library`，`PluginSystem` 新增 `loaded_libs` 字段，与插件实例同生命周期

```rust
pub struct PluginSystem {
    plugins: Vec<Box<dyn Plugin>>,
    loaded_libs: Vec<Library>,  // DLL 句柄，与 plugins 同生命周期
    // ...
}
```

**经验**: 动态库句柄必须与插件实例同生命周期，不能作为局部变量

---

### 2. FFI 边界 fat pointer 问题

**现象**: 程序启动即崩溃，或插件加载后立即崩溃

**原因**: `extern "C" fn create_plugin() -> *mut dyn Plugin` 返回的是 fat pointer（16字节），但 C ABI 不保证正确处理

```rust
// 错误代码
#[no_mangle]
pub extern "C" fn create_plugin() -> *mut dyn Plugin {
    Box::into_raw(Box::new(MarkdownPlugin::new()))
}
```

`Box<dyn Plugin>` 是 fat pointer（数据指针 + vtable 指针），跨 DLL 边界时 vtable 信息损坏

**修复**: 引入 `PluginPtr` 结构体，将 fat pointer 拆分为两个 thin pointer

```rust
#[repr(C)]
pub struct PluginPtr {
    pub data: *mut c_void,
    pub vtable: *mut c_void,
}

impl PluginPtr {
    pub unsafe fn to_box(self) -> Box<dyn Plugin> {
        std::mem::transmute((self.data, self.vtable))
    }

    pub unsafe fn from_box(plugin: Box<dyn Plugin>) -> Self {
        let (data, vtable) = std::mem::transmute(plugin);
        Self { data, vtable }
    }
}

// 插件入口
#[no_mangle]
pub extern "C" fn create_plugin() -> PluginPtr {
    let plugin: Box<dyn Plugin> = Box::new(MarkdownPlugin::new());
    unsafe { PluginPtr::from_box(plugin) }
}
```

**经验**: Rust 动态加载 ≠ C 动态加载；`dyn Trait` 的 fat pointer 是 Rust 特有的，跨 FFI 边界必须特殊处理

---

### 3. 元数据未同步

**现象**: 设置面板显示"没有已加载的插件"，但 Markdown 文件能正常打开

**原因**: 动态加载插件后只存入 `plugins` 列表，忘记写入 `metadata` 映射表。设置面板通过 `plugins_metadata()` 读取 `metadata`

```rust
// 错误代码
self.plugins.push(plugin);           // 存了
self.metadata.insert(...);           // 忘了！
```

**修复**: 动态加载时从插件实例构建 `PluginManifest` 并存入 `metadata`

```rust
let manifest = PluginManifest {
    plugin: PluginMeta {
        id: plugin_id.clone(),
        name: plugin.name().to_string(),
        version: plugin.version().to_string(),
        description: None,
    },
    file_formats: Vec::new(),
};
self.plugins.push(plugin);
self.metadata.insert(plugin_id.clone(), manifest);  // 补上
```

**经验**: 加载逻辑和数据展示逻辑必须使用同一数据源

---

### 4. 销毁顺序问题

**现象**: 关闭窗口时崩溃

**原因**: `PluginSystem` 未实现 `Drop`，依赖自动销毁顺序。`plugins`（含 vtable）和 `loaded_libs`（DLL 句柄）的销毁顺序可能导致 DLL 先卸载、后释放插件对象

**修复**: 为 `PluginSystem` 实现 `Drop`，确保销毁前调用 `shutdown()` 正确卸载所有插件

```rust
impl Drop for PluginSystem {
    fn drop(&mut self) {
        self.shutdown();  // 先卸载插件，再释放 DLL
    }
}
```

**经验**: 持有动态库资源的类型必须显式实现 `Drop`，确保逆序清理

---

### 5. 开发环境插件路径问题

**现象**: 开发时插件 DLL 在 `target/debug/deps/`，但加载器只扫描 `exe_dir/plugins/`

**修复**: `default_search_dirs` 自动检测开发环境，添加 `deps/` 目录到搜索路径

```rust
if exe_dir.file_name().map_or(false, |n| n == "deps") {
    if let Some(target_dir) = exe_dir.parent() {
        dirs.push(target_dir.join("plugins"));
        dirs.push(exe_dir.to_path_buf());  // 也搜索 deps 本身
    }
}
```

**经验**: 开发/生产路径差异必须在加载器中处理

---

## 关键代码模式

### 安全的跨 DLL 插件传递

```rust
#[repr(C)]
pub struct PluginPtr {
    pub data: *mut c_void,
    pub vtable: *mut c_void,
}

impl PluginPtr {
    pub unsafe fn to_box(self) -> Box<dyn Plugin> {
        std::mem::transmute((self.data, self.vtable))
    }
}
```

### 生命周期管理

```rust
pub struct PluginSystem {
    plugins: Vec<Box<dyn Plugin>>,
    loaded_libs: Vec<Library>,
}

impl Drop for PluginSystem {
    fn drop(&mut self) {
        self.shutdown();
    }
}
```

---

## 相关文档

- [plugin-dynamic-loading.md](../architecture/plugin-dynamic-loading.md) - 原始设计文档
- [plugin-auto-load-spec.md](../architecture/plugin-auto-load-spec.md) - 自动加载规范
- [plugin.md](../architecture/plugin.md) - 插件系统架构
