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
//! - [`BlockId`]: 块唯一标识符
//! - [`DocumentId`]: 文档唯一标识符
//! - [`PluginId`]: 插件标识符
//!
//! ### model 模块
//! 数据模型层，定义文档的数据结构：
//! - [`Document`]: 文档模型，包含标题和内容块
//! - [`Block`]: 块级元素（标题、段落、列表、代码块等）
//! - [`Inline`]: 行内内容，支持富文本格式
//! - [`Span`]: 行内片段（文本、强调、粗体、代码、链接等）
//!
//! ### plugin 模块
//! 插件系统，提供：
//! - [`Plugin`]: 插件 trait，所有插件必须实现
//! - [`PluginSystem`]: 插件系统，管理插件生命周期
//! - [`PluginApi`]: 插件 API，提供注册能力
//! - [`Parser`]: 解析器 trait，用于解析特定格式的文件
//! - [`BlockRenderer`]: 块渲染器 trait，用于渲染自定义块
//! - [`ResourceHandler`]: 资源处理器 trait，用于加载资源
//!
//! ### registry 模块
//! 注册表系统，提供：
//! - [`ParserRegistry`]: 解析器注册表
//! - [`RendererRegistry`]: 渲染器注册表
//! - [`ResourceHandlerRegistry`]: 资源处理器注册表
//!
//! ### theme 模块
//! 主题系统，提供：
//! - [`Theme`]: 主题定义（颜色、字体、间距等）
//! - [`ThemeManager`]: 主题管理器，支持主题切换
//!
//! ### render 模块
//! 渲染层，负责将数据模型渲染到 UI：
//! - [`Canvas`]: 渲染画布抽象
//! - [`BuiltinRenderers`]: 内置渲染器集合
//!
//! ### event 模块
//! 事件系统，提供：
//! - [`EventDispatcher`]: 事件分发器
//! - [`EventHandler`]: 事件处理器 trait
//! - [`UserEvent`]: 用户交互事件
//! - [`AppEvent`]: 应用事件
//!
//! ## 使用示例
//! ```no_run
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

pub mod core;
pub mod event;
pub mod model;
pub mod plugin;
pub mod registry;
pub mod render;
pub mod theme;

pub use core::app::PajoApp;
pub use core::{BlockId, DocumentId, PluginId};
pub use event::{AppEvent, EventDispatcher, EventHandler, UserEvent};
pub use model::document::Document;
pub use plugin::{Plugin, PluginApi, PluginSystem};
pub use registry::{ParserRegistry, RendererRegistry, ResourceHandlerRegistry};
pub use theme::manager::ThemeManager;
