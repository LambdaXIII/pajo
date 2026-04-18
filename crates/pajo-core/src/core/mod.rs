//! 核心模块
//!
//! 本模块包含 Pajo 核心系统的类型定义：
//! - 核心类型定义（BlockId、DocumentId、PluginId、错误类型）
//!
//! # 主要组件
//! - [`BlockId`]: 块唯一标识符
//! - [`DocumentId`]: 文档唯一标识符
//! - [`PluginId`]: 插件标识符

pub mod types;

pub use types::{
    BlockId, DocumentId, ParseError, PluginError, PluginId, RegisterError, ResourceError,
    ThemeError,
};
