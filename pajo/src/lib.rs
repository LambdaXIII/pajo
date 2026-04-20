//! Pajo - 专注于快速阅读与批注的文档阅读器
//!
//! 这是 Pajo 的主应用程序 crate，提供 GUI 界面和文档渲染功能。
//!
//! ## 模块说明
//!
//! ### app 模块
//! 应用程序主入口：
//! - [`PajoApp`]: 应用程序主结构体
//!
//! ### render 模块
//! 渲染层，负责将数据模型渲染到 UI：
//! - [`Canvas`]: 渲染画布抽象
//! - [`BuiltinRenderers`]: 内置渲染器集合
//!
//! ### theme 模块
//! 主题系统，提供：
//! - [`Theme`]: 主题定义（颜色、字体、间距等）
//! - [`ThemeManager`]: 主题管理器，支持主题切换

pub mod app;
pub mod render;
pub mod theme;
pub mod ui;

// 应用程序导出
pub use app::PajoApp;

// 渲染系统导出
pub use render::{
    builtin::BuiltinRenderers,
    Canvas,
};

// 主题系统导出
pub use theme::{
    manager::ThemeManager,
    theme::{Theme, ColorScheme, FontScheme, SpacingScheme},
};
