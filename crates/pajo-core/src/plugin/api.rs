//! 插件 API 定义
//!
//! 本模块定义了插件 API 结构 PluginApi，提供插件访问核心系统能力的接口。
//!
//! # 设计说明
//! PluginApi 是核心系统提供给插件的能力接口，包括：
//! - 注册解析器
//! - 注册渲染器
//! - 注册资源处理器
//! - 注册文件格式
//! - 订阅事件

use std::sync::Arc;

use crate::core::{PluginId, RegisterError};
use crate::event::{EventDispatcher, EventHandler, EventType};
use crate::registry::FileFormatRegistry;

use super::{BlockRendererFactory, Parser, ResourceHandler};

// 从 registry 模块导入 RendererRegistry
pub use crate::registry::RendererRegistry;

/// 插件 API
///
/// 核心系统提供给插件的能力接口。
///
/// # 设计说明
/// PluginApi 提供了插件注册能力的接口：
/// - `register_parser`: 注册解析器
/// - `register_renderer`: 注册渲染器（只允许自定义类型）
/// - `register_handler`: 注册资源处理器
/// - `register_file_format`: 注册文件格式
/// - `subscribe`: 订阅事件
///
/// # 使用示例
/// ```no_run
/// use pajo_core::plugin::PluginApi;
/// use pajo_core::core::PluginError;
///
/// fn initialize(api: &mut PluginApi) -> Result<(), PluginError> {
///     // 注册解析器
///     // api.register_parser(Box::new(MyParser));
///
///     // 注册渲染器
///     // api.register_renderer("my_custom_block", Box::new(MyRenderer))?;
///
///     // 注册资源处理器
///     // api.register_handler(Box::new(MyHandler));
///
///     // 注册文件格式
///     // api.register_file_format("Markdown Document", &["md"], Some("text/markdown"));
///
///     // 订阅事件
///     // api.subscribe(EventType::BlockClick, Box::new(MyEventHandler));
///
///     Ok(())
/// }
/// ```
pub struct PluginApi<'a> {
    /// 插件 ID
    plugin_id: PluginId,

    /// 解析器注册表
    parsers: &'a mut ParserRegistry,

    /// 渲染器注册表
    renderers: &'a mut RendererRegistry,

    /// 资源处理器注册表
    handlers: &'a mut ResourceHandlerRegistry,

    /// 事件分发器
    events: &'a mut EventDispatcher,

    /// 文件格式注册表
    file_formats: &'a mut FileFormatRegistry,
}

/// 解析器注册表
pub struct ParserRegistry {
    /// 扩展名 -> 解析器
    by_extension: std::collections::HashMap<String, Arc<dyn Parser>>,
}

impl ParserRegistry {
    /// 创建新的解析器注册表
    pub fn new() -> Self {
        Self {
            by_extension: std::collections::HashMap::new(),
        }
    }

    /// 注册解析器
    pub fn register(&mut self, parser: Box<dyn Parser>) {
        let parser: Arc<dyn Parser> = Arc::from(parser);
        for ext in parser.supported_extensions() {
            tracing::info!("注册解析器: {} -> {}", ext, parser.name());
            self.by_extension
                .insert(ext.to_string(), Arc::clone(&parser));
        }
    }

    /// 根据扩展名查找解析器
    pub fn find(&self, extension: &str) -> Option<&dyn Parser> {
        self.by_extension.get(extension).map(|p| p.as_ref())
    }

    /// 获取已注册的解析器数量
    pub fn parser_count(&self) -> usize {
        self.by_extension.len()
    }
    
    /// 获取所有已注册的解析器信息（用于调试）
    pub fn registered_parsers(&self) -> Vec<(&str, &str)> {
        self.by_extension
            .iter()
            .map(|(ext, parser)| (ext.as_str(), parser.name()))
            .collect()
    }

    /// 清空所有解析器
    pub fn clear(&mut self) {
        self.by_extension.clear();
    }
}

impl Default for ParserRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 资源处理器注册表（类型占位符）
pub use super::resource_handler::ResourceHandlerRegistry;

impl<'a> PluginApi<'a> {
    /// 创建新的插件 API
    ///
    /// # 参数
    /// - `plugin_id`: 插件 ID
    /// - `parsers`: 解析器注册表
    /// - `renderers`: 渲染器注册表
    /// - `handlers`: 资源处理器注册表
    /// - `events`: 事件分发器
    /// - `file_formats`: 文件格式注册表
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::PluginApi;
    /// use pajo_core::core::PluginId;
    /// use pajo_core::event::EventDispatcher;
    /// use pajo_core::registry::FileFormatRegistry;
    ///
    /// let plugin_id = PluginId::new("my-plugin");
    /// let mut parsers = pajo_core::plugin::ParserRegistry::new();
    /// let mut renderers = pajo_core::plugin::RendererRegistry::new();
    /// let mut handlers = pajo_core::plugin::ResourceHandlerRegistry::new();
    /// let mut events = EventDispatcher::new();
    /// let mut file_formats = FileFormatRegistry::new();
    ///
    /// let api = PluginApi::new(
    ///     plugin_id,
    ///     &mut parsers,
    ///     &mut renderers,
    ///     &mut handlers,
    ///     &mut events,
    ///     &mut file_formats,
    /// );
    /// ```
    pub fn new(
        plugin_id: PluginId,
        parsers: &'a mut ParserRegistry,
        renderers: &'a mut RendererRegistry,
        handlers: &'a mut ResourceHandlerRegistry,
        events: &'a mut EventDispatcher,
        file_formats: &'a mut FileFormatRegistry,
    ) -> Self {
        Self {
            plugin_id,
            parsers,
            renderers,
            handlers,
            events,
            file_formats,
        }
    }

    /// 注册解析器
    ///
    /// # 参数
    /// - `parser`: 解析器实例
    ///
    /// # 设计说明
    /// - 解析器会根据其 extensions() 方法自动注册到对应的扩展名
    /// - 后注册的解析器会覆盖先注册的解析器
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::PluginApi;
    ///
    /// fn register(api: &mut PluginApi) {
    ///     // api.register_parser(Box::new(MyParser));
    /// }
    /// ```
    pub fn register_parser(&mut self, parser: Box<dyn Parser>) {
        self.parsers.register(parser);
    }

    /// 注册渲染器工厂
    ///
    /// # 参数
    /// - `factory`: 渲染器工厂实例
    ///
    /// # 错误
    /// 如果尝试覆盖内置块类型，返回 RegisterError::CannotOverrideBuiltin。
    ///
    /// # 设计说明
    /// - 只能为自定义块类型注册渲染器工厂
    /// - 内置块类型（heading、paragraph 等）不能被覆盖
    /// - 多个工厂可以注册到同一块类型，按优先级调用
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::{PluginApi, BlockRendererFactory};
    /// use pajo_core::core::RegisterError;
    ///
    /// fn register(api: &mut PluginApi) -> Result<(), RegisterError> {
    ///     // api.register_renderer(Box::new(MyRendererFactory))
    ///     Ok(())
    /// }
    /// ```
    pub fn register_renderer(
        &mut self,
        factory: Box<dyn BlockRendererFactory>,
    ) -> Result<(), RegisterError> {
        self.renderers.register(factory)
    }

    /// 注册资源处理器
    ///
    /// # 参数
    /// - `handler`: 资源处理器实例
    ///
    /// # 设计说明
    /// - 处理器会根据其 mime_types() 和 extensions() 方法自动注册
    /// - 后注册的处理器会覆盖先注册的处理器
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::PluginApi;
    ///
    /// fn register(api: &mut PluginApi) {
    ///     // api.register_handler(Box::new(MyHandler));
    /// }
    /// ```
    pub fn register_handler(&mut self, handler: Box<dyn ResourceHandler>) {
        self.handlers.register(handler);
    }

    /// 注册文件格式
    ///
    /// # 参数
    /// - `name`: 文件类型名称（用于显示）
    /// - `extensions`: 支持的扩展名列表（不含点号）
    /// - `mime_type`: MIME 类型（可选）
    ///
    /// # 设计说明
    /// - 用于注册文件格式，支持文件对话框筛选和拖拽功能
    /// - 插件应在 initialize 方法中调用此方法注册自己支持的文件格式
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::PluginApi;
    ///
    /// fn register_formats(api: &mut PluginApi) {
    ///     api.register_file_format(
    ///         "Markdown Document",
    ///         &["md", "markdown"],
    ///         Some("text/markdown")
    ///     );
    /// }
    /// ```
    pub fn register_file_format(
        &mut self,
        name: &str,
        extensions: &[&str],
        mime_type: Option<&str>,
    ) {
        let format = crate::registry::FileFormat::new(
            name.to_string(),
            extensions.iter().map(|s| s.to_string()).collect(),
            mime_type.map(|s| s.to_string()),
        );
        self.file_formats.register(format);
    }

    pub fn register_file_format_by_format(&mut self, format: crate::registry::FileFormat) {
        self.file_formats.register(format);
    }

    /// 订阅事件
    ///
    /// # 参数
    /// - `event_type`: 事件类型
    /// - `handler`: 事件处理器
    ///
    /// # 设计说明
    /// - 插件可以订阅多种事件类型
    /// - 当插件卸载时，所有订阅会自动取消
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::PluginApi;
    /// use pajo_core::event::EventType;
    ///
    /// fn subscribe(api: &mut PluginApi) {
    ///     // api.subscribe(EventType::BlockClick, Box::new(MyEventHandler));
    /// }
    /// ```
    pub fn subscribe(&mut self, event_type: EventType, handler: Box<dyn EventHandler>) {
        self.events
            .subscribe(event_type, self.plugin_id.clone(), handler);
    }

    /// 获取插件 ID
    ///
    /// # 返回值
    /// 返回当前插件的 ID。
    pub fn plugin_id(&self) -> &PluginId {
        &self.plugin_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Block;
    use crate::plugin::{BlockRenderer, RenderContext};

    /// 测试用的渲染器
    struct TestRenderer;

    impl BlockRenderer for TestRenderer {
        fn render(&mut self, _ctx: &mut dyn RenderContext) {
            // 测试实现
        }

        fn update(&mut self) {
            // 测试实现
        }

        fn estimate_height(&self, _available_width: f32) -> f32 {
            20.0
        }
    }

    /// 测试用的渲染器工厂
    struct TestRendererFactory;

    impl BlockRendererFactory for TestRendererFactory {
        fn block_type_id(&self) -> &'static str {
            "test"
        }

        fn priority(&self) -> i32 {
            10
        }

        fn create(&self, _block: &dyn Block) -> Box<dyn BlockRenderer> {
            Box::new(TestRenderer)
        }
    }

    #[test]
    fn test_parser_registry_new() {
        let registry = ParserRegistry::new();
        assert_eq!(registry.parser_count(), 0);
    }

    #[test]
    fn test_parser_registry_default() {
        let registry = ParserRegistry::default();
        assert_eq!(registry.parser_count(), 0);
    }

    #[test]
    fn test_parser_registry_clear() {
        let mut registry = ParserRegistry::new();
        registry.clear();
        assert_eq!(registry.parser_count(), 0);
    }

    #[test]
    fn test_renderer_registry_new() {
        let registry = RendererRegistry::new();
        assert_eq!(registry.renderer_count("nonexistent"), 0);
    }

    #[test]
    fn test_renderer_registry_default() {
        let registry = RendererRegistry::default();
        assert_eq!(registry.renderer_count("nonexistent"), 0);
    }

    #[test]
    fn test_renderer_registry_register_builtin() {
        let mut registry = RendererRegistry::new();

        // 新架构允许插件覆盖内置渲染器
        // 使用内置块类型 "heading" 测试覆盖机制
        struct OverrideHeadingFactory;
        impl BlockRendererFactory for OverrideHeadingFactory {
            fn block_type_id(&self) -> &'static str {
                "heading" // 内置块类型
            }
            fn priority(&self) -> i32 {
                10 // 高优先级覆盖内置
            }
            fn create(&self, _block: &dyn Block) -> Box<dyn BlockRenderer> {
                Box::new(TestRenderer)
            }
        }

        // 注册应该成功
        let result = registry.register(Box::new(OverrideHeadingFactory));
        assert!(result.is_ok());
    }

    #[test]
    fn test_renderer_registry_clear() {
        let mut registry = RendererRegistry::new();
        registry.clear();
        assert_eq!(registry.registered_types().len(), 0);
    }
}