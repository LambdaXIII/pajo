//! 段落渲染器
//!
//! 本模块实现段落块（Paragraph）的渲染逻辑。

use pajo_core::model::{Block, Inline, ParagraphBlock, TextContent};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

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

    /// 渲染行内内容列表
    ///
    /// # 参数
    /// - `inlines`: 行内内容列表
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    fn render_inlines(&self, inlines: &[Inline], ui: &mut egui::Ui, theme: &crate::theme::Theme) {
        for inline in inlines {
            self.render_inline(inline, ui, theme);
        }
    }

    /// 渲染单个行内内容
    ///
    /// # 参数
    /// - `inline`: 行内内容
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    fn render_inline(&self, inline: &Inline, ui: &mut egui::Ui, theme: &crate::theme::Theme) {
        match inline {
            Inline::Text { content, .. } => {
                ui.label(egui::RichText::new(content).color(theme.colors.text_primary));
            }
            Inline::Strong(inlines) => {
                // 粗体文本
                let text = Inline::extract_plain_text(inlines);
                ui.label(
                    egui::RichText::new(text)
                        .strong()
                        .color(theme.colors.text_primary),
                );
            }
            Inline::Emphasis(inlines) => {
                // 斜体文本
                let text = Inline::extract_plain_text(inlines);
                ui.label(
                    egui::RichText::new(text)
                        .italics()
                        .color(theme.colors.text_primary),
                );
            }
            Inline::Code(code) => {
                // 行内代码
                ui.label(
                    egui::RichText::new(code)
                        .monospace()
                        .color(theme.colors.code_text)
                        .background_color(theme.colors.code_background),
                );
            }
            Inline::Link { text, target } => {
                // 链接
                let response = ui.hyperlink_to(
                    egui::RichText::new(text).color(theme.colors.link),
                    target,
                );
                let _ = response;
            }
            Inline::Image { alt, source } => {
                // 行内图片（简化处理，显示占位符）
                ui.label(
                    egui::RichText::new(format!("[图片: {}]", alt))
                        .color(theme.colors.text_secondary),
                );
                let _ = source;
            }
            Inline::Emoji(emoji) => {
                ui.label(emoji);
            }
            Inline::LineBreak => {
                ui.label("");
            }
            Inline::Strikethrough(inlines) => {
                let text = Inline::extract_plain_text(inlines);
                ui.label(
                    egui::RichText::new(text)
                        .strikethrough()
                        .color(theme.colors.text_primary),
                );
            }
            Inline::SoftBreak => {
                // 软换行，添加空格
                ui.label(" ");
            }
        }
    }
}

impl Default for ParagraphRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl ParagraphRenderer {
    /// 渲染段落块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    ///
    /// 渲染段落块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "paragraph" {
            return RenderResult::UseDefault;
        }

        // 通过 as_any() downcast 获取 ParagraphBlock
        let paragraph_block = match block.as_any().downcast_ref::<ParagraphBlock>() {
            Some(p) => p,
            None => {
                tracing::warn!("无法将块 downcast 为 ParagraphBlock");
                return RenderResult::UseDefault;
            }
        };

        let theme = ctx.concrete_theme().clone();
        let inlines = paragraph_block.inlines();

        egui::ScrollArea::horizontal()
            .id_salt(format!("paragraph_{}", block.id()))
            .show(ctx.egui_ui(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    self.render_inlines(inlines, ui, &theme);
                });
            });

        ctx.egui_ui().add_space(theme.spacing.paragraph_gap);

        RenderResult::Ok
    }

    /// 检查是否支持指定的块类型
    ///
    /// # 参数
    /// - `block_type_id`: 块类型标识
    ///
    /// # 返回值
    /// 如果支持该块类型，返回 `true`
    pub fn supports(&self, block_type_id: &str) -> bool {
        block_type_id == "paragraph"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paragraph_renderer_new() {
        let renderer = ParagraphRenderer::new();
        assert!(renderer.supports("paragraph"));
    }

    #[test]
    fn test_paragraph_renderer_supports() {
        let renderer = ParagraphRenderer::new();

        // 支持段落块
        assert!(renderer.supports("paragraph"));

        // 不支持标题块
        assert!(!renderer.supports("heading"));
        assert!(!renderer.supports("code"));
    }
}
