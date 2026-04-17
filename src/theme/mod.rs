//! 主题系统模块
//!
//! 本模块提供应用程序的主题管理功能，支持亮色和暗色主题。
//!
//! # 架构设计
//! ```text
//! ThemeManager（主题管理器）
//!   ├── current_theme: Arc<Theme>（当前主题）
//!   ├── light_theme: Arc<Theme>（亮色主题）
//!   └── dark_theme: Arc<Theme>（暗色主题）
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
//! ```

pub mod manager;
pub mod theme;

pub use manager::ThemeManager;
pub use theme::Theme;
