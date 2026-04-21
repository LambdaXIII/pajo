# 架构概览

本文档是 Pajo 架构的入口，概述设计哲学、三层架构和核心设计原则。

---

## 设计哲学

### 核心极简，能力外延

Pajo 的核心理念是"核心极简，能力外延"——主程序只提供框架、引擎和协调，所有业务功能通过插件实现。

### 插件优先

各种内容类型、渲染方式、资源处理都通过插件实现。主程序不包含业务逻辑，只负责协调。

---

## 三层架构

Pajo 主程序采用三层架构设计，每层职责明确，依赖关系清晰。

```mermaid
flowchart TB
    subgraph Pajo["Pajo 主程序"]
        subgraph Layers["三层架构"]
            Framework["框架层 Framework<br/>基础设施"]
            Engine["引擎层 Engine<br/>核心能力"]
            Orchestrator["协调层 Orchestrator<br/>业务协调"]
        end

        PluginSystem["插件系统"]
    end

    subgraph Plugins["插件生态"]
        Parser["解析插件"]
        Renderer["渲染插件"]
        Panel["面板插件"]
    end

    Framework --> Engine
    Engine --> Orchestrator
    Orchestrator --> PluginSystem

    PluginSystem --> Parser
    PluginSystem --> Renderer
    PluginSystem --> Panel
```

### 层次职责

| 层次 | 职责 | 关键词 |
|------|------|--------|
| **框架层** | 提供基础设施，不处理业务逻辑 | 窗口、事件、主题、配置 |
| **引擎层** | 提供核心能力引擎 | 渲染、布局、资源、虚拟化 |
| **协调层** | 连接框架、引擎和插件 | 生命周期、路由、协调、管理 |

> 详细说明见 [三层架构详解](layers.md)

---

## 核心设计原则

### 1. Block 是 Trait

Block 是插件扩展的主要接口。插件可以定义自己的 Block 类型，通过 `block_type_id()` 识别。

### 2. Inline 是可选数据结构

Inline 是核心提供的数据结构，插件可以选择使用或不使用。

### 3. 每个 Block 对应一个 Renderer 实例

每个 Block 有独立的 Renderer 实例，生命周期与文档相同。

### 4. 视口外不渲染但继续更新

视口外的 Block 不调用 `render()`，但仍然调用 `update()`：
- **性能**：避免绘制不可见内容
- **功能完整性**：GIF 动画、异步加载等任务在后台继续执行
- **用户体验**：滚动回来时内容已准备就绪

---

## 项目结构

Pajo 使用 Cargo Workspace 组织代码：

```
pajo/
├── crates/
│   └── pajo-core/          # 核心库（插件开发依赖）
├── pajo/                   # 主应用程序（GUI）
│   ├── src/
│   │   ├── framework/      # 框架层
│   │   ├── engine/         # 引擎层
│   │   └── orchestrator/   # 协调层
│   └── Cargo.toml
└── plugins/                # 插件目录
    └── pajo-markdown/      # 内置 Markdown 插件
```

### Crate 职责

| Crate | 职责 | 依赖 |
|-------|------|------|
| `pajo-core` | 核心类型、数据模型、插件接口 | uuid, thiserror |
| `pajo` | GUI 应用程序、三层架构实现 | pajo-core, eframe, egui |
| `pajo-markdown` | Markdown 解析插件 | pajo-core |

---

**父文档**: [文档索引](../INDEX.md) > [架构设计](../INDEX.md#架构设计)

**相关文档**:
- [三层架构详解](layers.md) - 框架层、引擎层、协调层的详细说明
- [数据模型](data-model.md) - Block、Inline 等核心数据结构
- [渲染系统](render-system.md) - 渲染引擎和 Renderer 设计
- [事件系统](event-system.md) - 事件分类、分发和处理
- [插件系统架构](plugin-system.md) - 插件接口和生命周期
- [设计哲学](../concepts/philosophy.md) - 项目设计理念
- [核心概念](../concepts/core-concepts.md) - Block、Document、Plugin 等核心概念
- [术语表](../glossary.md) - 标准术语定义
