//! 标题渲染器
//!
//! 本模块实现标题块（Heading）的渲染逻辑。

use crate::model::{Block, BlockKind};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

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

impl BlockRenderer for HeadingRenderer {
    /// 渲染标题块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Heading { level, content } = &block.kind {
            let theme = ctx.theme;
            let scale = self.get_scale(*level);
            let font_size = theme.typography.base_size * scale;

            // 添加上间距
            ctx.ui.add_space(theme.spacing.heading_gap);

            // 渲染标题文本
            let text = content.as_plain_text();
            ctx.ui.label(
                egui::RichText::new(&text)
                    .size(font_size)
                    .strong()
                    .color(theme.colors.heading),
            );

            // 添加下间距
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
    /// 如果是 Heading 块，返回 `true`
    fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Heading { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heading_renderer_new() {
        let renderer = HeadingRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::h1(crate::model::Inline::text("Test")),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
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
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 支持标题块
        let heading_block = Block::new(BlockKind::h1(crate::model::Inline::text("Title")), source.clone());
        assert!(renderer.supports(&heading_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
