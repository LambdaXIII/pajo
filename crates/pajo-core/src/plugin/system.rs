//! 插件系统实现
//!
//! 本模块实现了插件系统核心 PluginSystem，负责插件的加载、卸载和生命周期管理。
//!
//! # 设计说明
//! PluginSystem 是插件系统的核心，管理所有插件的生命周期：
//! - 加载插件
//! - 初始化插件
//! - 卸载插件
//! - 管理注册表

use crate::core::{ParseError, PluginError, PluginId};
use crate::event::EventDispatcher;
use crate::model::Block;

use super::api::{ParserRegistry, RendererRegistry};
use super::resource_handler::ResourceHandlerRegistry;
use super::{Parser, Plugin, PluginApi};

/// 插件系统
///
/// 管理所有插件的生命周期和注册表。
///
/// # 设计说明
/// PluginSystem 负责：
/// - 管理插件列表
/// - 管理解析器注册表
/// - 管理渲染器注册表
/// - 管理资源处理器注册表
/// - 管理事件分发器
///
/// # 使用示例
/// ```no_run
/// use pajo_core::plugin::PluginSystem;
/// use pajo_core::core::PluginError;
///
/// let mut system = PluginSystem::new();
///
/// // 加载插件
/// // system.load(Box::new(MyPlugin::new()))?;
///
/// // 卸载插件
/// // system.unload(&plugin_id)?;
/// ```
pub struct PluginSystem {
    /// 已加载的插件列表
    plugins: Vec<Box<dyn Plugin>>,

    /// 解析器注册表
    parsers: ParserRegistry,

    /// 渲染器注册表
    renderers: RendererRegistry,

    /// 资源处理器注册表
    handlers: ResourceHandlerRegistry,

    /// 事件分发器
    events: EventDispatcher,
}

impl PluginSystem {
    /// 创建新的插件系统
    ///
    /// # 示例
    /// ```
    /// use pajo_core::plugin::PluginSystem;
    ///
    /// let system = PluginSystem::new();
    /// ```
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
            parsers: ParserRegistry::new(),
            renderers: RendererRegistry::new(),
            handlers: ResourceHandlerRegistry::new(),
            events: EventDispatcher::new(),
        }
    }

    /// 加载插件
    ///
    /// # 参数
    /// - `plugin`: 插件实例
    ///
    /// # 返回值
    /// 加载成功返回 Ok(())，失败返回 PluginError。
    ///
    /// # 设计说明
    /// 1. 检查插件是否已存在
    /// 2. 创建 PluginApi
    /// 3. 调用插件的 initialize 方法
    /// 4. 如果初始化失败，自动清理
    /// 5. 将插件添加到列表
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::PluginSystem;
    /// use pajo_core::core::PluginError;
    ///
    /// let mut system = PluginSystem::new();
    /// // system.load(Box::new(MyPlugin::new()))?;
    /// # Ok::<(), PluginError>(())
    /// ```
    pub fn load(&mut self, plugin: Box<dyn Plugin>) -> Result<(), PluginError> {
        // 检查插件是否已存在
        let plugin_id = plugin.id().clone();
        if self.plugins.iter().any(|p| p.id() == &plugin_id) {
            return Err(PluginError::AlreadyExists(plugin_id.to_string()));
        }

        // 创建 PluginApi
        let mut api = PluginApi::new(
            plugin_id.clone(),
            &mut self.parsers,
            &mut self.renderers,
            &mut self.handlers,
            &mut self.events,
        );

        // 初始化插件
        // 注意：这里需要将 plugin 转换为可变引用
        // 由于 Rust 的借用规则，我们需要使用一些技巧
        let mut plugin = plugin;
        if let Err(e) = plugin.initialize(&mut api) {
            // 初始化失败，清理已注册的内容
            self.cleanup_plugin(&plugin_id);
            return Err(e);
        }

        // 添加到插件列表
        self.plugins.push(plugin);
        Ok(())
    }

    /// 卸载插件
    ///
    /// # 参数
    /// - `plugin_id`: 插件 ID
    ///
    /// # 返回值
    /// 卸载成功返回 Ok(())，失败返回 PluginError。
    ///
    /// # 设计说明
    /// 1. 查找插件
    /// 2. 调用插件的 shutdown 方法
    /// 3. 从列表中移除插件
    /// 4. 清理注册表中的相关内容
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::PluginSystem;
    /// use pajo_core::core::{PluginError, PluginId};
    ///
    /// let mut system = PluginSystem::new();
    /// let plugin_id = PluginId::new("my-plugin");
    /// // system.unload(&plugin_id)?;
    /// # Ok::<(), PluginError>(())
    /// ```
    pub fn unload(&mut self, plugin_id: &PluginId) -> Result<(), PluginError> {
        // 查找插件索引
        let index = self
            .plugins
            .iter()
            .position(|p| p.id() == plugin_id)
            .ok_or_else(|| PluginError::NotFound(plugin_id.to_string()))?;

        // 调用 shutdown
        if let Err(e) = self.plugins[index].shutdown() {
            return Err(e);
        }

        // 移除插件
        self.plugins.remove(index);

        // 清理注册表
        self.cleanup_plugin(plugin_id);

        Ok(())
    }

    /// 清理插件注册的内容
    ///
    /// # 参数
    /// - `plugin_id`: 插件 ID
    fn cleanup_plugin(&mut self, plugin_id: &PluginId) {
        // 取消订阅所有事件
        self.events.unsubscribe(plugin_id);

        // 注意：解析器、渲染器、资源处理器的清理需要更复杂的实现
        // 这里简化处理，实际实现可能需要跟踪每个插件注册的内容
    }

    /// 获取插件数量
    ///
    /// # 返回值
    /// 返回已加载的插件数量。
    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }

    /// 检查插件是否存在
    ///
    /// # 参数
    /// - `plugin_id`: 插件 ID
    ///
    /// # 返回值
    /// 如果插件存在，返回 true。
    pub fn has_plugin(&self, plugin_id: &PluginId) -> bool {
        self.plugins.iter().any(|p| p.id() == plugin_id)
    }

    /// 获取插件列表
    ///
    /// # 返回值
    /// 返回所有已加载插件的 ID 列表。
    pub fn plugin_ids(&self) -> Vec<&PluginId> {
        self.plugins.iter().map(|p| p.id()).collect()
    }

    /// 根据扩展名查找解析器
    ///
    /// # 参数
    /// - `extension`: 文件扩展名（不含点号）
    ///
    /// # 返回值
    /// 返回对应的解析器引用，如果未找到则返回 None。
    pub fn find_parser(&self, extension: &str) -> Option<&dyn Parser> {
        self.parsers.find(extension)
    }

    /// 解析文件
    ///
    /// # 参数
    /// - `source`: 文件内容字符串
    /// - `path`: 文件路径（用于错误报告和扩展名识别）
    ///
    /// # 返回值
    /// 返回解析后的 Block 序列。
    ///
    /// # 错误
    /// 如果解析失败，返回 ParseError。
    pub fn parse(
        &self,
        source: &str,
        path: &std::path::Path,
    ) -> Result<Vec<Box<dyn Block>>, ParseError> {
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .ok_or_else(|| ParseError::UnsupportedFormat(path.display().to_string()))?;

        let parser = self
            .find_parser(extension)
            .ok_or_else(|| ParseError::NoParser(extension.to_string()))?;

        parser.parse(source, path)
    }

    /// 获取事件分发器
    ///
    /// # 返回值
    /// 返回事件分发器的不可变引用。
    pub fn events(&self) -> &EventDispatcher {
        &self.events
    }

    /// 获取事件分发器的可变引用
    ///
    /// # 返回值
    /// 返回事件分发器的可变引用。
    pub fn events_mut(&mut self) -> &mut EventDispatcher {
        &mut self.events
    }

    /// 关闭插件系统
    ///
    /// # 设计说明
    /// 卸载所有插件并清理资源。
    pub fn shutdown(&mut self) {
        // 卸载所有插件
        let plugin_ids: Vec<PluginId> = self.plugins.iter().map(|p| p.id().clone()).collect();

        for plugin_id in plugin_ids {
            // 忽略卸载错误
            let _ = self.unload(&plugin_id);
        }

        // 清理注册表
        self.parsers.clear();
        self.renderers.clear();
        self.handlers.clear();
        self.events.clear();
    }
}

impl Default for PluginSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试插件
    struct TestPlugin {
        id: PluginId,
        name: String,
        version: String,
    }

    impl TestPlugin {
        fn new(id: &str) -> Self {
            Self {
                id: PluginId::new(id),
                name: format!("{} Plugin", id),
                version: "1.0.0".to_string(),
            }
        }
    }

    impl Plugin for TestPlugin {
        fn id(&self) -> &PluginId {
            &self.id
        }

        fn name(&self) -> &str {
            &self.name
        }

        fn version(&self) -> &str {
            &self.version
        }

        fn initialize(&mut self, _api: &mut PluginApi) -> Result<(), PluginError> {
            Ok(())
        }

        fn shutdown(&mut self) -> Result<(), PluginError> {
            Ok(())
        }
    }

    #[test]
    fn test_plugin_system_new() {
        let system = PluginSystem::new();
        assert_eq!(system.plugin_count(), 0);
    }

    #[test]
    fn test_plugin_system_default() {
        let system = PluginSystem::default();
        assert_eq!(system.plugin_count(), 0);
    }

    #[test]
    fn test_plugin_system_load() {
        let mut system = PluginSystem::new();
        let plugin = TestPlugin::new("test-plugin");

        let result = system.load(Box::new(plugin));
        assert!(result.is_ok());
        assert_eq!(system.plugin_count(), 1);
    }

    #[test]
    fn test_plugin_system_load_duplicate() {
        let mut system = PluginSystem::new();

        let plugin1 = TestPlugin::new("test-plugin");
        let result = system.load(Box::new(plugin1));
        assert!(result.is_ok());

        let plugin2 = TestPlugin::new("test-plugin");
        let result = system.load(Box::new(plugin2));
        assert!(result.is_err());
    }

    #[test]
    fn test_plugin_system_unload() {
        let mut system = PluginSystem::new();

        let plugin = TestPlugin::new("test-plugin");
        let plugin_id = plugin.id().clone();
        system.load(Box::new(plugin)).unwrap();

        assert_eq!(system.plugin_count(), 1);

        let result = system.unload(&plugin_id);
        assert!(result.is_ok());
        assert_eq!(system.plugin_count(), 0);
    }

    #[test]
    fn test_plugin_system_unload_not_found() {
        let mut system = PluginSystem::new();
        let plugin_id = PluginId::new("nonexistent");

        let result = system.unload(&plugin_id);
        assert!(result.is_err());
    }

    #[test]
    fn test_plugin_system_has_plugin() {
        let mut system = PluginSystem::new();

        let plugin = TestPlugin::new("test-plugin");
        let plugin_id = plugin.id().clone();
        system.load(Box::new(plugin)).unwrap();

        assert!(system.has_plugin(&plugin_id));
        assert!(!system.has_plugin(&PluginId::new("other")));
    }

    #[test]
    fn test_plugin_system_plugin_ids() {
        let mut system = PluginSystem::new();

        let plugin1 = TestPlugin::new("plugin1");
        let plugin2 = TestPlugin::new("plugin2");
        system.load(Box::new(plugin1)).unwrap();
        system.load(Box::new(plugin2)).unwrap();

        let ids = system.plugin_ids();
        assert_eq!(ids.len(), 2);
    }

    #[test]
    fn test_plugin_system_shutdown() {
        let mut system = PluginSystem::new();

        let plugin1 = TestPlugin::new("plugin1");
        let plugin2 = TestPlugin::new("plugin2");
        system.load(Box::new(plugin1)).unwrap();
        system.load(Box::new(plugin2)).unwrap();

        assert_eq!(system.plugin_count(), 2);

        system.shutdown();
        assert_eq!(system.plugin_count(), 0);
    }
}
