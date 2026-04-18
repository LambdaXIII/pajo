# 架构概览

本文档概述 Pajo 的整体架构设计。

---

## 设计哲学

### 核心极简，能力外延

Pajo 的核心理念是"核心极简，能力外延"——核心只提供基础设施，所有业务功能通过插件实现。

### 一切皆块

文档内容的基本单元是 Block（块）。每个 Block 占据整行，垂直排列，类似 Markdown 的块级元素。

### 插件只与核心交互

插件之间不能直接调用，所有通信通过核心系统中转。核心是唯一的协调者。

### 内置渲染器不可覆盖

内置块类型（Heading、Paragraph 等）使用内置渲染器，插件不可覆盖。插件只能为自定义块类型注册渲染器。

---

## 项目结构

Pajo 使用 Cargo Workspace 组织代码，分为多个 crate：

```
pajo/
├── Cargo.toml                    # Workspace 配置
├── crates/
│   └── pajo-core/                # 核心库（第三方插件开发依赖）
│       ├── src/
│       │   ├── core/             # 核心类型（BlockId, PluginId, 错误类型）
│       │   ├── model/            # 数据模型（Document, Block, Inline）
│       │   ├── plugin/           # 插件接口（Plugin, Parser, BlockRenderer）
│       │   ├── event/            # 事件系统
│       │   └── registry/         # 注册表
│       └── Cargo.toml            # 不依赖 eframe/egui
├── pajo/                         # 主应用程序（GUI）
│   ├── src/
│   │   ├── main.rs               # 程序入口
│   │   ├── app.rs                # PajoApp
│   │   ├── render/               # 渲染系统（依赖 egui）
│   │   └── theme/                # 主题系统（依赖 egui）
│   └── Cargo.toml                # 依赖 pajo-core, eframe, egui
└── plugins/
    └── pajo-markdown/            # 内置 Markdown 解析插件
        ├── src/lib.rs
        └── Cargo.toml            # crate-type = ["cdylib"]
```

### Crate 职责

| Crate | 职责 | 依赖 |
|-------|------|------|
| `pajo-core` | 核心类型、数据模型、插件接口 | uuid, serde, thiserror |
| `pajo` | GUI 应用程序、渲染、主题 | pajo-core, eframe, egui |
| `pajo-markdown` | Markdown 解析插件 | pajo-core, pulldown-cmark |

---

## 系统架构

```mermaid
flowchart TB
    subgraph User["用户层"]
        UI["阅读界面"]
    end
    
    subgraph App["应用层"]
        WM["窗口管理"]
        IS["输入系统"]
        ED["事件分发器"]
    end
    
    subgraph Core["核心层"]
        PS["插件系统"]
        PR["解析器注册表"]
        RR["渲染器注册表"]
        RH["资源处理器注册表"]
        DM["文档模型"]
    end
    
    subgraph Plugins["插件层"]
        FB["文件夹浏览插件"]
        MD["Markdown插件"]
        IMG["图片插件"]
        AN["批注插件"]
    end
    
    User --> UI
    UI --> App
    App --> Core
    Core --> Plugins
```

---

## 模块职责

| 层次 | 模块 | 职责 |
|------|------|------|
| 用户层 | 阅读界面 | 用户交互入口 |
| 应用层 | 窗口管理 | 窗口创建、配置、生命周期 |
| 应用层 | 输入系统 | 键盘、鼠标输入处理 |
| 应用层 | 事件分发器 | 事件订阅、分发 |
| 核心层 | 插件系统 | 插件加载、生命周期管理 |
| 核心层 | 解析器注册表 | 文件解析器管理 |
| 核心层 | 渲染器注册表 | 块渲染器管理 |
| 核心层 | 资源处理器注册表 | 资源处理器管理 |
| 核心层 | 文档模型 | Document、Block 数据结构 |
| 插件层 | 各类插件 | 扩展功能 |

---

## 核心设计原则

### 1. Document 唯一性

一个实例只有一个 Document。文件夹浏览插件将文件夹包装为 Document。

### 2. 来源追踪

每个 Block 都携带 SourceInfo，记录原始文件、行号、提供者、解析者。支持批注追踪。

### 3. 插件协作

核心作为中心协调者，插件通过核心请求其他插件的能力。

```mermaid
sequenceDiagram
    participant FB as 文件夹浏览插件
    participant Core as 核心系统
    participant MD as Markdown插件
    
    FB->>Core: 请求解析 intro.md
    Core->>MD: parse(intro.md)
    MD-->>Core: Vec<Block>
    Core-->>FB: Vec<Block>
```

### 4. 插件动态加载

内置插件编译为动态库（.dll/.so/.dylib），与主程序一起打包分发：

- 主程序不通过 Cargo 依赖内置插件
- 运行时从 `plugins/` 目录动态加载
- 内置插件和第三方插件使用完全相同的加载机制
- 插件可以独立更新，无需重新编译主程序

---

## 相关文档

- [核心层设计](core.md)
- [数据模型](model.md)
- [插件系统](plugin.md)
- [渲染系统](render.md)
- [事件系统](event.md)
- [资源处理](resource.md)
- [插件协作](collaboration.md)
