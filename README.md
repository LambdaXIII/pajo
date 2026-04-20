# Pajo

> **Pa**ge + **Jo**urney = 流畅的阅读体验  
> 世界语 **Paĝo** · 中文名 **一页书**

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Pajo** 是一款专注于**快速阅读与批注**的文档阅读器，使用**纯 Rust** 实现。

---

## 设计理念

> **核心极简，能力外延**
>
> 核心只提供基础设施，所有业务功能通过插件实现。

---

## 目录

- [特性](#特性)
- [快速开始](#快速开始)
- [项目结构](#项目结构)
- [架构概览](#架构概览)
- [核心概念](#核心概念)
- [插件系统](#插件系统)
- [路线图](#路线图)
- [许可证](#许可证)

---

## 特性

### 核心特性

| 特性 | 说明 |
|------|------|
| **极简专注** | 去除一切干扰，提供纯粹的阅读体验 |
| **极速响应** | 无论文件大小，瞬间打开即刻阅读 |
| **灵活布局** | 滚动浏览或翻页阅读，插件可扩展新布局方式 |
| **强大批注** | 批注与原文深度绑定，支持审阅模式 |
| **插件扩展** | 几乎所有功能都是插件，自由组合 |

### 技术亮点

- **纯 Rust 实现** — 内存安全、零成本抽象、高性能
- **插件动态加载** — 内置插件与第三方插件使用完全相同的机制
- **来源追踪** — 每个块可追溯到原始文件位置（文件 + 行号）
- **多文件拼接** — 文件夹浏览时自动拼接多个文件为一个文档
- **主题系统** — 支持亮色/暗色主题，可自定义颜色和字体

---

## 快速开始

### 环境要求

- **Rust**: 1.75+
- **平台**: Windows / macOS / Linux

### 安装与运行

```bash
# 克隆仓库
git clone https://github.com/yourusername/pajo.git
cd pajo

# 构建 Release 版本
cargo build --release

# 运行
./target/release/pajo
```

### 构建特定组件

```bash
# 只构建核心库
cargo build -p pajo-core

# 只构建主程序
cargo build -p pajo

# 只构建 Markdown 插件
cargo build -p pajo-markdown

# 运行测试
cargo test
```

### 使用方法

```bash
# 打开文件
pajo document.md

# 打开文件夹（多文件拼接）
pajo ./my-docs

# 审阅模式（显示批注）
pajo document.md --review
```

---

## 项目结构

```
pajo/
├── crates/
│   └── pajo-core/          # 核心库（第三方插件开发依赖）
│       ├── src/
│       │   ├── core/       # 核心类型（BlockId、PluginId 等）
│       │   ├── model/      # 数据模型（Document、Block、Inline）
│       │   ├── plugin/     # 插件接口（Plugin、Parser、BlockRenderer）
│       │   ├── registry/   # 注册表（RendererRegistry）
│       │   └── config/     # 配置管理
│       └── Cargo.toml
├── pajo/                   # 主应用程序（GUI）
│   ├── src/
│   │   ├── render/         # 渲染系统
│   │   │   └── builtin/    # 内置渲染器
│   │   ├── theme/          # 主题系统
│   │   └── app.rs          # 主应用逻辑
│   └── Cargo.toml
└── plugins/
    └── pajo-markdown/      # 内置 Markdown 解析插件
        └── src/
            └── lib.rs
```

---

## 架构概览

### 系统架构

```mermaid
flowchart TB
    subgraph Core["核心层 (pajo-core)"]
        Model[数据模型<br/>Document, Block, Inline]
        Plugin[插件接口<br/>Plugin, Parser, BlockRenderer]
        Registry[注册表<br/>RendererRegistry]
        Event[事件系统<br/>AppEvent, UserEvent]
    end
    
    subgraph App["应用层 (pajo)"]
        GUI[GUI 框架<br/>eframe + egui]
        Builtin[内置渲染器<br/>Heading, Paragraph, Code...]
        Theme[主题系统]
    end
    
    subgraph Plugins["插件层"]
        Markdown[Markdown 解析]
        Image[图片渲染]
        Outline[大纲面板]
        Search[全文搜索]
    end
    
    Core --> App
    App --> Plugins
    Plugins --> Core
```

### 核心设计原则

1. **一切皆块** — 文档内容的基本单元是 Block，垂直排列
2. **插件只与核心交互** — 核心是唯一协调者，插件之间不直接通信
3. **Document 唯一性** — 一个实例只有一个 Document
4. **来源追踪** — 每个 Block 可追溯到原始文件（SourceInfo）
5. **内置渲染器不可覆盖** — 插件只能为自定义块注册渲染器

### 插件动态加载

内置插件编译为动态库（`.dll`/`.so`/`.dylib`），与主程序一起打包分发：

- 主程序不通过 Cargo 依赖内置插件
- 运行时从 `plugins/` 目录动态加载
- 内置插件和第三方插件使用完全相同的加载机制
- 插件可以独立更新，无需重新编译主程序

---

## 核心概念

### Block（块）

文档内容的基本单元，每个块有：

- **BlockId**: 唯一标识符（UUID）
- **block_type_id**: 类型标识（如 `"heading"`, `"paragraph"`）
- **SourceInfo**: 来源信息（文件路径 + 行号范围）

**内置块类型**:

| 块类型 | 说明 | Content Trait |
|--------|------|---------------|
| `heading` | 标题 H1-H6 | TextContent |
| `paragraph` | 段落 | TextContent |
| `code` | 代码块 | RawContent |
| `quote` | 引用块 | ContainerContent |
| `list_item` | 列表项 | ContainerContent |
| `image` | 图片 | - |
| `table` | 表格 | - |
| `divider` | 分隔线 | - |
| `attachment` | 附件 | - |

### Inline（行内内容）

```rust
pub enum Inline {
    Text { content: String, format: TextFormat },
    Strong(Vec<Inline>),      // 粗体
    Emphasis(Vec<Inline>),    // 斜体
    Strikethrough(Vec<Inline>), // 删除线
    Code(String),             // 行内代码
    Link { text: String, target: String },
    Image { source: ImageSource, alt: String },
    Emoji(String),
    LineBreak,
    SoftBreak,
}
```

---

## 插件系统

### 四大接口

| 接口 | 用途 | 方法 |
|------|------|------|
| **Parser** | 解析文件为 Block 序列 | `parse()`, `supported_extensions()` |
| **BlockRenderer** | 渲染 Block 为视觉输出 | `render()`, `estimate_height()` |
| **ResourceHandler** | 处理资源（图片等） | `load()`, `mime_types()` |
| **EventHandler** | 响应用户交互事件 | `handle_event()` |

### 插件开发示例

```rust
use pajo_core::plugin::{Plugin, PluginApi, PluginError, PluginId};

pub struct MyPlugin;

impl Plugin<()> for MyPlugin {
    fn id(&self) -> &PluginId {
        // 返回插件唯一标识
    }
    
    fn name(&self) -> &str {
        "My Plugin"
    }
    
    fn version(&self) -> &str {
        "1.0.0"
    }
    
    fn initialize(&mut self, api: &mut PluginApi<()>) -> Result<(), PluginError> {
        // 注册解析器、渲染器等
        api.register_parser(Box::new(MyParser))?;
        api.register_renderer_factory(Box::new(MyRendererFactory))?;
        Ok(())
    }
    
    fn shutdown(&mut self) -> Result<(), PluginError> {
        Ok(())
    }
}

#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin<()>> {
    Box::new(MyPlugin)
}
```

### Cargo.toml 配置

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
pajo-core = { path = "../crates/pajo-core" }
```

---

## 路线图

### 已完成 ✅

- [x] 核心架构设计
- [x] Cargo Workspace 重构
- [x] 插件动态加载机制
- [x] Markdown 解析插件
- [x] 内置渲染器（Heading, Paragraph, Code, Quote, List, Image, Table, Divider, Attachment）
- [x] 主题系统（亮色/暗色）

### 进行中 ⏳

- [ ] 大纲面板插件
- [ ] 搜索功能
- [ ] 文件夹浏览
- [ ] 批注系统

### 计划中 📋

- [ ] 代码语法高亮
- [ ] 图片格式支持（PNG, JPEG, GIF, WebP, SVG）
- [ ] PDF 支持
- [ ] 插件 SDK 发布
- [ ] 第三方插件生态
- [ ] 云同步功能

---

## 相关文档

| 文档 | 说明 |
|------|------|
| [概念设计](docs/concept.md) | 产品定位与核心概念 |
| [架构概览](docs/architecture/overview.md) | 系统架构和设计原则 |
| [数据模型](docs/architecture/model.md) | Document、Block、SourceInfo |
| [插件系统](docs/architecture/plugin.md) | 四大接口详解 |
| [开发指南](docs/development.md) | 开发环境与最佳实践 |
| [术语表](docs/glossary.md) | 核心术语定义（中英文对照） |

---

## 许可证

MIT License - 详见 [LICENSE](LICENSE)

---

*Pajo - 让阅读成为一种享受*
