//! Pajo Core - Pajo 文档阅读器的核心库
//!
//! 本 crate 提供 Pajo 的核心类型、数据模型和插件接口，
//! 供主应用程序和第三方插件开发使用。
//!
//! ## 设计理念
//! **核心极简，能力外延** —— 核心只提供基础设施，所有业务功能通过插件实现。
//!
//! ## 模块说明
//!
//! ### core 模块
//! 核心类型定义：
//! - [`BlockId`]: 块唯一标识符
//! - [`DocumentId`]: 文档唯一标识符
//! - [`PluginId`]: 插件标识符
//! - 各种错误类型
//!
//! ### model 模块
//! 数据模型层，定义文档的数据结构：
//! - [`Document`]: 文档模型，包含标题和内容块
//! - [`Block`]: 块级元素（标题、段落、列表、代码块等）
//! - [`Inline`]: 行内内容枚举，支持富文本格式（文本、粗体、斜体、代码、链接、图片、表情、换行）
//!
//! ### plugin 模块
//! 插件系统接口：
//! - [`Plugin`]: 插件 trait，所有插件必须实现
//! - [`PluginSystem`]: 插件系统，管理插件生命周期
//! - [`PluginApi`]: 插件 API，提供注册能力
//! - [`Parser`]: 解析器 trait，用于解析特定格式的文件
//! - [`BlockRenderer`]: 块渲染器 trait，用于渲染自定义块
//! - [`ResourceHandler`]: 资源处理器 trait，用于加载资源
//!
//! ### registry 模块
//! 注册表系统：
//! - [`ParserRegistry`]: 解析器注册表
//! - [`RendererRegistry`]: 渲染器注册表
//! - [`ResourceHandlerRegistry`]: 资源处理器注册表
//! - [`FileFormatRegistry`]: 文件格式注册表
//!
//! ### event 模块
//! 事件系统：
//! - [`EventDispatcher`]: 事件分发器
//! - [`EventHandler`]: 事件处理器 trait
//! - [`UserEvent`]: 用户交互事件
//! - [`AppEvent`]: 应用事件
//!
//! ## 使用示例
//!
//! ### 开发插件
//! ```no_run
//! use pajo_core::{Plugin, PluginApi, PluginError, PluginId};
//!
//! struct MyPlugin;
//!
//! impl Plugin for MyPlugin {
//!     fn id(&self) -> &PluginId {
//!         // ...
//! #       todo!()
//!     }
//!
//!     fn name(&self) -> &str {
//!         "My Plugin"
//!     }
//!
//!     fn version(&self) -> &str {
//!         "1.0.0"
//!     }
//!
//!     fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
//!         // 注册解析器、渲染器等
//!         Ok(())
//!     }
//!
//!     fn shutdown(&mut self) -> Result<(), PluginError> {
//!         Ok(())
//!     }
//! }
//! ```

pub mod config;
pub mod core;
pub mod event;
pub mod model;
pub mod plugin;
pub mod registry;

// 核心类型导出
pub use config::{Config, ConfigError, PluginsConfig};
pub use core::{
    BlockId, DocumentId, ParseError, PluginError, PluginId, RegisterError, ResourceError,
    ThemeError,
};

// 数据模型导出
pub use model::{
    CodeBlock, ColumnAlignment, ContainerContent, Document, HeadingBlock, ImageBlock,
    ImageSource, Inline, LinkTarget, ListBlock, ListItemBlock, ListItemMarker, ParagraphBlock,
    QuoteBlock, RawContent, Source, SourceInfo, SubDocument, TableCell, TableBlock, TextContent,
    TextFormat, ThematicBreakBlock,
};

// 插件系统导出
pub use plugin::{
    is_builtin_block_type, BlockRenderer, BlockRendererFactory, FileFormatSpec, GlobalPluginRegistry,
    Parser, Plugin, PluginApi, PluginManifest, PluginMeta, PluginRegistry, PluginScanner, PluginSystem,
    Rect, RenderContext, ResourceHandler, Theme, BUILTIN_BLOCK_TYPES,
};

// 插件注册宏已通过 #[macro_export] 自动导出到根目录

// 注册表导出
pub use registry::{FileFormat, FileFormatRegistry, ParserRegistry, RendererRegistry, ResourceHandlerRegistry};

// 事件系统导出
pub use event::{AppEvent, EventContext, EventDispatcher, EventHandler, EventType, UserEvent};