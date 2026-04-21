# 动态加载实现

本文档描述 Pajo 插件动态加载机制的具体实现。

---

## 概述

### 技术选型

基于 `libloading` 库实现跨平台动态加载：

| 方案 | 成熟度 | 跨平台 | 依赖 | 类型安全 |
|------|--------|--------|------|----------|
| **libloading** | ⭐⭐⭐⭐⭐ | Win/Linux/macOS | 零额外依赖 | ❌ 无编译时检查 |
| dynamic-plugin | ⭐⭐⭐ | 同上 | 较多 | ✅ 有 |
| 直接用 libc | ⭐⭐⭐ | 同上 | 无 | ❌ 无 |

**选择理由**：`libloading` 最成熟稳定，零额外依赖。

### 核心概念

```mermaid
flowchart TB
    subgraph Host["主程序 (Host)"]
        Loader[PluginLoader]
        System[PluginSystem]
        Loader --> System
    end
    
    subgraph Plugin["插件库 (Plugin)"]
        Entry[create_plugin<br/>extern C]
        Impl[Plugin 实现]
        Entry --> Impl
    end
    
    System -->|"load_plugin()"| Loader
    Loader -->|"dlopen/LoadLibrary"| Plugin
    Plugin -->|"*mut dyn Plugin"| Loader
    Loader -->|"Box<dyn Plugin>"| System
```

---

## 加载原理

### 动态库加载步骤

**步骤 1：加载动态库**

将动态库加载到内存。

**步骤 2：查找符号**

从动态库中查找入口函数 `create_plugin`。

**步骤 3：调用入口**

执行入口函数，创建插件实例。

**步骤 4：转换所有权**

将原始指针转换为 Rust 所有权。

### 类比说明

```
动态库 = 餐厅
入口函数 = 招牌菜

1. 找到餐厅（dlopen/LoadLibrary）
2. 翻开菜单找招牌菜（dlsym/GetProcAddress）
3. 点菜（调用函数）
```

---

## 插件发现流程

### 扫描目录

```mermaid
flowchart TB
    Start[启动扫描] --> ScanUser[扫描用户插件目录]
    ScanUser --> ScanSystem[扫描系统插件目录]
    ScanSystem --> Filter{是插件库?}
    Filter -->|是| Add[添加到列表]
    Filter -->|否| Skip[跳过]
    Add --> More{还有更多?}
    Skip --> More
    More -->|是| ScanUser
    More -->|否| Done[返回插件列表]
```

### 插件库识别

通过文件扩展名识别：

| 平台 | 扩展名 | 示例 |
|------|--------|------|
| Windows | `.dll` | `pajo_markdown.dll` |
| Linux | `.so` | `libpajo_markdown.so` |
| macOS | `.dylib` | `libpajo_markdown.dylib` |

### 目录结构

```
$EXECUTABLE_DIR/plugins/
├── pajo_markdown.dll      # Windows
├── libpajo_markdown.so    # Linux
└── libpajo_markdown.dylib # macOS
```

---

## 加载流程

### 完整加载流程

```mermaid
sequenceDiagram
    participant App as 主程序
    participant Loader as PluginLoader
    participant Lib as 动态库
    participant Plugin as 插件实例
    participant API as PluginApi

    App->>Loader: load_plugin(path)
    
    Loader->>Lib: dlopen(path)
    Lib-->>Loader: library handle
    
    Loader->>Lib: dlsym("create_plugin")
    Lib-->>Loader: 函数指针
    
    Loader->>Plugin: create_plugin()
    Plugin-->>Loader: *mut dyn Plugin
    
    Loader->>Loader: Box::from_raw(ptr)
    Loader-->>App: Box<dyn Plugin>
    
    App->>Plugin: initialize(api)
    Plugin->>API: 注册能力
    Plugin-->>App: Ok
    
    App-->>App: 插件加载完成
```

### 入口函数要求

插件必须导出 C ABI 兼容的入口函数：

```rust
// 必须使用 #[no_mangle] 保持函数名
// 必须使用 extern "C" 确保 ABI 兼容
#[no_mangle]
pub extern "C" fn create_plugin() -> *mut dyn Plugin {
    // 返回原始指针，所有权交给调用者
    Box::into_raw(Box::new(MyPlugin::new()))
}
```

### 为什么需要这些要求？

| 要求 | 原因 |
|------|------|
| `extern "C"` | C ABI 跨编译器兼容 |
| `*mut dyn Plugin` | 不能直接返回 `Box<dyn Plugin>`，需要传输原始指针 |
| `#[no_mangle]` | Rust 默认会 "mangle" 函数名，此属性保持原名 |

---

## 卸载流程

### 卸载步骤

```mermaid
sequenceDiagram
    participant App as 主程序
    participant System as PluginSystem
    participant Plugin as 插件实例
    participant Loader as PluginLoader
    participant Lib as 动态库

    App->>System: unload_plugin(id)
    
    System->>Plugin: shutdown()
    Plugin-->>System: Ok
    
    System->>System: 移除注册的能力
    
    System->>Loader: unload_plugin(id)
    Loader->>Loader: 移除 library handle
    
    Loader-->>System: Ok
    System-->>App: 卸载完成
    
    Note over Lib: 动态库被卸载<br/>内存被释放
```

### 资源清理

卸载时需要：

1. 调用插件的 `shutdown()` 方法
2. 移除所有已注册的能力
3. 释放动态库句柄
4. 释放内存

---

## 错误处理

### 错误类型

| 错误 | 原因 | 处理方式 |
|------|------|----------|
| LoadFailed | 动态库加载失败 | 记录日志，跳过 |
| SymbolNotFound | 入口函数不存在 | 标记为非插件，跳过 |
| CreateFailed | 插件创建失败 | 记录日志，跳过 |
| InitFailed | 初始化失败 | 卸载插件，记录错误 |

### 错误场景

加载非插件文件（如 `abc.dll`）时：

| 情况 | 原因 | 结果 |
|------|------|------|
| 1 | 文件不存在 | `Library::new()` 返回 `Err` |
| 2 | 没有 `create_plugin` 符号 | `lib.get()` 返回 `Err` |
| 3 | 有符号但签名不对 | 未定义行为或 panic |
| 4 | 有正确的符号 | 返回 `*mut dyn Plugin` |

### 防御措施

**检查符号是否存在**：

```rust
let create_fn = match lib.get(b"create_plugin") {
    Ok(f) => f,
    Err(e) => {
        return Err(PluginError::NotPlugin(format!(
            "{} is not a Pajo plugin: create_plugin symbol not found",
            path.display()
        )));
    }
};
```

**检查返回值是否为空**：

```rust
let plugin_ptr = create_fn();
if plugin_ptr.is_null() {
    return Err(PluginError::CreateFailed("null pointer".into()));
}
```

---

## 平台差异

### 动态库命名

| 平台 | 前缀 | 扩展名 | 示例 |
|------|------|--------|------|
| Windows | 无 | `.dll` | `my_plugin.dll` |
| Linux | `lib` | `.so` | `libmy_plugin.so` |
| macOS | `lib` | `.dylib` | `libmy_plugin.dylib` |

### 编译配置

**Cargo.toml**：

```toml
[lib]
name = "my_plugin"  # 自动添加平台前缀和扩展名
crate-type = ["cdylib"]
```

### 搜索路径

| 平台 | 默认搜索路径 |
|------|-------------|
| Windows | 应用目录、系统目录、PATH 环境变量 |
| Linux | LD_LIBRARY_PATH、/usr/lib、/usr/local/lib |
| macOS | DYLD_LIBRARY_PATH、@rpath、/usr/lib |

---

## 性能考虑

### 延迟加载

插件在需要时才加载，而非启动时全部加载。

### 缓存机制

已加载的插件库句柄被缓存，避免重复加载。

### 内存管理

- 插件实例使用 `Box` 管理内存
- 卸载时显式释放资源
- 避免内存泄漏

---

## 安全考虑

### ABI 兼容性

使用 C ABI 确保跨编译器兼容：

```rust
extern "C" fn create_plugin() -> *mut dyn Plugin
```

### 内存安全

通过 `Box::into_raw` 和 `Box::from_raw` 管理所有权：

```rust
// 插件端：移交所有权
Box::into_raw(Box::new(plugin))

// 主程序端：获取所有权
Box::from_raw(plugin_ptr)
```

### 错误隔离

单个插件加载失败不影响其他插件：

```rust
for path in plugin_paths {
    match loader.load_plugin(&path) {
        Ok(plugin) => { /* 加载成功 */ },
        Err(e) => {
            tracing::warn!("Failed to load plugin: {}", e);
            // 继续加载下一个
        }
    }
}
```

---

## 调试技巧

### 查看导出符号

**Linux/macOS**：

```bash
nm -D libmy_plugin.so | grep create_plugin
```

**Windows**：

```bash
dumpbin /exports my_plugin.dll
```

### 常见问题

**问题 1：符号未找到**

原因：忘记 `#[no_mangle]` 或 `extern "C"`

解决：确保入口函数正确声明

**问题 2：加载失败**

原因：动态库依赖缺失

解决：检查依赖库是否安装

**问题 3：崩溃或未定义行为**

原因：ABI 不兼容

解决：确保主程序和插件使用相同版本的 pajo-core

---

**父文档**: [文档索引](../INDEX.md) > [实现指南](../INDEX.md#实现指南)

**相关文档**:
- [插件系统架构](../architecture/plugin-system.md) - 插件接口和生命周期详解
- [插件开发指南](plugin-dev.md) - 如何开发 Pajo 插件
- [动态加载踩坑记录](../lessons/dynamic-loading-pitfalls.md) - 实现中的问题和解决方案
- [术语表](../glossary.md) - 标准术语定义
