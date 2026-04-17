//! 插件 API 定义
//!
//! 本模块定义了插件 API 结构 PluginApi，提供插件访问核心系统能力的接口。
//!
//! # 设计说明
//! PluginApi 是核心系统提供给插件的能力接口，包括：
//! - 注册解析器
//! - 注册渲染器
//! - 注册资源处理器
//! - 订阅事件

use std::sync::Arc;

use crate::core::{PluginId, RegisterError};
use crate::event::{EventDispatcher, EventType, EventHandler};

use super::{BlockRenderer, Parser, ResourceHandler};

/// 插件 API
///
/// 核心系统提供给插件的能力接口。
///
/// # 设计说明
/// PluginApi 提供了插件注册能力的接口：
/// - `register_parser`: 注册解析器
/// - `register_renderer`: 注册渲染器（只允许自定义类型）
/// - `register_handler`: 注册资源处理器
/// - `subscribe`: 订阅事件
///
/// # 使用示例
/// ```no_run
/// use pajo::plugin::PluginApi;
/// use pajo::core::PluginError;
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
        for ext in parser.extensions() {
            self.by_extension.insert(ext.to_string(), Arc::clone(&parser));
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

/// 渲染器注册表
pub struct RendererRegistry {
    /// 自定义块渲染器
    custom_renderers: std::collections::HashMap<String, Vec<Box<dyn BlockRenderer>>>,
}

impl RendererRegistry {
    /// 创建新的渲染器注册表
    pub fn new() -> Self {
        Self {
            custom_renderers: std::collections::HashMap::new(),
        }
    }

    /// 注册自定义块渲染器
    ///
    /// # 错误
    /// 如果尝试覆盖内置块类型，返回 RegisterError::CannotOverrideBuiltin。
    pub fn register(
        &mut self,
        block_type: &str,
        renderer: Box<dyn BlockRenderer>,
    ) -> Result<(), RegisterError> {
        // 检查是否为内置类型
        if super::renderer::is_builtin_block_type(block_type) {
            return Err(RegisterError::CannotOverrideBuiltin(block_type.to_string()));
        }

        let renderers = self
            .custom_renderers
            .entry(block_type.to_string())
            .or_default();
        renderers.push(renderer);

        // 按优先级排序（降序）
        renderers.sort_by(|a, b| b.priority().cmp(&a.priority()));

        Ok(())
    }

    /// 获取指定块类型的渲染器列表
    pub fn get_renderers(&self, block_type: &str) -> Option<&Vec<Box<dyn BlockRenderer>>> {
        self.custom_renderers.get(block_type)
    }

    /// 获取已注册的渲染器总数
    pub fn renderer_count(&self) -> usize {
        self.custom_renderers.values().map(|v| v.len()).sum()
    }

    /// 清空所有渲染器
    pub fn clear(&mut self) {
        self.custom_renderers.clear();
    }
}

impl Default for RendererRegistry {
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
    ///
    /// # 示例
    /// ```no_run
    /// use pajo::plugin::PluginApi;
    /// use pajo::core::PluginId;
    /// use pajo::event::EventDispatcher;
    ///
    /// let plugin_id = PluginId::new("my-plugin");
    /// let mut parsers = pajo::plugin::ParserRegistry::new();
    /// let mut renderers = pajo::plugin::RendererRegistry::new();
    /// let mut handlers = pajo::plugin::ResourceHandlerRegistry::new();
    /// let mut events = EventDispatcher::new();
    ///
    /// let api = PluginApi::new(
    ///     plugin_id,
    ///     &mut parsers,
    ///     &mut renderers,
    ///     &mut handlers,
    ///     &mut events,
    /// );
    /// ```
    pub fn new(
        plugin_id: PluginId,
        parsers: &'a mut ParserRegistry,
        renderers: &'a mut RendererRegistry,
        handlers: &'a mut ResourceHandlerRegistry,
        events: &'a mut EventDispatcher,
    ) -> Self {
        Self {
            plugin_id,
            parsers,
            renderers,
            handlers,
            events,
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
    /// use pajo::plugin::PluginApi;
    ///
    /// fn register(api: &mut PluginApi) {
    ///     // api.register_parser(Box::new(MyParser));
    /// }
    /// ```
    pub fn register_parser(&mut self, parser: Box<dyn Parser>) {
        self.parsers.register(parser);
    }

    /// 注册渲染器
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    /// - `renderer`: 渲染器实例
    ///
    /// # 错误
    /// 如果尝试覆盖内置块类型，返回 RegisterError::CannotOverrideBuiltin。
    ///
    /// # 设计说明
    /// - 只能为自定义块类型注册渲染器
    /// - 内置块类型（heading、paragraph 等）不能被覆盖
    /// - 多个渲染器可以注册到同一块类型，按优先级调用
    ///
    /// # 示例
    /// ```no_run
    /// use pajo::plugin::PluginApi;
    /// use pajo::core::RegisterError;
    ///
    /// fn register(api: &mut PluginApi) -> Result<(), RegisterError> {
    ///     // api.register_renderer("my_custom_block", Box::new(MyRenderer))
    ///     Ok(())
    /// }
    /// ```
    pub fn register_renderer(
        &mut self,
        block_type: &str,
        renderer: Box<dyn BlockRenderer>,
    ) -> Result<(), RegisterError> {
        self.renderers.register(block_type, renderer)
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
    /// use pajo::plugin::PluginApi;
    ///
    /// fn register(api: &mut PluginApi) {
    ///     // api.register_handler(Box::new(MyHandler));
    /// }
    /// ```
    pub fn register_handler(&mut self, handler: Box<dyn ResourceHandler>) {
        self.handlers.register(handler);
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
    /// use pajo::plugin::PluginApi;
    /// use pajo::event::EventType;
    ///
    /// fn subscribe(api: &mut PluginApi) {
    ///     // api.subscribe(EventType::BlockClick, Box::new(MyHandler));
    /// }
    /// ```
    pub fn subscribe(&mut self, event_type: EventType, handler: Box<dyn EventHandler>) {
        self.events.subscribe(event_type, self.plugin_id.clone(), handler);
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
        assert_eq!(registry.renderer_count(), 0);
    }

    #[test]
    fn test_renderer_registry_default() {
        let registry = RendererRegistry::default();
        assert_eq!(registry.renderer_count(), 0);
    }

    #[test]
    fn test_renderer_registry_register_builtin() {
        use crate::model::Block;
        use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

        /// 测试用渲染器
        struct TestRenderer(i32);
        impl TestRenderer {
            fn new(priority: i32) -> Self {
                Self(priority)
            }
        }
        impl BlockRenderer for TestRenderer {
            fn render(&self, _block: &Block, _ctx: &mut RenderContext) -> RenderResult {
                RenderResult::Ok
            }
            fn supports(&self, _block: &Block) -> bool {
                true
            }
            fn priority(&self) -> i32 {
                self.0
            }
        }

        let mut registry = RendererRegistry::new();

        // 尝试注册内置块类型应该失败
        let result = registry.register("heading", Box::new(TestRenderer::new(0)));
        assert!(result.is_err());
    }

    #[test]
    fn test_renderer_registry_clear() {
        let mut registry = RendererRegistry::new();
        registry.clear();
        assert_eq!(registry.renderer_count(), 0);
    }
}
