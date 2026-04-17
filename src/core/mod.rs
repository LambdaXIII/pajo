//! 核心模块
//!
//! 本模块包含应用程序的核心逻辑，主要负责：
//! - 核心类型定义（BlockId、DocumentId、PluginId、错误类型）
//! - 应用程序生命周期管理
//! - UI 布局和交互
//! - 字体系统初始化
//!
//! # 主要组件
//! - [`PajoApp`]: 主应用程序结构体，实现 eframe::App trait
//! - [`BlockId`]: 块唯一标识符
//! - [`DocumentId`]: 文档唯一标识符
//! - [`PluginId`]: 插件标识符

pub mod app;
pub mod types;

pub use app::PajoApp;
pub use types::{
    BlockId, DocumentId, ParseError, PluginError, PluginId, RegisterError, ResourceError, ThemeError,
};
