//! 代码块渲染器
//!
//! 本模块实现代码块（Code）的渲染逻辑。

use crate::model::{Block, BlockKind};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

/// 代码块渲染器
///
/// 负责渲染 Code 块类型。
///
/// # 渲染规则
/// - 使用等宽字体
/// - 显示语言标签（如果有）
/// - 使用主题的代码背景色和文本色
/// - 支持垂直滚动（当代码较长时）
/// - 添加圆角边框
///
/// # 特性
/// - 最大高度限制为 400 像素
/// - 支持复制代码（未来功能）
#[derive(Debug, Clone)]
pub struct CodeRenderer;

impl CodeRenderer {
    /// 创建新的代码块渲染器
    pub fn new() -> Self {
        Self
    }

    /// 代码块最大高度
    const MAX_HEIGHT: f32 = 400.0;

    /// 代码块圆角半径
    const ROUNDING: f32 = 4.0;
}

impl Default for CodeRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockRenderer for CodeRenderer {
    /// 渲染代码块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Code { language, source } = &block.kind {
            let theme = ctx.theme;

            // 使用 Frame 创建代码块容器
            egui::Frame::none()
                .fill(theme.colors.code_background)
                .inner_margin(egui::vec2(
                    theme.spacing.code_padding.x,
                    theme.spacing.code_padding.y,
                ))
                .rounding(Self::ROUNDING)
                .show(ctx.ui, |ui| {
                    // 显示语言标签（如果有）
                    if let Some(lang) = language {
                        ui.label(
                            egui::RichText::new(lang)
                                .small()
                                .weak()
                                .color(theme.colors.text_secondary),
                        );
                        ui.add_space(4.0);
                    }

                    // 代码内容（可滚动）
                    egui::ScrollArea::vertical()
                        .max_height(Self::MAX_HEIGHT)
                        .id_salt(format!("code_{}", block.id))
                        .show(ui, |ui| {
                            // 使用等宽字体显示代码
                            ui.add(egui::Label::new(
                                egui::RichText::new(source)
                                    .monospace()
                                    .color(theme.colors.code_text),
                            ));
                        });
                });

            // 添加代码块后的间距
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
    /// 如果是 Code 块，返回 `true`
    fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Code { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_renderer_new() {
        let renderer = CodeRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::code(Some("rust".to_string()), "fn main() {}"),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_code_renderer_supports() {
        let renderer = CodeRenderer::new();
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 支持代码块
        let code_block = Block::new(
            BlockKind::code(Some("rust".to_string()), "fn main() {}"),
            source.clone(),
        );
        assert!(renderer.supports(&code_block));

        // 支持无语言标签的代码块
        let code_block_no_lang = Block::new(BlockKind::code(None, "some code"), source.clone());
        assert!(renderer.supports(&code_block_no_lang));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
