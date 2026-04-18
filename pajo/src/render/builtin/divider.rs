//! 分隔线渲染器
//!
//! 本模块实现分隔线块（Divider）的渲染逻辑。

use pajo_core::model::{Block, BlockKind};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 分隔线渲染器
///
/// 负责渲染 Divider 块类型。
///
/// # 渲染规则
/// - 显示水平分隔线
/// - 使用主题的次要文本颜色
/// - 添加上下间距
///
/// # 设计说明
/// 分隔线用于在文档中创建视觉分隔，
/// 通常用于分隔不同的章节或内容块。
#[derive(Debug, Clone)]
pub struct DividerRenderer;

impl DividerRenderer {
    /// 创建新的分隔线渲染器
    pub fn new() -> Self {
        Self
    }

    /// 分隔线高度
    const LINE_HEIGHT: f32 = 1.0;

    /// 分隔线上下间距
    const SPACING: f32 = 16.0;
}

impl Default for DividerRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl DividerRenderer {
    pub fn render(&self, block: &Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        if let BlockKind::Divider = &block.kind {
            let theme = ctx.concrete_theme().clone();

            ctx.egui_ui().add_space(Self::SPACING);

            let available_width = ctx.egui_ui().available_width();

            let rect = ctx.egui_ui().available_rect_before_wrap();
            let line_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(available_width, Self::LINE_HEIGHT),
            );

            ctx.egui_ui().painter().rect_filled(
                line_rect,
                0.0,
                theme.colors.text_secondary,
            );

            ctx.egui_ui().add_space(Self::SPACING);

            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }

    pub fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Divider)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pajo_core::{Inline, SourceInfo};

    #[test]
    fn test_divider_renderer_new() {
        let renderer = DividerRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::divider(),
            SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_divider_renderer_supports() {
        let renderer = DividerRenderer::new();
        let source = SourceInfo::core("test.md", 1..2);

        // 支持分隔线块
        let divider_block = Block::new(BlockKind::divider(), source.clone());
        assert!(renderer.supports(&divider_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
