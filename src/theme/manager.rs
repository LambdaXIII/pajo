//! 主题管理器
//!
//! 本模块定义了 [`ThemeManager`] 结构体，负责管理应用程序的主题状态。
//!
//! # 设计架构
//! ```text
//! ThemeManager
//!   ├── current_theme: Arc<Theme>  ──→ 当前激活的主题
//!   ├── light_theme: Arc<Theme>    ──→ 亮色主题实例（预创建）
//!   ├── dark_theme: Arc<Theme>     ──→ 暗色主题实例（预创建）
//!   └── themes: HashMap<String, Theme> ──→ 注册的自定义主题
//! ```
//!
//! # 设计说明
//! - 使用 `Arc` 共享主题实例，避免重复创建
//! - 亮色和暗色主题在初始化时创建，切换时只需切换引用
//! - 支持注册自定义主题，通过名称切换
//! - 这种设计使得主题切换非常高效（O(1) 时间复杂度）

use std::collections::HashMap;
use std::sync::Arc;

use crate::core::ThemeError;

use super::theme::Theme;

/// 主题管理器
///
/// 负责管理应用程序的主题状态，支持亮色/暗色主题切换和自定义主题注册。
///
/// # 设计说明
/// - 使用 `Arc<Theme>` 共享主题数据，避免复制
/// - 亮色和暗色主题在创建时初始化，切换时只切换引用
/// - 提供 `is_dark()` 方法便于判断当前主题类型
/// - 支持通过 `register()` 注册自定义主题
/// - 支持通过 `switch()` 按名称切换主题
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
///
/// // 按名称切换主题
/// manager.switch("dark").unwrap();
/// ```
pub struct ThemeManager {
    /// 当前激活的主题
    current_theme: Arc<Theme>,
    /// 亮色主题实例（预创建，共享）
    light_theme: Arc<Theme>,
    /// 暗色主题实例（预创建，共享）
    dark_theme: Arc<Theme>,
    /// 注册的自定义主题（按名称索引）
    themes: HashMap<String, Theme>,
}

impl ThemeManager {
    /// 创建新的主题管理器
    ///
    /// # 初始化流程
    /// 1. 创建亮色主题实例
    /// 2. 创建暗色主题实例
    /// 3. 设置默认主题为亮色
    /// 4. 注册内置主题到主题列表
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

        // 注册内置主题
        let mut themes = HashMap::new();
        themes.insert("light".to_string(), Theme::light());
        themes.insert("dark".to_string(), Theme::dark());

        Self {
            // 默认使用亮色主题
            current_theme: Arc::clone(&light_theme),
            light_theme,
            dark_theme,
            themes,
        }
    }

    /// 获取当前主题
    ///
    /// # 返回值
    /// 当前激活的主题的引用
    ///
    /// # 使用示例
    /// ```
    /// use pajo::ThemeManager;
    ///
    /// let manager = ThemeManager::new();
    /// let theme = manager.current_theme();
    ///
    /// // 使用主题颜色渲染
    /// let color = theme.colors.text_primary;
    /// ```
    pub fn current_theme(&self) -> &Theme {
        &self.current_theme
    }

    /// 获取当前主题（架构兼容别名）
    ///
    /// 这是 `current_theme()` 的别名，为保持与架构文档一致而提供。
    ///
    /// # 返回值
    /// 当前激活的主题的引用
    pub fn current(&self) -> &Theme {
        self.current_theme()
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

    /// 按名称切换主题
    ///
    /// 根据主题名称切换到指定主题。
    ///
    /// # 参数
    /// - `name`: 主题名称（如 "light", "dark" 或注册的自定义主题名称）
    ///
    /// # 返回值
    /// - `Ok(())`: 切换成功
    /// - `Err(ThemeError::NotFound)`: 主题未找到
    ///
    /// # 使用示例
    /// ```
    /// use pajo::ThemeManager;
    ///
    /// let mut manager = ThemeManager::new();
    /// manager.switch("dark").unwrap();
    /// assert!(manager.is_dark());
    /// ```
    ///
    /// # 性能
    /// 时间复杂度 O(1)（哈希表查找）。
    pub fn switch(&mut self, name: &str) -> Result<(), ThemeError> {
        // 检查是否为内置主题
        match name {
            "light" => {
                self.current_theme = Arc::clone(&self.light_theme);
                return Ok(());
            }
            "dark" => {
                self.current_theme = Arc::clone(&self.dark_theme);
                return Ok(());
            }
            _ => {}
        }

        // 查找自定义主题
        if let Some(theme) = self.themes.get(name) {
            self.current_theme = Arc::new(theme.clone());
            Ok(())
        } else {
            Err(ThemeError::NotFound(name.to_string()))
        }
    }

    /// 注册自定义主题
    ///
    /// 将自定义主题添加到主题列表中，之后可以通过 `switch()` 切换。
    ///
    /// # 参数
    /// - `theme`: 要注册的主题实例
    ///
    /// # 使用示例
    /// ```
    /// use pajo::ThemeManager;
    /// use pajo::theme::Theme;
    ///
    /// let mut manager = ThemeManager::new();
    /// let custom_theme = Theme::light(); // 实际使用时创建自定义主题
    /// manager.register(custom_theme);
    /// ```
    ///
    /// # 注意
    /// 如果主题名称已存在，将覆盖原有主题。
    pub fn register(&mut self, theme: Theme) {
        self.themes.insert(theme.id.clone(), theme);
    }

    /// 获取所有可用主题名称
    ///
    /// # 返回值
    /// 已注册主题名称的列表
    ///
    /// # 使用场景
    /// - UI 显示主题选择列表
    pub fn available_themes(&self) -> Vec<&str> {
        self.themes.keys().map(|s| s.as_str()).collect()
    }

    /// 检查主题是否存在
    ///
    /// # 参数
    /// - `name`: 主题名称
    ///
    /// # 返回值
    /// - `true`: 主题存在
    /// - `false`: 主题不存在
    pub fn has_theme(&self, name: &str) -> bool {
        self.themes.contains_key(name)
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

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试主题管理器创建
    #[test]
    fn test_manager_creation() {
        let manager = ThemeManager::new();
        
        // 默认应为亮色主题
        assert!(!manager.is_dark());
        assert_eq!(manager.current_theme().id, "light");
    }

    /// 测试主题切换
    #[test]
    fn test_toggle_theme() {
        let mut manager = ThemeManager::new();
        
        // 初始为亮色
        assert!(!manager.is_dark());
        
        // 切换到暗色
        manager.toggle_theme();
        assert!(manager.is_dark());
        
        // 切换回亮色
        manager.toggle_theme();
        assert!(!manager.is_dark());
    }

    /// 测试设置暗色主题
    #[test]
    fn test_set_dark() {
        let mut manager = ThemeManager::new();
        
        manager.set_dark(true);
        assert!(manager.is_dark());
        
        manager.set_dark(false);
        assert!(!manager.is_dark());
    }

    /// 测试按名称切换主题
    #[test]
    fn test_switch_theme() {
        let mut manager = ThemeManager::new();
        
        // 切换到暗色主题
        let result = manager.switch("dark");
        assert!(result.is_ok());
        assert!(manager.is_dark());
        
        // 切换到亮色主题
        let result = manager.switch("light");
        assert!(result.is_ok());
        assert!(!manager.is_dark());
        
        // 切换到不存在的主题
        let result = manager.switch("nonexistent");
        assert!(result.is_err());
    }

    /// 测试注册自定义主题
    #[test]
    fn test_register_theme() {
        let mut manager = ThemeManager::new();
        
        // 创建自定义主题
        let mut custom = Theme::light();
        custom.id = "custom".to_string();
        custom.name = "自定义主题".to_string();
        
        // 注册主题
        manager.register(custom);
        
        // 验证主题已注册
        assert!(manager.has_theme("custom"));
        
        // 切换到自定义主题
        let result = manager.switch("custom");
        assert!(result.is_ok());
    }

    /// 测试获取可用主题列表
    #[test]
    fn test_available_themes() {
        let manager = ThemeManager::new();
        let themes = manager.available_themes();
        
        // 应至少包含 light 和 dark
        assert!(themes.contains(&"light"));
        assert!(themes.contains(&"dark"));
    }

    /// 测试 current() 别名
    #[test]
    fn test_current_alias() {
        let manager = ThemeManager::new();
        
        // current() 应返回与 current_theme() 相同的结果
        assert_eq!(manager.current().id, manager.current_theme().id);
    }

    /// 测试 Default trait
    #[test]
    fn test_default() {
        let manager = ThemeManager::default();
        assert!(!manager.is_dark());
    }
}
