# Pajo

> **Pa**ge + **Jo**urney = 流畅的阅读体验
> 世界语 **Paĝo**
> 中文名 **一页书**

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Pajo 是一款专注于**快速阅读与批注**的文档阅读器。核心设计理念是**核心极简，能力外延**——核心只提供基础设施，所有业务功能通过插件实现。

![Screenshot](docs/assets/screenshot.png)

## 特性

- **极简专注** - 去除一切干扰，提供纯粹的阅读体验
- **极速响应** - 无论文件大小，瞬间打开即刻阅读
- **灵活布局** - 滚动浏览或翻页阅读，插件可扩展新布局方式
- **强大批注** - 批注与原文深度绑定，支持审阅模式
- **插件扩展** - 几乎所有功能都是插件，自由组合

## 快速开始

### 安装

```bash
# 从源码构建
git clone https://github.com/yourusername/pajo.git
cd pajo

# 构建整个 workspace
cargo build --release

# 运行
./target/release/pajo
```

### 构建特定 crate

```bash
# 只构建核心库
cargo build -p pajo-core

# 只构建主程序
cargo build -p pajo

# 只构建 Markdown 插件
cargo build -p pajo-markdown
```

### 使用

```bash
# 打开文件
pajo document.md

# 打开文件夹
pajo ./my-docs

# 审阅模式
pajo document.md --review

# 拖拽文件到窗口，或双击关联文件类型
```

## 项目结构

Pajo 使用 Cargo Workspace 组织代码：

```
pajo/
├── crates/
│   └── pajo-core/          # 核心库（第三方插件开发依赖）
├── pajo/                   # 主应用程序（GUI）
└── plugins/
    └── pajo-markdown/      # 内置 Markdown 解析插件
```

### Crate 说明

| Crate | 职责 | 依赖 |
|-------|------|------|
| `pajo-core` | 核心类型、数据模型、插件接口 | uuid, serde, thiserror |
| `pajo` | GUI 应用程序、渲染、主题 | pajo-core, eframe, egui |
| `pajo-markdown` | Markdown 解析插件 | pajo-core, pulldown-cmark |

## 架构

```mermaid
flowchart TB
    subgraph Core["核心层"]
        Window[窗口管理]
        Plugin[插件系统]
        Theme[主题系统]
        Layout[布局策略系统]
        Shared[共享能力引擎]
    end
    
    subgraph Plugins["插件层"]
        Markdown[Markdown]
        Image[图片]
        Outline[大纲]
        Search[搜索]
        Folder[文件夹]
        Annotation[批注]
        Pagination[翻页布局]
    end
    
    Core --> Plugins
```

- **核心层** - 窗口、插件系统、主题、布局管理、共享能力（搜索、资源发现、设置）
- **插件层** - Markdown 解析、图片渲染、大纲、搜索、文件夹浏览、批注、翻页布局

### 插件动态加载

内置插件编译为动态库（.dll/.so/.dylib），与主程序一起打包分发：

- 主程序不通过 Cargo 依赖内置插件
- 运行时从 `plugins/` 目录动态加载
- 内置插件和第三方插件使用完全相同的加载机制
- 插件可以独立更新，无需重新编译主程序

## 内置插件

| 插件 | 功能 | 状态 |
|------|------|------|
| Markdown | 解析 `.md` 文件 | ✅ |
| 图片格式 | 支持 PNG/JPEG/GIF/WebP/SVG | ✅ |
| 大纲 | 文档结构导航 | ✅ |
| 搜索 | 全文搜索 | ✅ |
| 文件夹浏览 | 多文件拼接阅读 | ✅ |
| 批注 | 批注与审阅模式 | ✅ |
| 翻页布局 | 翻页阅读，支持双栏 | ✅ |

## 插件开发

基于 `pajo-core` 开发插件：

```rust
use pajo_core::plugin::{Plugin, PluginApi, PluginError, PluginId};

pub struct MyPlugin;

impl Plugin<()> for MyPlugin {
    fn id(&self) -> &PluginId {
        // ...
    }
    
    fn name(&self) -> &str {
        "My Plugin"
    }
    
    fn version(&self) -> &str {
        "1.0.0"
    }
    
    fn initialize(&mut self, api: &mut PluginApi<()>) -> Result<(), PluginError> {
        // 注册解析器、渲染器等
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

在 `Cargo.toml` 中设置：

```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
pajo-core = "0.1"
```

详见 [开发指南](docs/development.md)

## 文档

- [概念设计](docs/concept.md) - 产品定位与核心概念
- [架构设计](docs/architecture/) - 系统架构与接口设计
- [开发指南](docs/development.md) - 开发环境与最佳实践

## 路线图

- [x] 核心架构设计
- [x] Cargo Workspace 重构
- [ ] MVP 实现（核心 + 7个内置插件）
- [ ] 插件 SDK 发布
- [ ] 第三方插件生态
- [ ] PDF/DOCX 支持
- [ ] 云同步功能

## 贡献

欢迎贡献！请阅读 [开发指南](docs/development.md) 了解如何参与。

## 许可证

MIT License - 详见 [LICENSE](LICENSE)

---

*Pajo - 让阅读成为一种享受*
