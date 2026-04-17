//! Pajo（一页书）- 专注于快速阅读与批注的文档阅读器
//!
//! ## 项目简介
//! Pajo 是一款使用纯 Rust 实现的文档阅读器，核心设计理念是"核心极简，能力外延"。
//! 核心只提供基础设施，所有业务功能通过插件实现。
//!
//! ## 架构设计
//! 项目采用分层架构，主要包含以下模块：
//!
//! ### core 模块
//! 应用程序核心，包含：
//! - [`PajoApp`]: 主应用程序结构体，实现 eframe::App trait
//!
//! ### model 模块
//! 数据模型层，定义文档的数据结构：
//! - [`Document`]: 文档模型，包含标题和内容块
//! - [`Block`]: 块级元素（标题、段落、列表、代码块等）
//! - [`InlineContent`]: 行内内容，支持富文本格式
//!
//! ### theme 模块
//! 主题系统，提供：
//! - [`Theme`]: 主题定义（颜色、字体、间距等）
//! - [`ThemeManager`]: 主题管理器，支持主题切换
//!
//! ### render 模块
//! 渲染层，负责将数据模型渲染到 UI：
//! - [`Canvas`]: 渲染画布抽象
//!
//! ## 使用示例
//! ```no_run
//! // 在 main.rs 中使用
//! use eframe::egui;
//!
//! let options = eframe::NativeOptions::default();
//! eframe::run_native(
//!     "Pajo",
//!     options,
//!     Box::new(|cc| Ok(Box::new(pajo::PajoApp::new(cc)))),
//! ).unwrap();
//! ```
//!
//! ## 设计原则
//! 1. **极简专注**: 去除一切干扰，提供纯粹的阅读体验
//! 2. **极速响应**: 无论文件大小，瞬间打开即刻阅读
//! 3. **灵活扩展**: 几乎所有功能通过插件实现，核心保持极简
//! 4. **批注绑定**: 批注与原文深度绑定，支持灵活管理

// 模块声明
pub mod core;
pub mod model;
pub mod render;
pub mod theme;

// 公开导出主要类型，简化外部使用
// 使用者可以通过 pajo::PajoApp 直接访问，而不需要 pajo::core::app::PajoApp
pub use core::app::PajoApp;
pub use model::document::Document;
pub use theme::manager::ThemeManager;
