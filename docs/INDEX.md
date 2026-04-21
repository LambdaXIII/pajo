# Pajo 文档索引

> **Pajo（一页书）** 是一款专注于**快速阅读与批注**的文档阅读器，使用**纯 Rust** 实现。

---

## 文档阅读路径

根据你的角色选择合适的学习路径：

### 新用户路径

从未使用过 Pajo？按此路径快速上手：

```mermaid
flowchart LR
    A[项目简介] --> B[安装指南]
    B --> C[快速开始]
    C --> D[用户场景]
```

1. [项目简介](getting-started/README.md) - 了解 Pajo 是什么、核心特性
2. [安装指南](getting-started/installation.md) - 系统要求和安装步骤
3. [快速开始](getting-started/quick-start.md) - 5 分钟掌握基本操作
4. [用户场景](concepts/user-scenarios.md) - 了解典型使用场景

### 开发者路径

想了解 Pajo 的设计和架构？按此路径深入学习：

```mermaid
flowchart LR
    A[设计哲学] --> B[核心概念]
    B --> C[架构概览]
    C --> D[三层架构]
    D --> E[数据模型]
```

1. [设计哲学](concepts/philosophy.md) - 理解"核心极简，能力外延"理念
2. [核心概念](concepts/core-concepts.md) - 掌握 Block、Document、Plugin 等核心概念
3. [架构概览](architecture/overview.md) - 了解系统整体架构
4. [三层架构详解](architecture/layers.md) - 深入框架层、引擎层、协调层
5. [数据模型](architecture/data-model.md) - 理解核心数据结构

### 插件开发者路径

想为 Pajo 开发插件？按此路径学习插件开发：

```mermaid
flowchart LR
    A[插件系统架构] --> B[插件开发指南]
    B --> C[动态加载实现]
    C --> D[内置数据结构]
```

1. [插件系统架构](architecture/plugin-system.md) - 了解插件接口和生命周期
2. [插件开发指南](implementation/plugin-dev.md) - 学习如何开发插件
3. [动态加载实现](implementation/dynamic-loading.md) - 理解动态加载机制
4. [内置数据结构](architecture/built-in-types.md) - 了解可用的 Block 类型

---

## 快速导航

### 入门指南

| 文档 | 说明 | 预计阅读时间 |
|------|------|-------------|
| [项目简介](getting-started/README.md) | Pajo 是什么，为什么选择它 | 3 分钟 |
| [安装指南](getting-started/installation.md) | 系统要求和安装步骤 | 5 分钟 |
| [快速开始](getting-started/quick-start.md) | 5 分钟掌握基本操作 | 5 分钟 |
| [开发指南](guides/development.md) | 开发环境搭建和规范 | 10 分钟 |

### 概念设计

| 文档 | 说明 | 预计阅读时间 |
|------|------|-------------|
| [设计哲学](concepts/philosophy.md) | 项目设计理念和目标 | 10 分钟 |
| [核心概念](concepts/core-concepts.md) | Block、Document、Plugin 等核心概念 | 15 分钟 |
| [用户场景](concepts/user-scenarios.md) | 典型用户使用场景 | 10 分钟 |

### 架构设计

| 文档 | 说明 | 预计阅读时间 |
|------|------|-------------|
| [架构概览](architecture/overview.md) | 系统架构和设计原则 | 10 分钟 |
| [三层架构详解](architecture/layers.md) | 框架层、引擎层、协调层 | 15 分钟 |
| [数据模型](architecture/data-model.md) | Document、Block、SourceInfo | 15 分钟 |
| [内置数据结构](architecture/built-in-types.md) | 内置 Block 类型、Inline Enum | 15 分钟 |
| [插件系统架构](architecture/plugin-system.md) | 插件接口、生命周期、发现机制 | 20 分钟 |
| [Markdown 插件](architecture/markdown-plugin.md) | Markdown 解析插件设计 | 15 分钟 |
| [渲染系统](architecture/render-system.md) | 渲染器注册表、内置渲染器 | 15 分钟 |
| [渲染器设计](architecture/renderer-design.md) | 各类型 Block 渲染器详细设计 | 20 分钟 |
| [事件系统](architecture/event-system.md) | AppEvent、UserEvent、EventDispatcher | 15 分钟 |
| [资源系统](architecture/resource-system.md) | ResourceHandler、图片处理、缓存机制 | 15 分钟 |
| [插件协作](architecture/collaboration.md) | 多文件拼接、来源追踪 | 10 分钟 |

### 实现指南

| 文档 | 说明 | 预计阅读时间 |
|------|------|-------------|
| [插件开发指南](implementation/plugin-dev.md) | 如何开发 Pajo 插件 | 30 分钟 |
| [动态加载实现](implementation/dynamic-loading.md) | 插件动态加载机制详解 | 20 分钟 |
| [Block 类型实现](implementation/block-types.md) | 内置 Block 类型实现细节 | 15 分钟 |
| [行内类型实现](implementation/inline-types.md) | Inline 类型实现细节 | 15 分钟 |

### 开发指南

| 文档 | 说明 | 预计阅读时间 |
|------|------|-------------|
| [开发指南](guides/development.md) | 开发环境搭建和规范 | 10 分钟 |
| [调试指南](guides/debugging.md) | 调试技巧和常见问题 | 15 分钟 |
| [测试指南](guides/testing.md) | 测试策略和最佳实践 | 15 分钟 |
| [贡献指南](guides/contribution.md) | 如何为项目贡献代码 | 10 分钟 |

### 设计决策

| 文档 | 说明 | 预计阅读时间 |
|------|------|-------------|
| [为什么 Block 是 Trait](decisions/why-block-trait.md) | Block trait vs enum 的设计决策 | 10 分钟 |
| [为什么使用 Inline Enum](decisions/why-inline-enum.md) | Inline enum vs struct 的设计决策 | 10 分钟 |
| [插件生命周期决策](decisions/plugin-lifecycle.md) | 插件生命周期设计决策 | 10 分钟 |

### 经验教训

| 文档 | 说明 | 预计阅读时间 |
|------|------|-------------|
| [动态加载踩坑记录](lessons/dynamic-loading-pitfalls.md) | 动态加载实现中的问题和解决方案 | 15 分钟 |

### 讨论记录

| 文档 | 说明 | 日期 |
|------|------|------|
| [Block 设计讨论](archive/discussions/block-design-2026-04-19.md) | Block trait 设计讨论 | 2026-04-19 |
| [Block 渲染器架构讨论](archive/discussions/block-renderer-architecture-2026-04-19.md) | 渲染器架构设计讨论 | 2026-04-19 |
| [行内设计讨论](archive/discussions/inline-design-2026-04-19.md) | Inline 类型设计讨论 | 2026-04-19 |
| [渲染器架构最终方案](archive/discussions/renderer-architecture-final-2026-04-19.md) | 渲染器架构最终确定 | 2026-04-19 |
| [插件动态加载经验总结](archive/discussions/plugin-dynamic-loading-lessons-2026-04-21.md) | 动态加载实现经验 | 2026-04-21 |

### 参考

| 文档 | 说明 |
|------|------|
| [术语表](glossary.md) | 核心术语定义（中英文对照） |
| [设计图表集](design-diagrams.md) | 所有架构图表索引 |

---

## 完整文档结构

```
docs/
├── INDEX.md                          # 本文档（文档导航入口）
├── glossary.md                       # 术语表
├── design-diagrams.md                # 设计图表集
├── concept.md                        # 概念设计（旧版）
├── development.md                    # 开发指南（旧版）
│
├── getting-started/                  # 入门指南
│   ├── README.md                     # 项目简介
│   ├── installation.md               # 安装指南
│   └── quick-start.md                # 快速开始
│
├── concepts/                         # 概念设计
│   ├── philosophy.md                 # 设计哲学
│   ├── core-concepts.md              # 核心概念
│   └── user-scenarios.md             # 用户场景
│
├── architecture/                     # 架构设计
│   ├── overview.md                   # 架构概览
│   ├── layers.md                     # 三层架构详解
│   ├── data-model.md                 # 数据模型
│   ├── built-in-types.md             # 内置数据结构
│   ├── plugin-system.md              # 插件系统架构
│   ├── markdown-plugin.md            # Markdown 插件设计
│   ├── render-system.md              # 渲染系统
│   ├── renderer-design.md            # 渲染器设计
│   ├── event-system.md               # 事件系统
│   ├── resource-system.md            # 资源系统
│   ├── collaboration.md              # 插件协作
│   ├── plugin-discovery.md           # 插件发现机制
│   ├── plugin-dynamic-loading.md     # 插件动态加载（旧版）
│   ├── plugin-auto-load-spec.md      # 插件自动加载规范
│   ├── plugin-auto-load-tasks.md     # 插件自动加载任务
│   └── plugin-auto-load-checklist.md # 插件自动加载检查清单
│
├── implementation/                   # 实现指南
│   ├── plugin-dev.md                 # 插件开发指南
│   ├── dynamic-loading.md            # 动态加载实现
│   ├── block-types.md                # Block 类型实现
│   └── inline-types.md               # 行内类型实现
│
├── guides/                           # 开发指南
│   ├── development.md                # 开发指南
│   ├── debugging.md                  # 调试指南
│   ├── testing.md                    # 测试指南
│   └── contribution.md               # 贡献指南
│
├── decisions/                        # 设计决策
│   ├── why-block-trait.md            # 为什么 Block 是 Trait
│   ├── why-inline-enum.md            # 为什么使用 Inline Enum
│   └── plugin-lifecycle.md           # 插件生命周期决策
│
├── lessons/                          # 经验教训
│   └── dynamic-loading-pitfalls.md   # 动态加载踩坑记录
│
└── archive/                          # 归档文档
    ├── README.md                     # 归档说明
    ├── architecture.v1.md            # 旧版架构文档
    └── discussions/                  # 讨论记录
        ├── block-design-2026-04-19.md
        ├── block-renderer-architecture-2026-04-19.md
        ├── inline-design-2026-04-19.md
        ├── renderer-architecture-final-2026-04-19.md
        └── plugin-dynamic-loading-lessons-2026-04-21.md
```

---

## 核心设计原则

| 原则 | 说明 |
|------|------|
| **核心极简，能力外延** | 核心只提供基础设施，所有业务功能通过插件实现 |
| **一切皆块** | 文档内容的基本单元是 Block，垂直排列 |
| **插件只与核心交互** | 核心是唯一协调者，插件之间不能直接调用 |
| **Document 唯一性** | 一个实例只有一个 Document |
| **来源追踪** | 每个 Block 可追溯到原始文件 |
| **内置渲染器不可覆盖** | 插件只能为自定义块注册渲染器 |

---

## 开发规范

- **语言**: Rust 1.75+
- **构建**: `cargo build`
- **运行**: `cargo run`
- **术语**: 使用 [术语表](glossary.md) 中的标准术语
- **插件**: 核心只提供基础设施，所有业务功能通过插件实现

---

## 相关文档

- [项目简介](getting-started/README.md) - 了解 Pajo 的基本信息
- [设计哲学](concepts/philosophy.md) - 理解项目设计理念
- [术语表](glossary.md) - 查阅标准术语定义
