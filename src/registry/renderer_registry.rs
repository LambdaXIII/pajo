//! 渲染器注册表
//!
//! 本模块实现 [`RendererRegistry`]，用于管理自定义块渲染器。
//!
//! # 设计约束
//! - 内置块类型不可被插件覆盖
//! - 插件只能为 `BlockKind::Custom` 类型注册渲染器
//! - 同一类型可以有多个渲染器，按优先级排序

use std::collections::HashMap;

use crate::core::RegisterError;
use crate::model::Block;
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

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
/// 管理自定义块渲染器，保护内置块类型不被覆盖。
///
/// # 示例
/// ```ignore
/// use pajo::registry::RendererRegistry;
///
/// let mut registry = RendererRegistry::new();
///
/// // 注册自定义渲染器
/// registry.register("mermaid", Box::new(MermaidRenderer::new()))?;
///
/// // 渲染块
/// let result = registry.render(&block, &mut ctx);
/// ```
pub struct RendererRegistry {
    /// 自定义块渲染器
    ///
    /// 键为块类型标识，值为按优先级降序排列的渲染器列表
    custom_renderers: HashMap<String, Vec<Box<dyn BlockRenderer>>>,
}

impl std::fmt::Debug for RendererRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RendererRegistry")
            .field("type_count", &self.custom_renderers.len())
            .field("types", &self.custom_renderers.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl RendererRegistry {
    /// 创建新的渲染器注册表
    pub fn new() -> Self {
        Self {
            custom_renderers: HashMap::new(),
        }
    }

    /// 注册自定义块渲染器
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    /// - `renderer`: 渲染器实例
    ///
    /// # 返回值
    /// 成功返回 `Ok(())`
    ///
    /// # 错误
    /// - `RegisterError::CannotOverrideBuiltin`: 尝试覆盖内置块类型
    ///
    /// # 示例
    /// ```ignore
    /// registry.register("mermaid", Box::new(MermaidRenderer::new()))?;
    /// ```
    pub fn register(
        &mut self,
        block_type: &str,
        renderer: Box<dyn BlockRenderer>,
    ) -> Result<(), RegisterError> {
        // 检查是否为内置类型
        if is_builtin_type(block_type) {
            return Err(RegisterError::CannotOverrideBuiltin(block_type.to_string()));
        }

        // 获取或创建渲染器列表
        let renderers = self
            .custom_renderers
            .entry(block_type.to_string())
            .or_default();

        // 添加渲染器
        renderers.push(renderer);

        // 按优先级降序排序（优先级高的在前）
        renderers.sort_by(|a, b| b.priority().cmp(&a.priority()));

        Ok(())
    }

    /// 渲染块
    ///
    /// 对于自定义块，查找注册的渲染器并调用。
    /// 对于内置块，返回 `RenderResult::UseDefault`，由调用者处理。
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// - `RenderResult::Ok`: 渲染成功
    /// - `RenderResult::UseDefault`: 使用默认渲染（内置块或无渲染器）
    /// - `RenderResult::Error`: 渲染错误
    ///
    /// # 示例
    /// ```ignore
    /// let result = registry.render(&block, &mut ctx);
    /// match result {
    ///     RenderResult::Ok => { /* 渲染成功 */ }
    ///     RenderResult::UseDefault => { /* 使用默认渲染 */ }
    ///     RenderResult::Error => { /* 处理错误 */ }
    /// }
    /// ```
    pub fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        // 检查是否为自定义块
        match &block.kind {
            crate::model::BlockKind::Custom { block_type, .. } => {
                // 查找自定义渲染器
                if let Some(renderers) = self.custom_renderers.get(block_type) {
                    // 按优先级依次尝试
                    for renderer in renderers {
                        if renderer.supports(block) {
                            let result = renderer.render(block, ctx);
                            // 如果渲染器返回非 UseDefault，则返回该结果
                            if result != RenderResult::UseDefault {
                                return result;
                            }
                        }
                    }
                }

                // 没有找到合适的渲染器，返回 UseDefault
                // 调用者可以显示占位符或错误信息
                RenderResult::UseDefault
            }
            // 内置块类型，返回 UseDefault
            _ => RenderResult::UseDefault,
        }
    }

    /// 获取指定块类型的渲染器数量
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    pub fn renderer_count(&self, block_type: &str) -> usize {
        self.custom_renderers
            .get(block_type)
            .map(|r| r.len())
            .unwrap_or(0)
    }

    /// 获取已注册的自定义块类型列表
    pub fn registered_types(&self) -> Vec<&str> {
        self.custom_renderers
            .keys()
            .map(|s| s.as_str())
            .collect()
    }

    /// 检查块类型是否已注册
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    pub fn has_type(&self, block_type: &str) -> bool {
        self.custom_renderers.contains_key(block_type)
    }

    /// 移除指定块类型的所有渲染器
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    ///
    /// # 返回值
    /// 返回被移除的渲染器数量
    pub fn remove(&mut self, block_type: &str) -> usize {
        self.custom_renderers
            .remove(block_type)
            .map(|r| r.len())
            .unwrap_or(0)
    }

    /// 清空所有自定义渲染器
    pub fn clear(&mut self) {
        self.custom_renderers.clear();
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
    use crate::model::{BlockKind, SourceInfo};

    /// 测试用的渲染器
    struct MockRenderer {
        priority: i32,
        supports_result: bool,
        render_result: RenderResult,
    }

    impl MockRenderer {
        fn new(priority: i32) -> Self {
            Self {
                priority,
                supports_result: true,
                render_result: RenderResult::Ok,
            }
        }

        fn with_supports(mut self, supports: bool) -> Self {
            self.supports_result = supports;
            self
        }

        fn with_render_result(mut self, result: RenderResult) -> Self {
            self.render_result = result;
            self
        }
    }

    impl BlockRenderer for MockRenderer {
        fn priority(&self) -> i32 {
            self.priority
        }

        fn supports(&self, _block: &Block) -> bool {
            self.supports_result
        }

        fn render(&self, _block: &Block, _ctx: &mut RenderContext) -> RenderResult {
            self.render_result.clone()
        }
    }

    fn create_custom_block(block_type: &str) -> Block {
        Block::new(
            BlockKind::custom(block_type, serde_json::json!({})),
            SourceInfo::core("test.md", 1..2),
        )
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
        let result = registry.register("mermaid", Box::new(MockRenderer::new(100)));

        assert!(result.is_ok());
        assert!(registry.has_type("mermaid"));
        assert_eq!(registry.renderer_count("mermaid"), 1);
    }

    #[test]
    fn test_renderer_registry_cannot_override_builtin() {
        let mut registry = RendererRegistry::new();
        let result = registry.register("heading", Box::new(MockRenderer::new(100)));

        assert!(matches!(
            result,
            Err(RegisterError::CannotOverrideBuiltin(_))
        ));
        assert!(!registry.has_type("heading"));
    }

    #[test]
    fn test_renderer_registry_priority_sorting() {
        let mut registry = RendererRegistry::new();

        // 注册多个渲染器，优先级不同
        registry
            .register("test", Box::new(MockRenderer::new(50)))
            .unwrap();
        registry
            .register("test", Box::new(MockRenderer::new(100)))
            .unwrap();
        registry
            .register("test", Box::new(MockRenderer::new(75)))
            .unwrap();

        // 应该有三个渲染器
        assert_eq!(registry.renderer_count("test"), 3);
    }

    #[test]
    fn test_renderer_registry_remove() {
        let mut registry = RendererRegistry::new();
        registry
            .register("test", Box::new(MockRenderer::new(100)))
            .unwrap();

        assert_eq!(registry.remove("test"), 1);
        assert!(!registry.has_type("test"));
        assert_eq!(registry.remove("test"), 0);
    }

    #[test]
    fn test_renderer_registry_clear() {
        let mut registry = RendererRegistry::new();
        registry
            .register("test1", Box::new(MockRenderer::new(100)))
            .unwrap();
        registry
            .register("test2", Box::new(MockRenderer::new(100)))
            .unwrap();

        registry.clear();
        assert!(registry.registered_types().is_empty());
    }
}
