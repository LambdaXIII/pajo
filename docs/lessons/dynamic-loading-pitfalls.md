# 动态加载插件的踩坑指南

**适用场景**: 插件系统、动态扩展、热加载架构

---

## 概述

动态加载插件是扩展应用能力的常用手段，但涉及跨边界资源管理时容易踩坑。本文总结五个常见问题及其通用解决思路。

---

## 1. 动态库生命周期问题

**现象**: 插件加载成功，但调用方法时崩溃

**原因**: 动态库句柄被提前释放，导致插件虚表失效

```
// 错误模式
function loadPlugin() {
    library = openLibrary("plugin.so")  // 局部变量
    plugin = library.getSymbol("create")()
    return plugin
    // library 被销毁，vtable 失效！
}
```

**解决方案**: 库句柄与插件实例同生命周期

```
class PluginSystem {
    plugins: List<Plugin>
    libraries: List<Library>   // 同生命周期
}
```

**经验教训**: 库句柄不能是局部变量，必须显式管理生命周期

---

## 2. FFI 边界指针问题

**现象**: 跨动态库边界调用时崩溃

**原因**: 某些语言的动态分发指针是 "fat pointer"，C ABI 不保证正确处理

```
// 错误模式
function create() -> *mut dyn Plugin  // 16字节 fat pointer
```

**解决方案**: 拆分为 thin pointer

```
struct PluginPtr {
    data: *mut void,    // 对象指针
    vtable: *mut void,  // 虚表指针
}
```

**经验教训**: 跨 FFI 边界使用最简单的 C 兼容类型

---

## 3. 元数据同步问题

**现象**: 插件功能正常，但 UI 不显示

**原因**: 加载逻辑更新了运行时列表，但忘记同步元数据存储

```
// 错误模式
function loadPlugin(path) {
    plugin = load(path)
    plugins.add(plugin)     // 更新运行时
    // 忘记更新 metadata！
}
```

**解决方案**: 使用单一数据源或确保同步更新

```
function loadPlugin(path) {
    plugin = load(path)
    plugins.add(plugin)
    metadata.set(plugin.id, manifest)  // 同时更新
}
```

**经验教训**: 加载逻辑和数据展示必须使用同一数据源

---

## 4. 销毁顺序问题

**现象**: 应用关闭时崩溃

**原因**: 动态库先被卸载，但库中对象还未销毁

```
// 错误模式
class PluginSystem {
    plugins: List<Plugin>      // 包含指向 DLL 的指针
    libraries: List<Library>   // DLL 句柄
}
// libraries 先于 plugins 销毁，vtable 访问失效
```

**解决方案**: 显式控制销毁顺序

```
function destroy() {
    // 1. 先销毁所有插件实例
    for plugin in plugins { plugin.shutdown() }
    plugins.clear()
    
    // 2. 再卸载动态库
    libraries.clear()
}
```

**经验教训**: 遵循"先创建的后销毁"原则（LIFO）

---

## 5. 开发环境路径问题

**现象**: 生产环境正常，开发环境加载不到插件

**原因**: 开发和生产环境的可执行文件位置不同

```
生产环境:  bin/myapp.exe, bin/plugins/
开发环境:  target/debug/myapp.exe, target/debug/deps/
```

**解决方案**: 加载器自动检测环境

```
function getSearchDirs() {
    exeDir = getExecutableDir()
    dirs = [exeDir.join("plugins")]
    
    // 检测开发环境
    if exeDir.name == "deps" {
        dirs.add(exeDir.parent().join("plugins"))
    }
    
    return dirs
}
```

**经验教训**: 使用可执行文件路径作为基准，自动适应不同部署场景

---

## 通用设计原则

| 原则 | 说明 |
|------|------|
| **生命周期显式管理** | 不依赖自动销毁，显式控制资源释放顺序 |
| **单一数据源** | 元数据和运行时状态保持一致 |
| **边界简化** | 跨 FFI/DLL 边界使用最简单的 C 兼容类型 |
| **环境透明** | 加载器自动适应开发和生产环境差异 |
| **防御性编程** | 假设动态库可能随时失效，做好空值检查 |

---

**父文档**: [文档索引](../INDEX.md) > [经验教训](../INDEX.md#经验教训)

**相关文档**:
- [动态加载机制](../implementation/dynamic-loading.md) - 动态加载实现细节
- [插件系统](../architecture/plugin-system.md) - 插件系统架构
- [插件开发](../implementation/plugin-dev.md) - 插件开发指南
