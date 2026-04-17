//! 段落渲染器
//!
//! 本模块实现段落块（Paragraph）的渲染逻辑。

use crate::model::{Block, BlockKind, Inline, Span};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

/// 段落渲染器
///
/// 负责渲染 Paragraph 块类型。
///
/// # 渲染规则
/// - 渲染行内内容，支持富文本格式
/// - 使用主题的文本颜色
/// - 添加适当的段落间距
///
/// # 支持的行内格式
/// - 纯文本
/// - 强调（斜体）
/// - 加粗
/// - 行内代码
/// - 链接
/// - 图片
/// - 附件引用
#[derive(Debug, Clone)]
pub struct ParagraphRenderer;

impl ParagraphRenderer {
    /// 创建新的段落渲染器
    pub fn new() -> Self {
        Self
    }

    /// 渲染行内内容
    ///
    /// # 参数
    /// - `inline`: 行内内容
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    fn render_inline(&self, inline: &Inline, ui: &mut egui::Ui, theme: &crate::theme::Theme) {
        for span in &inline.spans {
            self.render_span(span, ui, theme);
        }
    }

    /// 渲染单个行内片段
    ///
    /// # 参数
    /// - `span`: 行内片段
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    fn render_span(&self, span: &Span, ui: &mut egui::Ui, theme: &crate::theme::Theme) {
        match span {
            Span::Text(text) => {
                ui.label(egui::RichText::new(text).color(theme.colors.text_primary));
            }
            Span::Emphasis(inner) => {
                // 斜体文本
                for inner_span in &inner.spans {
                    if let Span::Text(text) = inner_span {
                        ui.label(
                            egui::RichText::new(text)
                                .italics()
                                .color(theme.colors.text_primary),
                        );
                    } else {
                        // 递归处理嵌套格式
                        self.render_span(inner_span, ui, theme);
                    }
                }
            }
            Span::Strong(inner) => {
                // 粗体文本
                for inner_span in &inner.spans {
                    if let Span::Text(text) = inner_span {
                        ui.label(
                            egui::RichText::new(text)
                                .strong()
                                .color(theme.colors.text_primary),
                        );
                    } else {
                        // 递归处理嵌套格式
                        self.render_span(inner_span, ui, theme);
                    }
                }
            }
            Span::Code(code) => {
                // 行内代码
                ui.label(
                    egui::RichText::new(code)
                        .monospace()
                        .color(theme.colors.code_text)
                        .background_color(theme.colors.code_background),
                );
            }
            Span::Link { text, target } => {
                // 链接
                let url = match target {
                    crate::model::LinkTarget::External(url) => url.clone(),
                    crate::model::LinkTarget::Internal(block_id) => {
                        format!("internal:{}", block_id)
                    }
                    crate::model::LinkTarget::File(path) => {
                        format!("file:{}", path.display())
                    }
                };
                ui.hyperlink_to(
                    egui::RichText::new(text).color(theme.colors.link),
                    url,
                );
            }
            Span::Image { source, alt } => {
                // 行内图片（简化处理，显示占位符）
                let _ = source;
                ui.label(
                    egui::RichText::new(format!("[图片: {}]", alt))
                        .color(theme.colors.text_secondary),
                );
            }
            Span::AttachmentRef { text, attachment } => {
                // 附件引用
                let _ = attachment;
                ui.label(
                    egui::RichText::new(format!("[附件: {}]", text))
                        .color(theme.colors.link),
                );
            }
        }
    }
}

impl Default for ParagraphRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockRenderer for ParagraphRenderer {
    /// 渲染段落块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Paragraph { content } = &block.kind {
            let theme = ctx.theme;

            // 使用水平布局渲染行内内容
            egui::ScrollArea::horizontal()
                .id_salt(format!("paragraph_{}", block.id))
                .show(ctx.ui, |ui| {
                    self.render_inline(content, ui, theme);
                });

            // 添加段落间距
            ctx.ui.add_space(theme.spacing.paragraph_gap);

            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }

    /// 检查是否支持渲染此块
    ///
    /// # 参数
    /// - `block`: 要检查的块
    ///
    /// # 返回值
    /// 如果是 Paragraph 块，返回 `true`
    fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Paragraph { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paragraph_renderer_new() {
        let renderer = ParagraphRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Test")),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_paragraph_renderer_supports() {
        let renderer = ParagraphRenderer::new();
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source.clone(),
        );
        assert!(renderer.supports(&paragraph_block));

        // 不支持标题块
        let heading_block = Block::new(BlockKind::h1(crate::model::Inline::text("Title")), source);
        assert!(!renderer.supports(&heading_block));
    }
}
