# 架构概览

本文档概述 Pajo 的整体架构设计。

---

## 设计哲学

### 核心极简，能力外延

Pajo 的核心理念是"核心极简，能力外延"——主程序只提供框架、引擎和协调，所有业务功能通过插件实现。

### 插件优先

各种内容类型、渲染方式、资源处理都通过插件实现。主程序不包含业务逻辑，只负责协调。

---

## 主程序三层架构

```mermaid
flowchart TB
    subgraph Pajo["Pajo 主程序"]
        subgraph Layers["三层架构"]
            Framework["框架层 Framework"]
            Engine["引擎层 Engine"]
            Orchestrator["协调层 Orchestrator"]
        end
        
        PluginSystem["插件系统 Plugin"]
    end
    
    subgraph Plugins["插件"]
        Parser["解析插件 Parser"]
        Renderer["渲染插件 Renderer"]
        Panel["面板插件 Panel"]
    end
    
    Framework --> PluginSystem
    Engine --> PluginSystem
    Orchestrator --> PluginSystem
    
    PluginSystem --> Parser
    PluginSystem --> Renderer
    PluginSystem --> Panel
```

### 框架层 (Framework)

提供基础设施，不处理业务逻辑：

| 模块 | 职责 |
|------|------|
| 窗口管理 | eframe/egui 集成，窗口生命周期 |
| 事件系统 | 事件定义、分发、订阅 |
| 主题系统 | 主题加载、样式查询 |
| 配置管理 | 设置读写、默认值 |

### 引擎层 (Engine)

核心能力引擎：

| 模块 | 职责 |
|------|------|
| 渲染引擎 | BlockRenderer 管理、RenderContext 提供、绘制调度 |
| 布局引擎 | 虚拟化计算、视口管理 |
| 资源管理 | 图片缓存、字体管理 |
| 虚拟化 | 可见性计算、高度估算 |

### 协调层 (Orchestrator)

连接框架、引擎和插件：

| 模块 | 职责 |
|------|------|
| 插件生命周期 | 加载、初始化、启用/禁用、卸载 |
| 事件路由 | 用户输入 → 插件处理 → 界面更新 |
| 文档加载协调 | 文件读取 → 解析器选择 → Block 构建 → Renderer 创建 |
| 面板管理 | 侧边栏、底部栏、浮动面板的注册和布局 |

---

## 项目结构

Pajo 使用 Cargo Workspace 组织代码：

```
pajo/
├── Cargo.toml                    # Workspace 配置
├── crates/
│   └── pajo-core/                # 核心库（第三方插件开发依赖）
│       ├── src/
│       │   ├── core/             # 核心类型（BlockId, PluginId, 错误类型）
│       │   ├── model/            # 数据模型（Block trait, Inline enum）
│       │   ├── plugin/           # 插件接口（Parser, BlockRenderer）
│       │   └── event/            # 事件系统
│       └── Cargo.toml            # 不依赖 eframe/egui
├── pajo/                         # 主应用程序（GUI）
│   ├── src/
│   │   ├── main.rs               # 程序入口
│   │   ├── app.rs                # PajoApp
│   │   ├── framework/            # 框架层
│   │   ├── engine/               # 引擎层
│   │   └── orchestrator/         # 协调层
│   └── Cargo.toml                # 依赖 pajo-core, eframe, egui
└── plugins/
    └── pajo-markdown/            # 内置 Markdown 解析插件
        ├── src/lib.rs
        └── Cargo.toml            # crate-type = ["cdylib"]
```

### Crate 职责

| Crate | 职责 | 依赖 |
|-------|------|------|
| `pajo-core` | 核心类型、数据模型、插件接口 | uuid, thiserror, quick-xml |
| `pajo` | GUI 应用程序、框架层、引擎层、协调层 | pajo-core, eframe, egui |
| `pajo-markdown` | Markdown 解析插件（动态加载） | pajo-core |

---

## 核心设计原则

### 1. Block 是 Trait

Block 是插件扩展的主要接口：

```rust
pub trait Block: Send + Sync {
    fn id(&self) -> BlockId;
    fn meta(&self) -> &BlockMeta;
    fn heading_level(&self) -> Option<u8>;
    fn block_type_id(&self) -> &'static str;
    fn as_any(&self) -> &dyn Any;
}
```

插件可以定义自己的 Block 类型，通过 `block_type_id()` 识别。

### 2. Inline 是可选数据结构

Inline 是核心提供的数据结构，插件可以选择使用或不使用：

```rust
pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Code(String),
    Link { text: String, target: String },
    Image { source: String, alt: String },
    Emoji(String),
    LineBreak,
}
```

### 3. 每个 Block 对应一个 Renderer 实例

每个 Block 有独立的 Renderer 实例，生命周期与文档相同：

```rust
pub trait BlockRenderer: Send {
    fn new(block: &dyn Block) -> Self where Self: Sized;
    fn render(&mut self, ctx: &mut dyn RenderContext);
    fn needs_update(&self) -> bool { false }
    fn update(&mut self);
    fn estimate_height(&self, available_width: f32) -> f32;
}
```

### 4. 视口外不渲染但继续更新

视口外的 Block 不调用 `render()`，但仍然调用 `update()`：

- **性能**: 避免绘制不可见内容
- **功能完整性**: GIF 动画、异步加载等任务在后台继续执行
- **用户体验**: 滚动回来时内容已准备就绪

---

## 内置插件

内置插件仅记录功能，不包含实现细节：

| 插件 | 功能 | 扩展点 |
|------|------|--------|
| Markdown Parser | 解析 .md 文件为 Block 序列 | Parser |
| 内置渲染器 | 渲染 heading/paragraph/code 等 | BlockRendererFactory |
| 批注插件 | 文本选择、批注创建、批注显示 | EventHandler, PanelProvider |
| 大纲面板 | 显示文档标题结构 | PanelProvider |
| 文件浏览 | 文件夹作为 Document 展示 | Parser, BlockRendererFactory |

---

## 相关文档

- [数据模型](model.md)
- [渲染系统](render.md)
- [插件系统](plugin.md)
- [核心层设计](core.md)
- [术语表](../glossary.md)
