//! 插件 trait 定义
//!
//! 本模块定义了插件的核心接口 Plugin。
//!
//! # 设计说明
//! Plugin 是所有插件必须实现的 trait，定义了插件的生命周期方法。
//! 每个插件都有唯一的 ID、名称和版本，以及初始化和卸载方法。

use crate::core::{PluginError, PluginId};

use super::PluginApi;

/// 插件 trait
///
/// 所有插件必须实现此 trait，定义了插件的生命周期方法。
///
/// # 线程安全
/// Plugin 必须实现 Send 和 Sync，以支持多线程环境。
///
/// # 设计说明
/// - `id`: 插件唯一标识
/// - `name`: 插件名称（用于显示）
/// - `version`: 插件版本
/// - `initialize`: 初始化插件，注册解析器、渲染器等
/// - `shutdown`: 卸载插件，清理资源
///
/// # 生命周期
/// ```text
/// 加载 -> initialize() -> 运行 -> shutdown() -> 卸载
/// ```
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::{Plugin, PluginApi};
/// use pajo_core::core::{PluginId, PluginError};
///
/// struct MyPlugin {
///     id: PluginId,
/// }
///
/// impl MyPlugin {
///     fn new() -> Self {
///         Self {
///             id: PluginId::new("my-plugin"),
///         }
///     }
/// }
///
/// impl Plugin for MyPlugin {
///     fn id(&self) -> &PluginId {
///         &self.id
///     }
///
///     fn name(&self) -> &str {
///         "My Plugin"
///     }
///
///     fn version(&self) -> &str {
///         "1.0.0"
///     }
///
///     fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
///         // 注册解析器、渲染器等
///         Ok(())
///     }
///
///     fn shutdown(&mut self) -> Result<(), PluginError> {
///         // 清理资源
///         Ok(())
///     }
/// }
/// ```
pub trait Plugin: Send + Sync {
    /// 返回插件唯一标识
    ///
    /// # 返回值
    /// 返回插件的唯一标识符。
    ///
    /// # 设计说明
    /// - 插件 ID 应该是唯一的，建议使用反向域名格式，如 `com.example.my-plugin`
    /// - 插件 ID 用于标识插件，在注册表中查找插件
    fn id(&self) -> &PluginId;

    /// 返回插件名称
    ///
    /// # 返回值
    /// 返回插件的显示名称。
    ///
    /// # 设计说明
    /// - 插件名称用于显示给用户
    /// - 应该是简短、有意义的名称
    fn name(&self) -> &str;

    /// 返回插件版本
    ///
    /// # 返回值
    /// 返回插件的版本号字符串。
    ///
    /// # 设计说明
    /// - 建议使用语义化版本号，如 `1.0.0`
    /// - 版本号用于兼容性检查
    fn version(&self) -> &str;

    /// 初始化插件
    ///
    /// # 参数
    /// - `api`: 插件 API，用于注册解析器、渲染器、资源处理器等
    ///
    /// # 返回值
    /// 初始化成功返回 Ok(())，失败返回 PluginError。
    ///
    /// # 设计说明
    /// - 此方法在插件加载后调用
    /// - 插件应该在此方法中注册所有需要的能力（解析器、渲染器等）
    /// - 如果初始化失败，插件系统会自动卸载插件
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::{Plugin, PluginApi};
    /// use pajo_core::core::{PluginId, PluginError};
    ///
    /// struct MyPlugin { id: PluginId }
    ///
    /// impl Plugin for MyPlugin {
    ///     fn id(&self) -> &PluginId { &self.id }
    ///     fn name(&self) -> &str { "My Plugin" }
    ///     fn version(&self) -> &str { "1.0.0" }
    ///
    ///     fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
    ///         // 注册解析器
    ///         // api.register_parser(Box::new(MyParser));
    ///
    ///         // 注册渲染器
    ///         // api.register_renderer("my_custom_block", Box::new(MyRenderer))?;
    ///
    ///         // 订阅事件
    ///         // api.subscribe(EventType::BlockClick, Box::new(MyHandler));
    ///
    ///         Ok(())
    ///     }
    ///
    ///     fn shutdown(&mut self) -> Result<(), PluginError> {
    ///         Ok(())
    ///     }
    /// }
    /// ```
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError>;

    /// 卸载插件
    ///
    /// # 返回值
    /// 卸载成功返回 Ok(())，失败返回 PluginError。
    ///
    /// # 设计说明
    /// - 此方法在插件卸载前调用
    /// - 插件应该在此方法中清理所有资源
    /// - 插件系统会自动取消注册所有已注册的能力
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::{Plugin, PluginApi};
    /// use pajo_core::core::{PluginId, PluginError};
    ///
    /// struct MyPlugin { id: PluginId }
    ///
    /// impl Plugin for MyPlugin {
    ///     fn id(&self) -> &PluginId { &self.id }
    ///     fn name(&self) -> &str { "My Plugin" }
    ///     fn version(&self) -> &str { "1.0.0" }
    ///
    ///     fn initialize(&mut self, _api: &mut PluginApi) -> Result<(), PluginError> {
    ///         Ok(())
    ///     }
    ///
    ///     fn shutdown(&mut self) -> Result<(), PluginError> {
    ///         // 清理资源
    ///         // self.cache.clear();
    ///         Ok(())
    ///     }
    /// }
    /// ```
    fn shutdown(&mut self) -> Result<(), PluginError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试插件
    struct TestPlugin {
        id: PluginId,
        initialized: bool,
        shutdown: bool,
    }

    impl TestPlugin {
        fn new() -> Self {
            Self {
                id: PluginId::new("test-plugin"),
                initialized: false,
                shutdown: false,
            }
        }
    }

    impl Plugin for TestPlugin {
        fn id(&self) -> &PluginId {
            &self.id
        }

        fn name(&self) -> &str {
            "Test Plugin"
        }

        fn version(&self) -> &str {
            "1.0.0"
        }

        fn initialize(&mut self, _api: &mut PluginApi) -> Result<(), PluginError> {
            self.initialized = true;
            Ok(())
        }

        fn shutdown(&mut self) -> Result<(), PluginError> {
            self.shutdown = true;
            Ok(())
        }
    }

    #[test]
    fn test_plugin_id() {
        let plugin = TestPlugin::new();
        assert_eq!(plugin.id().as_str(), "test-plugin");
    }

    #[test]
    fn test_plugin_name() {
        let plugin = TestPlugin::new();
        assert_eq!(plugin.name(), "Test Plugin");
    }

    #[test]
    fn test_plugin_version() {
        let plugin = TestPlugin::new();
        assert_eq!(plugin.version(), "1.0.0");
    }
}
