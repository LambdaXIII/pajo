//! 内置渲染器聚合结构
//!
//! 本模块定义 [`BuiltinRenderers`] 结构体，聚合所有内置渲染器。
//!
//! # 设计原则
//! - 内置渲染器不可覆盖，保证核心行为的稳定性
//! - 所有内置块类型都有对应的渲染器
//! - 渲染器按优先级排序

use crate::model::{Block, BlockKind};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

use super::{
    AttachmentRenderer, CodeRenderer, CollapsibleRenderer, DividerRenderer, HeadingRenderer,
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
    /// 可折叠容器渲染器
    collapsible: CollapsibleRenderer,
    /// 附件渲染器
    attachment: AttachmentRenderer,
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
            collapsible: CollapsibleRenderer::new(),
            attachment: AttachmentRenderer::new(),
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
    pub fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        match &block.kind {
            BlockKind::Heading { .. } => self.heading.render(block, ctx),
            BlockKind::Paragraph { .. } => self.paragraph.render(block, ctx),
            BlockKind::Code { .. } => self.code.render(block, ctx),
            BlockKind::Quote { .. } => self.quote.render(block, ctx),
            BlockKind::ListItem { .. } => self.list.render(block, ctx),
            BlockKind::Image { .. } => self.image.render(block, ctx),
            BlockKind::Table { .. } => self.table.render(block, ctx),
            BlockKind::Divider => self.divider.render(block, ctx),
            BlockKind::Collapsible { .. } => self.collapsible.render(block, ctx),
            BlockKind::Attachment { .. } => self.attachment.render(block, ctx),
            BlockKind::Custom { .. } => {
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
    pub fn is_builtin(&self, block: &Block) -> bool {
        !matches!(block.kind, BlockKind::Custom { .. })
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

    /// 获取可折叠容器渲染器
    pub fn collapsible(&self) -> &CollapsibleRenderer {
        &self.collapsible
    }

    /// 获取附件渲染器
    pub fn attachment(&self) -> &AttachmentRenderer {
        &self.attachment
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

    #[test]
    fn test_builtin_renderers_new() {
        let renderers = BuiltinRenderers::new();
        // 验证所有渲染器都已初始化
        assert!(renderers.heading().supports(&Block::new(
            BlockKind::h1(crate::model::Inline::text("Test")),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_builtin_renderers_is_builtin() {
        let renderers = BuiltinRenderers::new();
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 内置块类型
        let heading_block = Block::new(BlockKind::h1(crate::model::Inline::text("Title")), source.clone());
        assert!(renderers.is_builtin(&heading_block));

        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source.clone(),
        );
        assert!(renderers.is_builtin(&paragraph_block));

        // 自定义块类型
        let custom_block = Block::new(
            BlockKind::custom("custom_type", serde_json::json!({})),
            source,
        );
        assert!(!renderers.is_builtin(&custom_block));
    }

    #[test]
    fn test_builtin_renderers_default() {
        let renderers = BuiltinRenderers::default();
        assert!(renderers.heading().supports(&Block::new(
            BlockKind::h1(crate::model::Inline::text("Test")),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }
}
