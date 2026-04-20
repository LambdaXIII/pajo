//! 标题渲染器
//!
//! 本模块实现标题块（Heading）的渲染逻辑。

use pajo_core::model::{Block, HeadingBlock, Inline, TextContent};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 标题渲染器
///
/// 负责渲染 Heading 块类型。
///
/// # 渲染规则
/// - 根据标题级别（1-6）设置不同的字体大小
/// - 使用主题的标题颜色
/// - 添加适当的上下间距
///
/// # 字体大小
/// - H1: 2.0x 基础大小
/// - H2: 1.75x 基础大小
/// - H3: 1.5x 基础大小
/// - H4: 1.25x 基础大小
/// - H5: 1.125x 基础大小
/// - H6: 1.0x 基础大小
#[derive(Debug, Clone)]
pub struct HeadingRenderer;

impl HeadingRenderer {
    /// 创建新的标题渲染器
    pub fn new() -> Self {
        Self
    }

    /// 根据标题级别获取字体缩放比例
    ///
    /// # 参数
    /// - `level`: 标题级别 (1-6)
    ///
    /// # 返回值
    /// 返回字体缩放比例
    fn get_scale(&self, level: u8) -> f32 {
        match level {
            1 => 2.0,
            2 => 1.75,
            3 => 1.5,
            4 => 1.25,
            5 => 1.125,
            _ => 1.0,
        }
    }
}

impl Default for HeadingRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl HeadingRenderer {
    /// 渲染标题块
    ///
    /// # 参数
    /// - `block`: 要渲染的块（必须是标题块）
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "heading" {
            return RenderResult::UseDefault;
        }

        // 通过 as_any() downcast 获取 HeadingBlock
        let heading_block = match block.as_any().downcast_ref::<HeadingBlock>() {
            Some(h) => h,
            None => {
                tracing::warn!("无法将块 downcast 为 HeadingBlock");
                return RenderResult::UseDefault;
            }
        };

        let level = heading_block.level();
        let inlines = heading_block.inlines();
        let scale = self.get_scale(level);
        let theme = ctx.concrete_theme().clone();
        let font_size = theme.typography.base_size * scale;

        ctx.egui_ui().add_space(theme.spacing.heading_gap);

        // 渲染标题内容
        ctx.egui_ui().horizontal_wrapped(|ui| {
            for inline in inlines {
                self.render_heading_inline(inline, ui, &theme, font_size);
            }
        });

        ctx.egui_ui().add_space(theme.spacing.paragraph_gap);

        RenderResult::Ok
    }

    /// 渲染标题行内内容
    fn render_heading_inline(
        &self,
        inline: &Inline,
        ui: &mut egui::Ui,
        theme: &crate::theme::Theme,
        font_size: f32,
    ) {
        match inline {
            Inline::Text { content, .. } => {
                ui.label(
                    egui::RichText::new(content)
                        .size(font_size)
                        .strong()
                        .color(theme.colors.heading),
                );
            }
            Inline::Strong(inlines) => {
                let text = Inline::extract_plain_text(inlines);
                ui.label(
                    egui::RichText::new(text)
                        .size(font_size)
                        .strong()
                        .color(theme.colors.heading),
                );
            }
            Inline::Emphasis(inlines) => {
                let text = Inline::extract_plain_text(inlines);
                ui.label(
                    egui::RichText::new(text)
                        .size(font_size)
                        .italics()
                        .color(theme.colors.heading),
                );
            }
            Inline::Code(code) => {
                ui.label(
                    egui::RichText::new(code)
                        .size(font_size)
                        .monospace()
                        .color(theme.colors.code_text)
                        .background_color(theme.colors.code_background),
                );
            }
            Inline::Link { text, target } => {
                let response = ui.hyperlink_to(
                    egui::RichText::new(text)
                        .size(font_size)
                        .color(theme.colors.link),
                    target,
                );
                let _ = response;
            }
            Inline::Image { alt, source } => {
                ui.label(
                    egui::RichText::new(format!("[图片: {}]", alt))
                        .size(font_size)
                        .color(theme.colors.text_secondary),
                );
                let _ = source;
            }
            Inline::Emoji(emoji) => {
                ui.label(egui::RichText::new(emoji).size(font_size));
            }
            Inline::LineBreak => {
                ui.label("");
            }
            Inline::Strikethrough(inlines) => {
                let text = Inline::extract_plain_text(inlines);
                ui.label(
                    egui::RichText::new(text)
                        .size(font_size)
                        .strikethrough()
                        .color(theme.colors.heading),
                );
            }
            Inline::SoftBreak => {
                ui.label(" ");
            }
        }
    }

    /// 检查是否支持指定的块类型
    ///
    /// # 参数
    /// - `block_type_id`: 块类型标识
    ///
    /// # 返回值
    /// 如果支持该块类型，返回 `true`
    pub fn supports(&self, block_type_id: &str) -> bool {
        block_type_id == "heading"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heading_renderer_new() {
        let renderer = HeadingRenderer::new();
        assert!(renderer.supports("heading"));
    }

    #[test]
    fn test_heading_renderer_scale() {
        let renderer = HeadingRenderer::new();
        assert_eq!(renderer.get_scale(1), 2.0);
        assert_eq!(renderer.get_scale(2), 1.75);
        assert_eq!(renderer.get_scale(3), 1.5);
        assert_eq!(renderer.get_scale(4), 1.25);
        assert_eq!(renderer.get_scale(5), 1.125);
        assert_eq!(renderer.get_scale(6), 1.0);
        assert_eq!(renderer.get_scale(7), 1.0); // 超出范围默认为 1.0
    }

    #[test]
    fn test_heading_renderer_supports() {
        let renderer = HeadingRenderer::new();

        // 支持标题块
        assert!(renderer.supports("heading"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("code"));
    }
}
