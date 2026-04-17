//! 引用块渲染器
//!
//! 本模块实现引用块（Quote）的渲染逻辑。

use crate::model::{Block, BlockKind};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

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

impl BlockRenderer for QuoteRenderer {
    /// 渲染引用块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Quote { content } = &block.kind {
            let theme = ctx.theme;

            // 使用 Frame 创建引用块容器
            egui::Frame::none()
                .fill(theme.colors.surface)
                .inner_margin(egui::vec2(Self::PADDING, Self::PADDING * 0.5))
                .rounding(Self::ROUNDING)
                .show(ctx.ui, |ui| {
                    // 渲染左侧边框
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

                    // 添加左侧缩进
                    ui.add_space(Self::BORDER_WIDTH + Self::PADDING);

                    // 渲染嵌套块
                    // 注意：这里简化处理，实际需要递归调用渲染器注册表
                    for nested_block in content {
                        // 简化：只显示块类型的占位符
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
                                // 其他块类型显示占位符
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

            // 添加引用块后的间距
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
    /// 如果是 Quote 块，返回 `true`
    fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Quote { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quote_renderer_new() {
        let renderer = QuoteRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::quote(vec![]),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_quote_renderer_supports() {
        let renderer = QuoteRenderer::new();
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 支持引用块
        let quote_block = Block::new(BlockKind::quote(vec![]), source.clone());
        assert!(renderer.supports(&quote_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
