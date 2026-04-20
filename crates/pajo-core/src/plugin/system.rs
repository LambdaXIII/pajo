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
use crate::registry::{FileFormat, FileFormatRegistry};
use super::manifest::{PluginManifest, PluginMeta};

use super::registry::GlobalPluginRegistry;
use super::api::{ParserRegistry, RendererRegistry};
use super::resource_handler::ResourceHandlerRegistry;
use super::{Parser, Plugin, PluginApi, PluginScanner};

use libloading::Library;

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
/// - 管理文件格式注册表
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

    /// 动态加载的插件库句柄，必须保持与插件实例相同的生命周期
    loaded_libs: Vec<Library>,

    /// 插件元数据映射
    metadata: std::collections::HashMap<PluginId, PluginManifest>,

    /// 解析器注册表
    parsers: ParserRegistry,

    /// 渲染器注册表
    renderers: RendererRegistry,

    /// 资源处理器注册表
    handlers: ResourceHandlerRegistry,

    /// 事件分发器
    events: EventDispatcher,

    /// 文件格式注册表
    file_formats: FileFormatRegistry,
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
            loaded_libs: Vec::new(),
            metadata: std::collections::HashMap::new(),
            parsers: ParserRegistry::new(),
            renderers: RendererRegistry::new(),
            handlers: ResourceHandlerRegistry::new(),
            events: EventDispatcher::new(),
            file_formats: FileFormatRegistry::new(),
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
            &mut self.file_formats,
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

        // 创建默认的插件元数据
        let manifest = PluginManifest {
            plugin: PluginMeta {
                id: plugin_id.clone(),
                name: plugin.name().to_string(),
                version: plugin.version().to_string(),
                description: None,
            },
            file_formats: Vec::new(),
        };

        // 添加到插件列表和元数据映射
        self.metadata.insert(plugin_id, manifest);
        self.plugins.push(plugin);
        Ok(())
    }

    pub fn metadata_insert(&mut self, plugin_id: PluginId, manifest: PluginManifest) {
        self.metadata.insert(plugin_id, manifest);
    }

    pub fn plugins_push(&mut self, plugin: Box<dyn Plugin>) {
        self.plugins.push(plugin);
    }

    /// 发现并加载插件（使用动态加载）
    pub fn discover_and_load(&mut self) -> Result<Vec<PluginId>, PluginError> {
        let loader = super::PluginLoader::new();
        let plugin_paths = loader.scan_plugins();

        let mut loaded_ids = Vec::new();

        for path in plugin_paths {
            tracing::info!("正在加载插件: {:?}", path);

            match unsafe { loader.load_plugin(&path) } {
                Ok(loaded) => {
                    let mut plugin = loaded.plugin;
                    let plugin_id = plugin.id().clone();

                    // 从插件实例构建元数据
                    let manifest = PluginManifest {
                        plugin: PluginMeta {
                            id: plugin_id.clone(),
                            name: plugin.name().to_string(),
                            version: plugin.version().to_string(),
                            description: None,
                        },
                        file_formats: Vec::new(),
                    };

                    let mut api = PluginApi::new(
                        plugin_id.clone(),
                        &mut self.parsers,
                        &mut self.renderers,
                        &mut self.handlers,
                        &mut self.events,
                        &mut self.file_formats,
                    );

                    if let Err(e) = plugin.initialize(&mut api) {
                        tracing::error!("插件初始化失败 {}: {}", plugin_id, e);
                        continue;
                    }

                    self.loaded_libs.push(loaded.lib);
                    self.plugins.push(plugin);
                    self.metadata.insert(plugin_id.clone(), manifest);
                    loaded_ids.push(plugin_id.clone());
                    tracing::info!("插件加载成功: {}", plugin_id);
                }
                Err(e) => {
                    tracing::warn!("插件 {:?} 加载失败: {}", path, e);
                }
            }
        }

        Ok(loaded_ids)
    }

    /// 从清单加载插件
    fn load_plugin_from_manifest(&mut self, manifest: PluginManifest) -> Result<(), PluginError> {
        let plugin_id = manifest.plugin.id.clone();

        tracing::info!("加载插件: {} v{}", manifest.plugin.name, manifest.plugin.version);

        let plugin = GlobalPluginRegistry::get().create_instance(&manifest)?;

        for format_spec in &manifest.file_formats {
            let format = FileFormat::new(
                format_spec.name.clone(),
                format_spec.extensions.clone(),
                format_spec.mime_type.clone(),
            );
            self.file_formats.register(format);
        }

        let mut api = PluginApi::new(
            plugin_id.clone(),
            &mut self.parsers,
            &mut self.renderers,
            &mut self.handlers,
            &mut self.events,
            &mut self.file_formats,
        );

        let mut plugin = plugin;
        if let Err(e) = plugin.initialize(&mut api) {
            self.cleanup_plugin(&plugin_id);
            return Err(e);
        }

        self.metadata.insert(plugin_id.clone(), manifest);
        self.plugins.push(plugin);
        Ok(())
    }

    /// 发现插件（仅扫描，不加载）
    pub fn discover_plugins() -> Result<Vec<PluginManifest>, PluginError> {
        let scanner = PluginScanner::new();
        scanner.scan().map_err(|e| {
            PluginError::Other(format!("插件扫描失败: {}", e))
        })
    }

    /// 加载单个插件（根据 manifest 预注册文件格式）
    pub fn load_with_manifest(&mut self, manifest: PluginManifest, plugin: Box<dyn Plugin>) -> Result<(), PluginError> {
        let plugin_id = manifest.plugin.id.clone();

        for format_spec in &manifest.file_formats {
            let format = FileFormat::new(
                format_spec.name.clone(),
                format_spec.extensions.clone(),
                format_spec.mime_type.clone(),
            );
            self.file_formats.register(format);
        }

        let mut api = PluginApi::new(
            plugin_id.clone(),
            &mut self.parsers,
            &mut self.renderers,
            &mut self.handlers,
            &mut self.events,
            &mut self.file_formats,
        );

        let mut plugin = plugin;
        if let Err(e) = plugin.initialize(&mut api) {
            self.cleanup_plugin(&plugin_id);
            return Err(e);
        }

        self.metadata.insert(plugin_id.clone(), manifest);
        self.plugins.push(plugin);
        Ok(())
    }

    /// 获取插件元数据列表
    pub fn plugins_metadata(&self) -> Vec<&PluginManifest> {
        self.metadata.values().collect()
    }

    /// 获取插件元数据
    pub fn plugin_metadata(&self, id: &PluginId) -> Option<&PluginManifest> {
        self.metadata.get(id)
    }

    /// 获取解析器注册表的可变引用
    pub fn parsers_mut(&mut self) -> &mut ParserRegistry {
        &mut self.parsers
    }

    /// 获取渲染器注册表的可变引用
    pub fn renderers_mut(&mut self) -> &mut RendererRegistry {
        &mut self.renderers
    }

    /// 获取资源处理器注册表的可变引用
    pub fn handlers_mut(&mut self) -> &mut ResourceHandlerRegistry {
        &mut self.handlers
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
    pub fn cleanup_plugin(&mut self, plugin_id: &PluginId) {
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

        tracing::info!("查找解析器，扩展名: {}", extension);
        tracing::info!("已注册的解析器数量: {}", self.parsers.parser_count());
        
        for (ext, parser_name) in self.parsers.registered_parsers() {
            tracing::info!("注册的解析器: {} -> {}", ext, parser_name);
        }

        let parser = self
            .find_parser(extension)
            .ok_or_else(|| ParseError::NoParser(extension.to_string()))?;

        tracing::info!("使用解析器: {}", parser.name());

        let result = parser.parse(source, path)?;

        tracing::info!("解析结果: {} 个块", result.len());

        Ok(result)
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

    /// 获取文件格式注册表
    ///
    /// # 返回值
    /// 返回文件格式注册表的引用。
    pub fn file_formats(&self) -> &FileFormatRegistry {
        &self.file_formats
    }

    /// 获取文件格式注册表的可变引用
    ///
    /// # 返回值
    /// 返回文件格式注册表的可变引用。
    pub fn file_formats_mut(&mut self) -> &mut FileFormatRegistry {
        &mut self.file_formats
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
        self.file_formats.clear();
    }
}

impl Drop for PluginSystem {
    fn drop(&mut self) {
        self.shutdown();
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