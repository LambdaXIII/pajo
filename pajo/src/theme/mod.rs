//! 主题系统模块
//!
//! 本模块提供应用程序的主题管理功能，支持亮色和暗色主题。
//!
//! # 架构设计
//! ```text
//! ThemeManager（主题管理器）
//!   ├── current_theme: Arc<Theme>（当前主题）
//!   ├── light_theme: Arc<Theme>（亮色主题）
//!   ├── dark_theme: Arc<Theme>（暗色主题）
//!   └── themes: HashMap<String, Theme>（注册的自定义主题）
//!
//! Theme（主题）
//!   ├── id: String（主题标识）
//!   ├── name: String（主题名称）
//!   ├── is_dark: bool（是否暗色）
//!   ├── colors: ColorScheme（颜色方案）
//!   ├── typography: Typography（排版设置）
//!   └── spacing: Spacing（间距设置）
//! ```
//!
//! # 使用示例
//! ```
//! use pajo::theme::ThemeManager;
//!
//! let mut manager = ThemeManager::new();
//!
//! // 切换主题
//! manager.toggle_theme();
//!
//! // 获取当前主题
//! let theme = manager.current_theme();
//!
//! // 检查是否为暗色主题
//! if manager.is_dark() {
//!     // 暗色主题特定逻辑
//! }
//!
//! // 按名称切换主题
//! manager.switch("dark").unwrap();
//!
//! // 注册自定义主题
//! let custom_theme = pajo::theme::Theme::light();
//! manager.register(custom_theme);
//! ```

pub mod manager;
pub mod theme;

// 导出核心类型
pub use manager::ThemeManager;
pub use theme::{ColorScheme, FontScheme, Spacing, SpacingScheme, Theme, Typography};

// 导出错误类型（从 pajo_core 重新导出）
pub use pajo_core::ThemeError;
