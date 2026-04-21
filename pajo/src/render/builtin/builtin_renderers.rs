//! 内置渲染器聚合结构
//!
//! 本模块定义 [`BuiltinRenderers`] 结构体，聚合所有内置渲染器。
//!
//! # 设计原则
//! - 内置渲染器不可覆盖，保证核心行为的稳定性
//! - 所有内置块类型都有对应的渲染器
//! - 渲染器按优先级排序

use pajo_core::model::Block;
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

use super::{
    AttachmentRenderer, CodeRenderer, DividerRenderer, ErrorRenderer, HeadingRenderer,
    ImageRenderer, ListRenderer, ParagraphRenderer, QuoteRenderer, TableRenderer,
};

/// 内置渲染器集合
///
/// 聚合所有内置块类型的渲染器。
///
/// # 设计说明
/// - 每个内置块类型有对应的渲染器
/// - 渲染器不可被插件覆盖
/// - 提供统一的渲染入口
///
/// # 示例
/// ```rust,ignore
/// use pajo::render::builtin::BuiltinRenderers;
///
/// let renderers = BuiltinRenderers::new();
/// // 使用 renderers.render(block, ctx) 渲染块
/// ```
#[derive(Debug, Clone)]
pub struct BuiltinRenderers {
    /// 标题渲染器
    heading: HeadingRenderer,
    /// 段落渲染器
    paragraph: ParagraphRenderer,
    /// 代码块渲染器
    code: CodeRenderer,
    /// 引用块渲染器
    quote: QuoteRenderer,
    /// 列表渲染器
    list: ListRenderer,
    /// 图片渲染器
    image: ImageRenderer,
    /// 表格渲染器
    table: TableRenderer,
    /// 分隔线渲染器
    divider: DividerRenderer,
    /// 附件渲染器
    attachment: AttachmentRenderer,
    /// 错误块渲染器
    error: ErrorRenderer,
}

impl BuiltinRenderers {
    /// 创建新的内置渲染器集合
    ///
    /// # 返回值
    /// 返回初始化后的渲染器集合
    pub fn new() -> Self {
        Self {
            heading: HeadingRenderer::new(),
            paragraph: ParagraphRenderer::new(),
            code: CodeRenderer::new(),
            quote: QuoteRenderer::new(),
            list: ListRenderer::new(),
            image: ImageRenderer::new(),
            table: TableRenderer::new(),
            divider: DividerRenderer::new(),
            attachment: AttachmentRenderer::new(),
            error: ErrorRenderer::new(),
        }
    }

    /// 渲染块
    ///
    /// 根据块类型调用对应的渲染器。
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        self.render_with_self(block, ctx, self)
    }

    /// 渲染块（带自身引用，用于递归渲染）
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    /// - `renderers`: 渲染器集合的引用（用于递归）
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render_with_self(
        &self,
        block: &dyn Block,
        ctx: &mut impl EguiRenderContext,
        renderers: &BuiltinRenderers,
    ) -> RenderResult {
        match block.block_type_id() {
            "heading" => self.heading.render(block, ctx),
            "paragraph" => self.paragraph.render(block, ctx),
            "code" => self.code.render(block, ctx),
            "quote" => self.quote.render_with_children(block, ctx, renderers),
            "list_item" => self.list.render_with_children(block, ctx, renderers),
            "image" => self.image.render(block, ctx),
            "table" => self.table.render(block, ctx),
            "divider" => self.divider.render(block, ctx),
            "attachment" => self.attachment.render(block, ctx),
            "error" => self.error.render(block, ctx),
            _ => {
                // 自定义块由插件渲染器处理
                RenderResult::UseDefault
            }
        }
    }

    /// 检查是否为内置块类型
    ///
    /// # 参数
    /// - `block`: 要检查的块
    ///
    /// # 返回值
    /// 如果是内置块类型，返回 `true`
    pub fn is_builtin(&self, block: &dyn Block) -> bool {
        matches!(block.block_type_id(),
            "heading" | "paragraph" | "code" | "quote" | "list_item" |
            "image" | "table" | "divider" | "attachment" | "error"
        )
    }

    /// 获取标题渲染器
    pub fn heading(&self) -> &HeadingRenderer {
        &self.heading
    }

    /// 获取段落渲染器
    pub fn paragraph(&self) -> &ParagraphRenderer {
        &self.paragraph
    }

    /// 获取代码块渲染器
    pub fn code(&self) -> &CodeRenderer {
        &self.code
    }

    /// 获取引用块渲染器
    pub fn quote(&self) -> &QuoteRenderer {
        &self.quote
    }

    /// 获取列表渲染器
    pub fn list(&self) -> &ListRenderer {
        &self.list
    }

    /// 获取图片渲染器
    pub fn image(&self) -> &ImageRenderer {
        &self.image
    }

    /// 获取表格渲染器
    pub fn table(&self) -> &TableRenderer {
        &self.table
    }

    /// 获取分隔线渲染器
    pub fn divider(&self) -> &DividerRenderer {
        &self.divider
    }

    /// 获取附件渲染器
    pub fn attachment(&self) -> &AttachmentRenderer {
        &self.attachment
    }

    /// 获取错误块渲染器
    pub fn error(&self) -> &ErrorRenderer {
        &self.error
    }
}

impl Default for BuiltinRenderers {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pajo_core::core::BlockId;
    use pajo_core::model::{Block, SourceInfo};
    use std::any::Any;

    /// 测试用的简单块实现
    struct TestBlock {
        id: BlockId,
        source: SourceInfo,
        type_id: &'static str,
    }

    impl TestBlock {
        fn new(source: SourceInfo, type_id: &'static str) -> Self {
            Self {
                id: BlockId::new(),
                source,
                type_id,
            }
        }
    }

    impl Block for TestBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn heading_level(&self) -> Option<u8> {
            None
        }

        fn block_type_id(&self) -> &'static str {
            self.type_id
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(TestBlock {
                id: self.id.clone(),
                source: self.source.clone(),
                type_id: self.type_id,
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("TestBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .field("type_id", &self.type_id)
                .finish()
        }
    }

    #[test]
    fn test_builtin_renderers_new() {
        let renderers = BuiltinRenderers::new();
        // 验证所有渲染器都已初始化
        assert!(renderers.heading().supports("heading"));
    }

    #[test]
    fn test_builtin_renderers_is_builtin() {
        let renderers = BuiltinRenderers::new();
        let source = SourceInfo::core("test.md", 1..2);

        // 内置块类型
        let heading_block = TestBlock::new(source.clone(), "heading");
        assert!(renderers.is_builtin(&heading_block));

        let paragraph_block = TestBlock::new(source.clone(), "paragraph");
        assert!(renderers.is_builtin(&paragraph_block));

        // 自定义块类型
        let custom_block = TestBlock::new(source, "custom_type");
        assert!(!renderers.is_builtin(&custom_block));
    }

    #[test]
    fn test_builtin_renderers_default() {
        let renderers = BuiltinRenderers::default();
        assert!(renderers.heading().supports("heading"));
    }
}
