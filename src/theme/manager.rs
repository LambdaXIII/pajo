//! 主题管理器
//!
//! 本模块定义了 [`ThemeManager`] 结构体，负责管理应用程序的主题状态。
//!
//! # 设计架构
//! ```text
//! ThemeManager
//!   ├── current_theme: Arc<Theme>  ──→ 当前激活的主题
//!   ├── light_theme: Arc<Theme>    ──→ 亮色主题实例（预创建）
//!   └── dark_theme: Arc<Theme>     ──→ 暗色主题实例（预创建）
//! ```
//!
//! # 设计说明
//! - 使用 `Arc` 共享主题实例，避免重复创建
//! - 亮色和暗色主题在初始化时创建，切换时只需切换引用
//! - 这种设计使得主题切换非常高效（O(1) 时间复杂度）

use std::sync::Arc;

use super::theme::Theme;

/// 主题管理器
///
/// 负责管理应用程序的主题状态，支持亮色/暗色主题切换。
///
/// # 设计说明
/// - 使用 `Arc<Theme>` 共享主题数据，避免复制
/// - 亮色和暗色主题在创建时初始化，切换时只切换引用
/// - 提供 `is_dark()` 方法便于判断当前主题类型
///
/// # 线程安全
/// 使用 `Arc` 实现线程安全的主题共享。
/// 由于 `Theme` 是不可变的，多个线程可以安全地读取主题数据。
///
/// # 示例
/// ```
/// use pajo::theme::ThemeManager;
///
/// let mut manager = ThemeManager::new();
///
/// // 切换主题
/// manager.toggle_theme();
///
/// // 获取当前主题
/// let theme = manager.current_theme();
///
/// // 设置为暗色主题
/// manager.set_dark(true);
/// ```
pub struct ThemeManager {
    /// 当前激活的主题
    current_theme: Arc<Theme>,
    /// 亮色主题实例（预创建，共享）
    light_theme: Arc<Theme>,
    /// 暗色主题实例（预创建，共享）
    dark_theme: Arc<Theme>,
}

impl ThemeManager {
    /// 创建新的主题管理器
    ///
    /// # 初始化流程
    /// 1. 创建亮色主题实例
    /// 2. 创建暗色主题实例
    /// 3. 设置默认主题为亮色
    ///
    /// # 返回值
    /// 初始化完成的主题管理器实例
    ///
    /// # 性能考虑
    /// 主题实例在创建时初始化，之后的切换操作只是引用切换，
    /// 非常高效。如果未来支持自定义主题，可以在此处加载用户主题。
    pub fn new() -> Self {
        // 预创建亮色主题
        let light_theme = Arc::new(Theme::light());
        // 预创建暗色主题
        let dark_theme = Arc::new(Theme::dark());

        Self {
            // 默认使用亮色主题
            current_theme: Arc::clone(&light_theme),
            light_theme,
            dark_theme,
        }
    }

    /// 获取当前主题
    ///
    /// # 返回值
    /// 当前激活的主题的引用
    ///
    /// # 使用示例
    /// ```
    /// let manager = ThemeManager::new();
    /// let theme = manager.current_theme();
    ///
    /// // 使用主题颜色渲染
    /// let color = theme.colors.text_primary;
    /// ```
    pub fn current_theme(&self) -> &Theme {
        &self.current_theme
    }

    /// 切换主题
    ///
    /// 在亮色和暗色主题之间切换。
    ///
    /// # 切换逻辑
    /// - 当前为亮色 → 切换到暗色
    /// - 当前为暗色 → 切换到亮色
    ///
    /// # 性能
    /// 时间复杂度 O(1)，只涉及引用切换。
    pub fn toggle_theme(&mut self) {
        if self.current_theme.is_dark {
            // 当前为暗色，切换到亮色
            self.current_theme = Arc::clone(&self.light_theme);
        } else {
            // 当前为亮色，切换到暗色
            self.current_theme = Arc::clone(&self.dark_theme);
        }
    }

    /// 设置主题类型
    ///
    /// 直接设置为主题类型，而非切换。
    ///
    /// # 参数
    /// - `dark`: true 表示暗色主题，false 表示亮色主题
    ///
    /// # 使用场景
    /// - 根据系统主题设置应用主题
    /// - 从配置文件恢复主题设置
    /// - UI 控件直接选择主题
    pub fn set_dark(&mut self, dark: bool) {
        if dark {
            self.current_theme = Arc::clone(&self.dark_theme);
        } else {
            self.current_theme = Arc::clone(&self.light_theme);
        }
    }

    /// 检查当前是否为暗色主题
    ///
    /// # 返回值
    /// - `true`: 当前为暗色主题
    /// - `false`: 当前为亮色主题
    ///
    /// # 使用场景
    /// - 根据主题类型选择不同的图标或样式
    /// - UI 显示当前主题状态
    pub fn is_dark(&self) -> bool {
        self.current_theme.is_dark
    }
}

/// 实现 Default trait
///
/// 提供与 `new()` 相同的默认初始化行为。
impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}
