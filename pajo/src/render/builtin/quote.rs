//! 引用块渲染器
//!
//! 本模块实现引用块（Quote）的渲染逻辑。

use pajo_core::model::{Block, BlockKind};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 引用块渲染器
///
/// 负责渲染 Quote 块类型。
///
/// # 渲染规则
/// - 左侧显示竖线边框
/// - 使用主题的表面色作为背景
/// - 缩进嵌套内容
/// - 递归渲染嵌套块
///
/// # 设计说明
/// 引用块可以包含任意类型的嵌套块，
/// 渲染器需要递归处理这些嵌套块。
#[derive(Debug, Clone)]
pub struct QuoteRenderer;

impl QuoteRenderer {
    /// 创建新的引用块渲染器
    pub fn new() -> Self {
        Self
    }

    /// 引用块左侧边框宽度
    const BORDER_WIDTH: f32 = 4.0;

    /// 引用块内边距
    const PADDING: f32 = 12.0;

    /// 引用块圆角半径
    const ROUNDING: f32 = 4.0;
}

impl Default for QuoteRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl QuoteRenderer {
    pub fn render(&self, block: &Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        if let BlockKind::Quote { content } = &block.kind {
            let theme = ctx.concrete_theme().clone();

            egui::Frame::none()
                .fill(theme.colors.surface)
                .inner_margin(egui::vec2(Self::PADDING, Self::PADDING * 0.5))
                .rounding(Self::ROUNDING)
                .show(ctx.egui_ui(), |ui| {
                    let rect = ui.available_rect_before_wrap();
                    let border_rect = egui::Rect::from_min_size(
                        rect.min,
                        egui::vec2(Self::BORDER_WIDTH, rect.height()),
                    );
                    ui.painter().rect_filled(
                        border_rect,
                        0.0,
                        theme.colors.text_secondary,
                    );

                    ui.add_space(Self::BORDER_WIDTH + Self::PADDING);

                    for nested_block in content {
                        match &nested_block.kind {
                            BlockKind::Paragraph { content } => {
                                ui.label(content.as_plain_text());
                            }
                            BlockKind::Heading { content, level } => {
                                let text = content.as_plain_text();
                                let size = theme.typography.base_size
                                    * match level {
                                        1 => 2.0,
                                        2 => 1.75,
                                        3 => 1.5,
                                        4 => 1.25,
                                        5 => 1.125,
                                        _ => 1.0,
                                    };
                                ui.label(
                                    egui::RichText::new(text)
                                        .size(size)
                                        .strong()
                                        .color(theme.colors.heading),
                                );
                            }
                            _ => {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "[嵌套块: {:?}]",
                                        nested_block.kind
                                    ))
                                    .color(theme.colors.text_secondary),
                                );
                            }
                        }
                    }
                });

            ctx.egui_ui().add_space(theme.spacing.paragraph_gap);

            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }

    pub fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Quote { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pajo_core::{Inline, SourceInfo};

    #[test]
    fn test_quote_renderer_new() {
        let renderer = QuoteRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::quote(vec![]),
            SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_quote_renderer_supports() {
        let renderer = QuoteRenderer::new();
        let source = SourceInfo::core("test.md", 1..2);

        // 支持引用块
        let quote_block = Block::new(BlockKind::quote(vec![]), source.clone());
        assert!(renderer.supports(&quote_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
