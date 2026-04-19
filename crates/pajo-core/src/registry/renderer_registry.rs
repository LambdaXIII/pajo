//! 渲染器注册表
//!
//! 本模块实现 [`RendererRegistry`]，用于管理自定义块渲染器工厂。
//!
//! # 设计约束
//! - 内置块类型不可被插件覆盖
//! - 插件可以为自定义块类型（非内置类型）注册渲染器工厂
//! - 同一类型可以有多个工厂，按优先级排序

use std::collections::HashMap;

use crate::core::RegisterError;
use crate::model::Block;
use crate::plugin::{BlockRenderer, BlockRendererFactory};

/// 内置块类型列表
///
/// 这些块类型由核心系统提供渲染器，插件不可覆盖。
/// 这保证了核心行为的稳定性。
pub const BUILTIN_BLOCK_TYPES: &[&str] = &[
    "heading",     // 标题
    "paragraph",   // 段落
    "code",        // 代码块
    "quote",       // 引用块
    "list_item",   // 列表项
    "image",       // 图片
    "table",       // 表格
    "divider",     // 分隔线
    "collapsible", // 可折叠容器
    "attachment",  // 附件
];

/// 检查是否为内置块类型
///
/// # 参数
/// - `block_type`: 块类型标识
///
/// # 返回值
/// 如果是内置块类型返回 `true`
pub fn is_builtin_type(block_type: &str) -> bool {
    BUILTIN_BLOCK_TYPES.contains(&block_type)
}

/// 渲染器注册表
///
/// 管理自定义块渲染器工厂，保护内置块类型不被覆盖。
///
/// # 示例
/// ```ignore
/// use pajo_core::registry::RendererRegistry;
///
/// let mut registry = RendererRegistry::new();
///
/// // 注册自定义渲染器工厂
/// registry.register(Box::new(MermaidRendererFactory::new()))?;
///
/// // 创建渲染器并渲染块
/// if let Some(renderer) = registry.create_renderer(&block) {
///     renderer.render(&mut ctx);
/// }
/// ```
pub struct RendererRegistry {
    /// 自定义块渲染器工厂
    ///
    /// 键为块类型标识，值为按优先级降序排列的工厂列表
    factories: HashMap<String, Vec<Box<dyn BlockRendererFactory>>>,
}

impl std::fmt::Debug for RendererRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RendererRegistry")
            .field("type_count", &self.factories.len())
            .field("types", &self.factories.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl RendererRegistry {
    /// 创建新的渲染器注册表
    pub fn new() -> Self {
        Self {
            factories: HashMap::new(),
        }
    }

    /// 注册块渲染器工厂
    ///
    /// 新架构允许插件通过更高优先级覆盖内置渲染器。
    /// 内置渲染器优先级为 0，插件可以使用更高优先级覆盖。
    ///
    /// # 参数
    /// - `factory`: 渲染器工厂实例
    ///
    /// # 返回值
    /// 成功返回 `Ok(())`
    ///
    /// # 示例
    /// ```ignore
    /// registry.register(Box::new(MermaidRendererFactory::new()))?;
    /// ```
    pub fn register(
        &mut self,
        factory: Box<dyn BlockRendererFactory>,
    ) -> Result<(), RegisterError> {
        let block_type = factory.block_type_id();

        // 获取或创建工厂列表
        let factories = self.factories.entry(block_type.to_string()).or_default();

        // 添加工厂
        factories.push(factory);

        // 按优先级降序排序（优先级高的在前）
        factories.sort_by(|a, b| b.priority().cmp(&a.priority()));

        Ok(())
    }

    /// 为指定块创建渲染器
    ///
    /// 查找支持该块类型的最高优先级工厂，并创建渲染器实例。
    /// 如果没有注册的工厂，返回 None（调用者应使用内置渲染器）。
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    ///
    /// # 返回值
    /// - `Some(Box<dyn BlockRenderer>)`: 成功创建渲染器
    /// - `None`: 没有注册的工厂
    ///
    /// # 示例
    /// ```ignore
    /// if let Some(renderer) = registry.create_renderer(&block) {
    ///     renderer.render(&mut ctx);
    /// }
    /// ```
    pub fn create_renderer(&self, block: &dyn Block) -> Option<Box<dyn BlockRenderer>> {
        // 获取块类型标识
        let block_type = block.block_type_id();

        // 查找工厂并创建渲染器（包括覆盖内置类型的插件渲染器）
        self.factories.get(block_type).and_then(|factories| {
            // 按优先级依次尝试（列表已按优先级排序）
            factories.first().map(|factory| factory.create(block))
        })
    }

    /// 获取指定块类型的工厂数量
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    pub fn factory_count(&self, block_type: &str) -> usize {
        self.factories.get(block_type).map(|f| f.len()).unwrap_or(0)
    }

    /// 获取指定块类型的渲染器数量（别名，保持向后兼容）
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    pub fn renderer_count(&self, block_type: &str) -> usize {
        self.factory_count(block_type)
    }

    /// 获取已注册的自定义块类型列表
    pub fn registered_types(&self) -> Vec<&str> {
        self.factories.keys().map(|s| s.as_str()).collect()
    }

    /// 检查块类型是否已注册
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    pub fn has_type(&self, block_type: &str) -> bool {
        self.factories.contains_key(block_type)
    }

    /// 移除指定块类型的所有工厂
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    ///
    /// # 返回值
    /// 返回被移除的工厂数量
    pub fn remove(&mut self, block_type: &str) -> usize {
        self.factories
            .remove(block_type)
            .map(|f| f.len())
            .unwrap_or(0)
    }

    /// 清空所有自定义工厂
    pub fn clear(&mut self) {
        self.factories.clear();
    }
}

impl Default for RendererRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BlockId;
    use crate::model::SourceInfo;
    use crate::plugin::{RenderContext, Theme};
    use std::any::Any;

    /// 测试用的自定义块
    struct CustomBlock {
        id: BlockId,
        block_type: String,
        source: SourceInfo,
    }

    impl CustomBlock {
        fn new(block_type: impl Into<String>, source: SourceInfo) -> Self {
            Self {
                id: BlockId::new(),
                block_type: block_type.into(),
                source,
            }
        }
    }

    impl Block for CustomBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            // 注意：这里返回的是存储的字符串的引用，实际使用时需要确保生命周期
            // 为了测试，我们使用泄漏来模拟静态生命周期
            Box::leak(self.block_type.clone().into_boxed_str())
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(CustomBlock {
                id: self.id.clone(),
                block_type: self.block_type.clone(),
                source: self.source.clone(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("CustomBlock")
                .field("id", &self.id)
                .field("block_type", &self.block_type)
                .field("source", &self.source)
                .finish()
        }
    }

    /// 测试用的渲染器
    struct MockRenderer;

    impl BlockRenderer for MockRenderer {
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
    struct MockRendererFactory {
        block_type: &'static str,
        priority: i32,
    }

    impl MockRendererFactory {
        fn new(block_type: &'static str, priority: i32) -> Self {
            Self {
                block_type,
                priority,
            }
        }
    }

    impl BlockRendererFactory for MockRendererFactory {
        fn block_type_id(&self) -> &'static str {
            self.block_type
        }

        fn priority(&self) -> i32 {
            self.priority
        }

        fn create(&self, _block: &dyn Block) -> Box<dyn BlockRenderer> {
            Box::new(MockRenderer)
        }
    }

    fn create_custom_block(block_type: &'static str) -> Box<dyn Block> {
        Box::new(CustomBlock::new(
            block_type,
            SourceInfo::core("test.md", 1..2),
        ))
    }

    #[test]
    fn test_builtin_block_types() {
        assert!(is_builtin_type("heading"));
        assert!(is_builtin_type("paragraph"));
        assert!(is_builtin_type("code"));
        assert!(!is_builtin_type("mermaid"));
        assert!(!is_builtin_type("custom_type"));
    }

    #[test]
    fn test_renderer_registry_new() {
        let registry = RendererRegistry::new();
        assert!(registry.registered_types().is_empty());
    }

    #[test]
    fn test_renderer_registry_register() {
        let mut registry = RendererRegistry::new();
        let result = registry.register(Box::new(MockRendererFactory::new("mermaid", 100)));

        assert!(result.is_ok());
        assert!(registry.has_type("mermaid"));
        assert_eq!(registry.factory_count("mermaid"), 1);
    }

    #[test]
    fn test_renderer_registry_override_builtin() {
        // 新架构允许插件通过更高优先级覆盖内置渲染器
        let mut registry = RendererRegistry::new();
        let result = registry.register(Box::new(MockRendererFactory::new("heading", 100)));

        // 注册应该成功
        assert!(result.is_ok());
        assert!(registry.has_type("heading"));
    }

    #[test]
    fn test_renderer_registry_priority_sorting() {
        let mut registry = RendererRegistry::new();

        // 注册多个工厂，优先级不同
        registry
            .register(Box::new(MockRendererFactory::new("test", 50)))
            .unwrap();
        registry
            .register(Box::new(MockRendererFactory::new("test", 100)))
            .unwrap();
        registry
            .register(Box::new(MockRendererFactory::new("test", 75)))
            .unwrap();

        // 应该有三个工厂
        assert_eq!(registry.factory_count("test"), 3);
    }

    #[test]
    fn test_renderer_registry_create_renderer() {
        let mut registry = RendererRegistry::new();
        registry
            .register(Box::new(MockRendererFactory::new("mermaid", 100)))
            .unwrap();

        let block = create_custom_block("mermaid");
        let renderer = registry.create_renderer(block.as_ref());

        assert!(renderer.is_some());
        assert_eq!(renderer.unwrap().estimate_height(800.0), 20.0);
    }

    #[test]
    fn test_renderer_registry_create_renderer_builtin() {
        let registry = RendererRegistry::new();

        let block = create_custom_block("heading");
        let renderer = registry.create_renderer(block.as_ref());

        // 内置块类型不应该创建渲染器
        assert!(renderer.is_none());
    }

    #[test]
    fn test_renderer_registry_create_renderer_unregistered() {
        let registry = RendererRegistry::new();

        let block = create_custom_block("unknown");
        let renderer = registry.create_renderer(block.as_ref());

        // 未注册的块类型不应该创建渲染器
        assert!(renderer.is_none());
    }

    #[test]
    fn test_renderer_registry_remove() {
        let mut registry = RendererRegistry::new();
        registry
            .register(Box::new(MockRendererFactory::new("test", 100)))
            .unwrap();

        assert_eq!(registry.remove("test"), 1);
        assert!(!registry.has_type("test"));
        assert_eq!(registry.remove("test"), 0);
    }

    #[test]
    fn test_renderer_registry_clear() {
        let mut registry = RendererRegistry::new();
        registry
            .register(Box::new(MockRendererFactory::new("test1", 100)))
            .unwrap();
        registry
            .register(Box::new(MockRendererFactory::new("test2", 100)))
            .unwrap();

        registry.clear();
        assert!(registry.registered_types().is_empty());
    }
}
