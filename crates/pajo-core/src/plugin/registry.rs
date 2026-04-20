//! 插件注册表
//!
//! 本模块提供插件注册和实例创建功能，解决插件加载器的实例创建问题。

use crate::core::PluginError;
use crate::plugin::{Plugin, PluginManifest};

/// 插件工厂函数类型
pub type PluginFactory = fn() -> Box<dyn Plugin>;

/// 插件注册表
///
/// 负责注册和管理插件工厂函数，用于创建插件实例。
pub struct PluginRegistry {
    factories: std::collections::HashMap<String, PluginFactory>,
}

impl PluginRegistry {
    /// 创建新的插件注册表
    pub fn new() -> Self {
        Self {
            factories: std::collections::HashMap::new(),
        }
    }

    /// 注册插件工厂
    ///
    /// # 参数
    /// - `plugin_id`: 插件 ID
    /// - `factory`: 插件工厂函数
    pub fn register(&mut self, plugin_id: &str, factory: PluginFactory) {
        self.factories.insert(plugin_id.to_string(), factory);
    }

    /// 创建插件实例
    ///
    /// # 参数
    /// - `manifest`: 插件清单
    ///
    /// # 返回值
    /// 成功返回插件实例，失败返回 PluginError
    pub fn create_instance(&self, manifest: &PluginManifest) -> Result<Box<dyn Plugin>, PluginError> {
        let plugin_id = manifest.plugin.id.as_str();
        
        match self.factories.get(plugin_id) {
            Some(factory) => Ok(factory()),
            None => Err(PluginError::NotFound(format!(
                "未注册的插件: {}",
                plugin_id
            ))),
        }
    }

    /// 检查插件是否已注册
    pub fn is_registered(&self, plugin_id: &str) -> bool {
        self.factories.contains_key(plugin_id)
    }

    /// 获取已注册的插件 ID 列表
    pub fn registered_plugins(&self) -> Vec<String> {
        self.factories.keys().cloned().collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 全局插件注册表
///
/// 提供线程安全的全局插件注册表访问
pub struct GlobalPluginRegistry {
    registry: std::sync::Mutex<PluginRegistry>,
}

impl GlobalPluginRegistry {
    /// 获取全局插件注册表实例
    pub fn get() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<GlobalPluginRegistry> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| Self {
            registry: std::sync::Mutex::new(PluginRegistry::new()),
        })
    }

    /// 注册插件
    pub fn register(&self, plugin_id: &str, factory: PluginFactory) {
        self.registry.lock().unwrap().register(plugin_id, factory);
    }

    /// 创建插件实例
    pub fn create_instance(&self, manifest: &PluginManifest) -> Result<Box<dyn Plugin>, PluginError> {
        self.registry.lock().unwrap().create_instance(manifest)
    }
}

/// 注册插件的宏
///
/// # 示例
/// ```ignore
/// use pajo_core::{register_plugin, Plugin};
///
/// struct MyPlugin;
/// impl Plugin for MyPlugin {
///     // 实现方法...
/// }
///
/// register_plugin!("my-plugin", MyPlugin::new);
/// ```
#[macro_export]
macro_rules! register_plugin {
    ($plugin_id:expr, $factory:expr) => {
        #[ctor::ctor]
        fn register_plugin() {
            $crate::GlobalPluginRegistry::get().register($plugin_id, $factory);
        }
    };
}
