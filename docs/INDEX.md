# Pajo 文档索引

Pajo（一页书）是一款专注于**快速阅读与批注**的文档阅读器，使用**纯 Rust** 实现。

---

## 文档结构

```
docs/
├── INDEX.md                    # 本文档（文档索引）
├── glossary.md                  # 术语表
├── design-diagrams.md           # 设计图表集
├── concept.md                   # 概念设计
├── development.md               # 开发指南
├── architecture/                # 架构设计
│   ├── overview.md              # 架构概览
│   ├── core.md                  # 核心层设计
│   ├── model.md                 # 数据模型
│   ├── built-in-types.md        # 内置数据结构
│   ├── plugin.md                # 插件系统
│   ├── plugin-dynamic-loading.md # 插件动态加载机制
│   ├── markdown-plugin.md        # Markdown 插件设计
│   ├── render.md                # 渲染系统
│   ├── renderer-design.md       # 渲染器设计
│   ├── event.md                 # 事件系统
│   ├── resource.md              # 资源处理
│   └── collaboration.md         # 插件协作
└── archive/                     # 归档文档
    └── architecture.v1.md       # 旧版架构文档
```

---

## 快速导航

### 入门

| 文档 | 说明 |
|------|------|
| [概念设计](concept.md) | 项目设计理念和目标 |
| [开发指南](development.md) | 开发环境搭建和规范 |

### 架构设计

| 文档 | 说明 |
|------|------|
| [架构概览](architecture/overview.md) | 系统架构和设计原则 |
| [核心层设计](architecture/core.md) | 插件系统、注册表、主题系统 |
| [数据模型](architecture/model.md) | Document、Block、SourceInfo |
| [内置数据结构](architecture/built-in-types.md) | 内置 Block 类型、Inline Enum |
| [插件系统](architecture/plugin.md) | Parser、BlockRenderer、ResourceHandler、EventHandler |
| [Markdown 插件](architecture/markdown-plugin.md) | Markdown 解析插件设计 |
| [渲染系统](architecture/render.md) | 渲染器注册表、内置渲染器 |
| [渲染器设计](architecture/renderer-design.md) | 各类型 Block 渲染器详细设计 |
| [事件系统](architecture/event.md) | AppEvent、UserEvent、EventDispatcher |
| [资源处理](architecture/resource.md) | ResourceHandler、图片处理 |
| [插件协作](architecture/collaboration.md) | 多文件拼接、来源追踪 |

### 参考

| 文档 | 说明 |
|------|------|
| [术语表](glossary.md) | 核心术语定义（中英文对照） |
| [设计图表集](design-diagrams.md) | 所有架构图表索引 |

---

## 核心设计原则

1. **一切皆块**：文档内容的基本单元是 Block，垂直排列
2. **插件只与核心交互**：核心是唯一协调者
3. **Document 唯一性**：一个实例只有一个 Document
4. **来源追踪**：每个 Block 可追溯到原始文件
5. **内置渲染器不可覆盖**：插件只能为自定义块注册渲染器

---

## 开发规范

- **语言**: Rust 1.75+
- **构建**: `cargo build`
- **运行**: `cargo run`
- **术语**: 使用 [术语表](glossary.md) 中的标准术语