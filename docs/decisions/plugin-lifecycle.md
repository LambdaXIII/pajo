# 决策：插件生命周期设计

**状态**: 已确定  
**日期**: 2026-04-19  
**影响范围**: 插件系统、资源管理

---

## 问题背景

插件系统需要管理插件从发现到卸载的完整生命周期：

- 如何确保插件按正确顺序加载和初始化？
- 如何处理插件依赖关系？
- 如何保证插件异常不破坏系统稳定性？
- 如何优雅地卸载插件并释放资源？

---

## 生命周期状态

```mermaid
stateDiagram-v2
    [*] --> Discovered: 扫描发现
    Discovered --> Resolved: 清单解析成功
    Discovered --> Unloaded: 清单解析失败

    Resolved --> Loading: 开始加载
    Loading --> Initializing: 库加载成功
    Loading --> Unloaded: 加载失败

    Initializing --> Active: initialize() 成功
    Initializing --> Unloaded: 初始化失败

    Active --> ShuttingDown: 关闭信号
    ShuttingDown --> Unloaded: 清理完成

    Unloaded --> [*]
```

---

## 状态定义

| 状态 | 说明 | 进入条件 | 允许操作 |
|------|------|----------|----------|
| **Discovered** | 已发现 | 扫描到 `pajo.toml` | 解析清单 |
| **Resolved** | 依赖已解析 | 清单解析成功 | 加载库 |
| **Loading** | 加载中 | 开始加载动态库 | 查找入口函数 |
| **Initializing** | 初始化中 | 库加载成功 | 调用 `initialize()` |
| **Active** | 运行中 | 初始化成功 | 提供服务 |
| **ShuttingDown** | 关闭中 | 收到关闭信号 | 调用 `shutdown()` |
| **Unloaded** | 已卸载 | 清理完成 | 释放内存 |

---

## 状态转换规则

### 转换矩阵

```
当前状态 \ 目标状态 | Resolved | Loading | Initializing | Active | ShuttingDown | Unloaded
-------------------|----------|---------|--------------|--------|--------------|----------
Discovered         |    ✓     |    ✗    |      ✗       |   ✗    |      ✗       |    ✓(失败)
Resolved           |    ✗     |    ✓    |      ✗       |   ✗    |      ✗       |    ✗
Loading            |    ✗     |    ✗    |      ✓       |   ✗    |      ✗       |    ✓(失败)
Initializing       |    ✗     |    ✗    |      ✗       |   ✓    |      ✗       |    ✓(失败)
Active             |    ✗     |    ✗    |      ✗       |   ✗    |      ✓       |    ✗
ShuttingDown       |    ✗     |    ✗    |      ✗       |   ✗    |      ✗       |    ✓
Unloaded           |    ✗     |    ✗    |      ✗       |   ✗    |      ✗       |    ✗
```

### 关键规则

1. **单向转换**：状态只能向前或向 Unloaded，不能回退
2. **失败即卸载**：任何阶段失败直接进入 Unloaded
3. **依赖先行**：依赖插件必须达到 Active 状态，当前插件才能初始化
4. **逆序关闭**：关闭时按依赖图的逆序调用 `shutdown()`

---

## 依赖管理

### 依赖声明

```toml
[plugin]
id = "pajo.advanced-markdown"
name = "Advanced Markdown"

[plugin.dependencies]
pajo-core = "0.1.0"
pajo-markdown = ">=0.2.0"  # 依赖其他插件
```

### 拓扑排序

```mermaid
flowchart LR
    A[pajo-core] --> B[pajo-markdown]
    A --> C[pajo-image-handler]
    B --> D[pajo-advanced-markdown]
    C --> D

    subgraph "加载顺序"
        direction TB
        S1[1. pajo-core]
        S2[2. pajo-markdown]
        S3[2. pajo-image-handler]
        S4[3. pajo-advanced-markdown]
    end
```

**加载顺序**：核心优先，依赖先加载，并行加载无依赖的插件

---

## 错误处理策略

| 错误场景 | 处理方式 | 系统影响 |
|----------|----------|----------|
| 清单解析失败 | 记录日志，标记为 Unloaded | 无影响 |
| 动态库加载失败 | 记录日志，标记为 Unloaded | 无影响 |
| 入口函数缺失 | 记录日志，标记为 Unloaded | 无影响 |
| 初始化失败 | 卸载插件，释放资源 | 该插件不可用 |
| 运行时 panic | 捕获 panic，尝试恢复 | 单个插件失败 |

### 部分容错原则

```
单个插件失败不影响其他插件加载和运行
```

---

## 资源管理

### 初始化阶段

```rust
fn initialize(&mut self, api: &mut dyn PluginApi) -> Result<(), PluginError> {
    // 1. 注册解析器
    api.register_parser(Box::new(MyParser))?;
    
    // 2. 注册渲染器
    api.register_renderer(Box::new(MyRendererFactory))?;
    
    // 3. 订阅事件
    api.subscribe(EventType::DocumentOpen, self)?;
    
    Ok(())
}
```

### 关闭阶段

```rust
fn shutdown(&mut self) -> Result<(), PluginError> {
    // 1. 取消事件订阅
    // 2. 释放资源
    // 3. 保存状态（可选）
    Ok(())
}
```

---

## 设计原因

| 设计选择 | 原因 |
|----------|------|
| **显式状态机** | 清晰定义插件各阶段，便于调试和监控 |
| **依赖拓扑排序** | 确保插件按正确顺序加载，避免运行时依赖缺失 |
| **失败即卸载** | 隔离故障，防止问题插件影响系统 |
| **逆序关闭** | 确保依赖插件后关闭，避免悬空引用 |
| **部分容错** | 提升系统健壮性，单个插件失败不导致整体失败 |

---

## 权衡与代价

| 权衡 | 说明 |
|------|------|
| 状态机复杂度 | 增加代码复杂度，但换来清晰的生命周期管理 |
| 依赖解析开销 | 启动时需要构建依赖图，但可缓存结果 |
| 内存占用 | 维护状态机需要额外内存，但可忽略 |

---

## 相关决策

- [why-block-trait.md](./why-block-trait.md) - Block 抽象接口设计
- [why-inline-enum.md](./why-inline-enum.md) - Inline 枚举设计

---

## 结论

插件生命周期采用显式状态机设计，通过依赖拓扑排序确保正确加载顺序，通过部分容错策略保证系统稳定性。这是支持动态插件系统的必要基础设施。
