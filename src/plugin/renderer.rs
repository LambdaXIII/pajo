//! 块渲染器 trait 定义
//!
//! 本模块定义了块渲染器的核心接口 BlockRenderer、渲染上下文 RenderContext 和渲染结果 RenderResult。
//!
//! # 设计说明
//! BlockRenderer 是所有块渲染器必须实现的 trait，用于将 Block 渲染到 UI。
//!
//! # 重要约束
//! 内置块类型（Heading、Paragraph 等）使用内置渲染器，不可覆盖。
//! 插件只能为 BlockKind::Custom 注册渲染器。

use crate::core::BlockId;
use crate::model::Block;

/// 渲染结果
///
/// 表示块渲染操作的返回结果。
///
/// # 变体说明
/// - `Ok`: 渲染成功，停止处理
/// - `Continue`: 渲染成功，继续处理子元素
/// - `UseDefault`: 使用默认渲染器
/// - `Error`: 渲染失败
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderResult {
    /// 渲染成功
    ///
    /// 表示渲染已完成，不需要进一步处理。
    Ok,

    /// 渲染成功，继续处理子元素
    ///
    /// 表示当前块已渲染，但需要继续处理其子元素。
    /// 适用于包含嵌套块的块类型（如 Quote、ListItem）。
    Continue,

    /// 使用默认渲染器
    ///
    /// 表示当前渲染器无法处理此块，应该使用默认渲染器。
    /// 用于实现渲染器链：当自定义渲染器不支持时，回退到默认渲染器。
    UseDefault,

    /// 渲染失败
    ///
    /// 表示渲染过程中发生错误。
    /// 包含错误信息字符串。
    Error(String),
}

impl RenderResult {
    /// 创建成功的渲染结果
    pub fn ok() -> Self {
        Self::Ok
    }

    /// 创建继续处理的渲染结果
    pub fn continue_processing() -> Self {
        Self::Continue
    }

    /// 使用默认渲染器
    pub fn use_default() -> Self {
        Self::UseDefault
    }

    /// 创建错误的渲染结果
    ///
    /// # 参数
    /// - `message`: 错误信息
    pub fn error(message: impl Into<String>) -> Self {
        Self::Error(message.into())
    }

    /// 检查是否成功
    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok | Self::Continue)
    }

    /// 检查是否需要使用默认渲染器
    pub fn should_use_default(&self) -> bool {
        matches!(self, Self::UseDefault)
    }

    /// 检查是否为错误
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error(_))
    }
}

/// 渲染上下文
///
/// 提供渲染过程中的上下文信息。
///
/// # 设计说明
/// RenderContext 提供了渲染器需要的所有上下文信息：
/// - `ui`: egui UI 上下文，用于实际渲染
/// - 当前块 ID
/// - 文档引用（用于访问其他块）
/// - 主题引用（用于获取颜色、字体等）
///
/// # 使用示例
/// ```no_run
/// use pajo::plugin::RenderContext;
/// use pajo::model::Document;
/// use pajo::theme::Theme;
/// use pajo::core::BlockId;
///
/// fn render_block(ctx: &mut RenderContext) {
///     // 获取当前块 ID
///     let block_id = ctx.current_block_id.clone();
///
///     // 访问文档
///     if let Some(block) = ctx.document.find_block(&block_id) {
///         // 处理块
///     }
///
///     // 访问主题
///     let colors = &ctx.theme.colors;
///
///     // 使用 UI 上下文
///     ctx.ui.label("Hello");
/// }
/// ```
pub struct RenderContext<'a> {
    /// egui UI 上下文
    pub ui: &'a mut egui::Ui,

    /// 当前块 ID
    pub current_block_id: BlockId,

    /// 文档引用
    pub document: &'a crate::model::Document,

    /// 主题引用
    pub theme: &'a crate::theme::Theme,
}

impl<'a> RenderContext<'a> {
    /// 创建新的渲染上下文
    ///
    /// # 参数
    /// - `ui`: egui UI 上下文
    /// - `current_block_id`: 当前块 ID
    /// - `document`: 文档引用
    /// - `theme`: 主题引用
    ///
    /// # 示例
    /// ```no_run
    /// use pajo::plugin::RenderContext;
    /// use pajo::model::Document;
    /// use pajo::theme::Theme;
    /// use pajo::core::BlockId;
    ///
    /// let doc = Document::welcome();
    /// let theme = Theme::light();
    /// // let ctx = RenderContext::new(ui, BlockId::new(), &doc, &theme);
    /// ```
    pub fn new(
        ui: &'a mut egui::Ui,
        current_block_id: BlockId,
        document: &'a crate::model::Document,
        theme: &'a crate::theme::Theme,
    ) -> Self {
        Self {
            ui,
            current_block_id,
            document,
            theme,
        }
    }

    /// 查找当前块
    ///
    /// # 返回值
    /// 返回当前块的引用，如果未找到则返回 None。
    pub fn current_block(&self) -> Option<&Block> {
        self.document.find_block(&self.current_block_id)
    }
}

/// 块渲染器 trait
///
/// 所有块渲染器必须实现此 trait，用于将 Block 渲染到 UI。
///
/// # 线程安全
/// BlockRenderer 必须实现 Send 和 Sync，以支持多线程渲染。
///
/// # 重要约束
/// 内置块类型（Heading、Paragraph 等）使用内置渲染器，不可覆盖。
/// 插件只能为 BlockKind::Custom 注册渲染器。
///
/// # 设计说明
/// - `render`: 渲染块的核心方法
/// - `supports`: 检查是否支持渲染指定块
/// - `priority`: 渲染器优先级（数值越大优先级越高）
///
/// # 示例
/// ```no_run
/// use pajo::plugin::{BlockRenderer, RenderContext, RenderResult};
/// use pajo::model::Block;
///
/// struct CustomBlockRenderer;
///
/// impl BlockRenderer for CustomBlockRenderer {
///     fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
///         // 渲染逻辑...
///         RenderResult::ok()
///     }
///
///     fn supports(&self, block: &Block) -> bool {
///         // 只支持特定类型的自定义块
///         matches!(
///             &block.kind,
///             pajo::model::BlockKind::Custom { block_type, .. } if block_type == "my_custom_type"
///         )
///     }
///
///     fn priority(&self) -> i32 {
///         10  // 高优先级
///     }
/// }
/// ```
pub trait BlockRenderer: Send + Sync {
    /// 渲染块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果。
    ///
    /// # 设计说明
    /// - 渲染器应该检查块类型，如果不支持则返回 RenderResult::UseDefault
    /// - 渲染器可以通过 ctx 访问文档和主题
    /// - 渲染器不应该直接修改块数据
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult;

    /// 检查是否支持渲染指定块
    ///
    /// # 参数
    /// - `block`: 要检查的块
    ///
    /// # 返回值
    /// 如果支持渲染此块，返回 true。
    ///
    /// # 设计说明
    /// 此方法用于快速过滤，避免对每个块都调用 render 方法。
    /// 渲染器应该在此方法中检查块类型。
    fn supports(&self, block: &Block) -> bool;

    /// 渲染器优先级
    ///
    /// # 返回值
    /// 返回优先级数值，数值越大优先级越高。
    ///
    /// # 设计说明
    /// - 默认优先级为 0
    /// - 当多个渲染器支持同一块类型时，优先级高的渲染器先被调用
    /// - 如果高优先级渲染器返回 UseDefault，则调用下一个渲染器
    fn priority(&self) -> i32 {
        0
    }
}

/// 内置块类型列表
///
/// 这些块类型使用内置渲染器，插件不能覆盖。
pub const BUILTIN_BLOCK_TYPES: &[&str] = &[
    "heading",
    "paragraph",
    "code",
    "quote",
    "list_item",
    "image",
    "table",
    "divider",
    "collapsible",
    "attachment",
];

/// 检查是否为内置块类型
///
/// # 参数
/// - `block_type`: 块类型标识
///
/// # 返回值
/// 如果是内置块类型，返回 true。
pub fn is_builtin_block_type(block_type: &str) -> bool {
    BUILTIN_BLOCK_TYPES.contains(&block_type)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::PluginId;
    use crate::model::block::{BlockKind, SourceInfo};
    use crate::model::Document;

    /// 测试渲染器
    struct TestRenderer {
        priority: i32,
    }

    impl TestRenderer {
        fn new(priority: i32) -> Self {
            Self { priority }
        }
    }

    impl BlockRenderer for TestRenderer {
        fn render(&self, _block: &Block, _ctx: &mut RenderContext) -> RenderResult {
            RenderResult::ok()
        }

        fn supports(&self, block: &Block) -> bool {
            block.kind.is_custom()
        }

        fn priority(&self) -> i32 {
            self.priority
        }
    }

    fn create_test_block() -> Block {
        Block::new(
            BlockKind::custom("test_type", serde_json::json!({"key": "value"})),
            SourceInfo::core("test.md", 1..2),
        )
    }

    fn create_test_document() -> Document {
        let source = crate::model::document::Source::single("test.md");
        Document::new(source, vec![create_test_block()])
    }

    #[test]
    fn test_render_result_ok() {
        let result = RenderResult::ok();
        assert!(result.is_ok());
        assert!(!result.should_use_default());
        assert!(!result.is_error());
    }

    #[test]
    fn test_render_result_continue() {
        let result = RenderResult::continue_processing();
        assert!(result.is_ok());
        assert!(!result.should_use_default());
        assert!(!result.is_error());
    }

    #[test]
    fn test_render_result_use_default() {
        let result = RenderResult::use_default();
        assert!(!result.is_ok());
        assert!(result.should_use_default());
        assert!(!result.is_error());
    }

    #[test]
    fn test_render_result_error() {
        let result = RenderResult::error("Test error");
        assert!(!result.is_ok());
        assert!(!result.should_use_default());
        assert!(result.is_error());
    }

    #[test]
    fn test_block_renderer() {
        let renderer = TestRenderer::new(10);
        let block = create_test_block();

        assert!(renderer.supports(&block));
        assert_eq!(renderer.priority(), 10);
    }

    #[test]
    fn test_is_builtin_block_type() {
        assert!(is_builtin_block_type("heading"));
        assert!(is_builtin_block_type("paragraph"));
        assert!(is_builtin_block_type("code"));
        assert!(!is_builtin_block_type("custom_type"));
        assert!(!is_builtin_block_type("my_plugin_block"));
    }
}
