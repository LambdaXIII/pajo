# 事件系统

本文档描述 Pajo 的事件系统架构，包括事件分类、分发机制和处理流程。

---

## 概述

Pajo 采用事件驱动架构，通过事件系统实现核心与插件之间的解耦通信。事件系统负责：

- 接收来自用户界面和应用核心的事件
- 将事件分发给订阅的处理器
- 管理事件处理器的生命周期

---

## 事件分类

Pajo 区分两类事件：

| 类型 | 名称 | 说明 |
|------|------|------|
| AppEvent | 应用事件 | 应用级别的状态变化事件 |
| UserEvent | 用户交互事件 | 用户操作产生的交互事件 |

### AppEvent / 应用事件

应用事件表示应用程序级别的状态变化，通常由核心系统或插件系统触发。

**事件类型**：

- `DocumentOpened` - 文档已打开
- `DocumentClosed` - 文档已关闭
- `ThemeChanged` - 主题已切换
- `PluginLoaded` - 插件已加载
- `PluginUnloaded` - 插件已卸载

**特点**：

- 表示应用程序生命周期状态
- 由系统内部触发
- 用于通知插件应用状态变化

### UserEvent / 用户交互事件

用户交互事件表示用户的操作行为，由用户界面触发。

**事件类型**：

**块级事件**：
- `BlockClick` - 块被点击
- `CollapseToggle` - 折叠状态变化

**文本选择事件**：
- `TextSelect` - 文本被选择
- `TextDeselect` - 选择被清除

**链接事件**：
- `LinkClick` - 链接被点击

**附件事件**：
- `AttachmentTrigger` - 附件被触发

**导航事件**：
- `NavigateTo` - 导航到指定位置

**特点**：

- 表示用户的具体操作
- 由用户界面触发
- 携带操作相关的上下文信息

---

## 事件分发机制

### 架构概览

```mermaid
flowchart TB
    subgraph Sources["事件源"]
        UI["用户界面"]
        Plugin["插件系统"]
        Core["核心系统"]
    end

    subgraph Dispatcher["事件分发器"]
        Queue["事件队列"]
        Registry["处理器注册表"]
        Router["事件路由器"]
    end

    subgraph Handlers["事件处理器"]
        H1["批注插件"]
        H2["系统处理器"]
        H3["其他插件"]
    end

    UI -->|"UserEvent"| Queue
    Plugin -->|"AppEvent"| Queue
    Core -->|"AppEvent"| Queue

    Queue --> Router
    Router --> Registry
    Registry --> H1
    Registry --> H2
    Registry --> H3
```

### EventDispatcher / 事件分发器

事件分发器是事件系统的核心组件，负责管理和分发事件。

**核心职责**：

1. **事件队列管理**：维护待处理事件队列，支持嵌套分发
2. **处理器注册**：管理事件类型与处理器的映射关系
3. **事件路由**：根据事件类型将事件分发给对应的处理器

**关键机制**：

**订阅机制**：
- 处理器通过 `subscribe` 方法注册到特定事件类型
- 每个事件类型可以有多个处理器
- 处理器通过 `unsubscribe` 方法取消订阅

**分发机制**：
- 支持同步分发，保证事件处理顺序
- 使用分发标志防止嵌套分发导致的无限循环
- 分发完成后处理队列中的待处理事件

**事件类型匹配**：
- 特定类型匹配：只分发给订阅该类型的处理器
- 通配符匹配：`All` 类型可订阅所有事件

### 分发流程

```mermaid
sequenceDiagram
    participant Source as 事件源
    participant Dispatcher as 事件分发器
    participant Queue as 事件队列
    participant Registry as 处理器注册表
    participant Handler as 事件处理器

    Source->>Dispatcher: 发送事件

    alt 正在分发中
        Dispatcher->>Queue: 加入队列
    else 未在分发
        Dispatcher->>Dispatcher: 设置分发标志

        loop 处理事件
            Dispatcher->>Registry: 查询处理器
            Registry-->>Dispatcher: 返回处理器列表

            loop 调用每个处理器
                Dispatcher->>Handler: 调用 handle 方法
                Handler-->>Dispatcher: 处理完成
            end

            alt 队列不为空
                Queue->>Dispatcher: 取出下一个事件
            else 队列为空
                Dispatcher->>Dispatcher: 清除分发标志
            end
        end
    end
```

---

## 事件处理器

### EventHandler / 事件处理器接口

事件处理器是响应事件的核心组件，所有处理器必须实现统一接口。

**接口方法**：

- `handle(event, context)` - 处理事件的核心方法
- `interested_events()` - 声明感兴趣的事件类型

**设计要求**：

- **线程安全**：处理器必须支持多线程访问
- **非阻塞**：避免长时间阻塞事件分发
- **异常隔离**：处理器异常不应影响其他处理器

**事件上下文**：

事件上下文提供处理器访问应用程序状态的能力：

- 当前文档引用
- 当前主题信息
- 应用程序控制接口

### 系统默认处理器

系统提供默认处理器处理常见事件：

**处理的事件**：

- `LinkClick` - 打开外部链接
- `AttachmentTrigger` - 处理附件触发

**处理策略**：

- 链接：调用系统默认浏览器打开
- 文件附件：调用系统默认程序打开
- URL 附件：调用系统默认浏览器打开
- 内嵌附件：预留扩展点

**优先级**：

- 系统处理器作为默认处理器
- 插件可以覆盖系统处理器的行为
- 支持处理器链式调用

---

## 事件流程示例

### 批注创建流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as 用户界面
    participant ED as 事件分发器
    participant AP as 批注插件
    participant Core as 核心系统

    User->>UI: 选中文本
    UI->>ED: TextSelect 事件
    ED->>AP: 通知订阅者

    AP->>Core: 获取 Block 信息
    Core-->>AP: Block + SourceInfo

    AP->>AP: 显示批注对话框
    User->>AP: 输入批注内容
    AP->>AP: 保存批注
```

**流程说明**：

1. 用户在界面上选中文本
2. 界面触发 `TextSelect` 事件
3. 事件分发器将事件分发给批注插件
4. 批注插件获取相关 Block 信息
5. 显示批注输入对话框
6. 用户输入并保存批注

### 链接点击流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as 用户界面
    participant ED as 事件分发器
    participant SH as 系统处理器

    User->>UI: 点击链接
    UI->>ED: LinkClick 事件
    ED->>SH: 通知订阅者
    SH->>SH: 调用系统打开链接
```

**流程说明**：

1. 用户点击链接
2. 界面触发 `LinkClick` 事件
3. 事件分发器将事件分发给系统处理器
4. 系统处理器调用系统默认浏览器打开链接

---

## 设计原则

### 事件驱动解耦

- 核心系统不直接调用插件方法
- 通过事件机制实现松耦合通信
- 插件通过订阅事件响应系统行为

### 职责分离

- **事件源**：负责触发事件，不关心处理逻辑
- **事件分发器**：负责路由事件，不关心处理细节
- **事件处理器**：负责处理事件，不关心事件来源

### 扩展性

- 新功能通过添加新事件类型实现
- 新插件通过订阅事件集成
- 不修改核心系统即可扩展功能

---

## 相关文档

- [架构概览](overview.md)
- [插件系统](plugin.md)
- [渲染系统](render.md)
- [术语表](../glossary.md)
