//! 应用事件定义
//!
//! 本模块定义了应用级别的事件类型 AppEvent。
//!
//! # 设计说明
//! AppEvent 用于表示应用程序级别的事件，如文档打开/关闭、主题变化、插件加载等。
//! 这些事件通常由核心系统或插件系统触发，用于通知应用程序状态的变化。

use std::fmt;
use std::path::PathBuf;

use crate::core::PluginId;

/// 应用事件
///
/// 表示应用程序级别的事件，用于通知应用程序状态的变化。
///
/// # 事件类型
/// - `DocumentOpened`: 文档已打开
/// - `DocumentClosed`: 文档已关闭
/// - `ThemeChanged`: 主题已切换
/// - `PluginLoaded`: 插件已加载
/// - `PluginUnloaded`: 插件已卸载
///
/// # 示例
/// ```
/// use pajo_core::event::AppEvent;
/// use std::path::PathBuf;
///
/// let event = AppEvent::DocumentOpened {
///     path: PathBuf::from("/path/to/document.md"),
/// };
/// ```
#[derive(Clone, Debug)]
pub enum AppEvent {
    /// 文档已打开
    ///
    /// # 字段
    /// - `path`: 文档路径
    DocumentOpened {
        /// 文档路径
        path: PathBuf,
    },

    /// 文档已关闭
    ///
    /// # 字段
    /// - `path`: 文档路径
    DocumentClosed {
        /// 文档路径
        path: PathBuf,
    },

    /// 主题已切换
    ///
    /// # 字段
    /// - `theme`: 新主题的标识符
    ThemeChanged {
        /// 新主题的标识符（如 "light", "dark"）
        theme: String,
    },

    /// 插件已加载
    ///
    /// # 字段
    /// - `plugin_id`: 已加载插件的标识符
    PluginLoaded {
        /// 已加载插件的标识符
        plugin_id: PluginId,
    },

    /// 插件已卸载
    ///
    /// # 字段
    /// - `plugin_id`: 已卸载插件的标识符
    PluginUnloaded {
        /// 已卸载插件的标识符
        plugin_id: PluginId,
    },
}

impl fmt::Display for AppEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppEvent::DocumentOpened { path } => {
                write!(f, "DocumentOpened({})", path.display())
            }
            AppEvent::DocumentClosed { path } => {
                write!(f, "DocumentClosed({})", path.display())
            }
            AppEvent::ThemeChanged { theme } => {
                write!(f, "ThemeChanged({})", theme)
            }
            AppEvent::PluginLoaded { plugin_id } => {
                write!(f, "PluginLoaded({})", plugin_id)
            }
            AppEvent::PluginUnloaded { plugin_id } => {
                write!(f, "PluginUnloaded({})", plugin_id)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_event_document_opened() {
        let event = AppEvent::DocumentOpened {
            path: PathBuf::from("/test/document.md"),
        };
        let display = format!("{}", event);
        assert!(display.contains("DocumentOpened"));
        assert!(display.contains("document.md"));
    }

    #[test]
    fn test_app_event_theme_changed() {
        let event = AppEvent::ThemeChanged {
            theme: "dark".to_string(),
        };
        let display = format!("{}", event);
        assert_eq!(display, "ThemeChanged(dark)");
    }

    #[test]
    fn test_app_event_plugin_loaded() {
        let plugin_id = PluginId::new("markdown");
        let event = AppEvent::PluginLoaded {
            plugin_id: plugin_id.clone(),
        };
        let display = format!("{}", event);
        assert!(display.contains("PluginLoaded"));
        assert!(display.contains("markdown"));
    }

    #[test]
    fn test_app_event_clone() {
        let event1 = AppEvent::ThemeChanged {
            theme: "light".to_string(),
        };
        let event2 = event1.clone();
        assert_eq!(format!("{}", event1), format!("{}", event2));
    }
}
