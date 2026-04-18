//! 可折叠容器渲染器
//!
//! 本模块实现可折叠容器块（Collapsible）的渲染逻辑。

use pajo_core::model::{Block, BlockKind};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 可折叠容器渲染器
///
/// 负责渲染 Collapsible 块类型。
///
/// # 渲染规则
/// - 显示可点击的标题
/// - 标题左侧显示展开/折叠指示器
/// - 展开时显示嵌套内容
/// - 折叠时隐藏嵌套内容
///
/// # 设计说明
/// 可折叠容器用于创建可展开/折叠的内容区域，
/// 常用于 FAQ、详细说明等场景。
#[derive(Debug, Clone)]
pub struct CollapsibleRenderer;

impl CollapsibleRenderer {
    /// 创建新的可折叠容器渲染器
    pub fn new() -> Self {
        Self
    }

    /// 折叠指示器宽度
    #[allow(dead_code)]
    const INDICATOR_WIDTH: f32 = 20.0;

    /// 内容缩进
    #[allow(dead_code)]
    const CONTENT_INDENT: f32 = 24.0;

    /// 圆角半径
    const ROUNDING: f32 = 4.0;
}

impl Default for CollapsibleRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl CollapsibleRenderer {
    pub fn render(&self, block: &Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        if let BlockKind::Collapsible { title, content, open } = &block.kind {
            let theme = ctx.concrete_theme().clone();

            egui::CollapsingHeader::new(
                egui::RichText::new(title.as_plain_text())
                    .color(theme.colors.text_primary),
            )
            .default_open(*open)
            .show(ctx.egui_ui(), |ui| {
                for nested_block in content {
                    match &nested_block.kind {
                        BlockKind::Paragraph { content } => {
                            ui.label(content.as_plain_text());
                        }
                        BlockKind::Code { language, source } => {
                            if let Some(lang) = language {
                                ui.label(
                                    egui::RichText::new(lang)
                                        .small()
                                        .weak()
                                        .color(theme.colors.text_secondary),
                                );
                                ui.add_space(4.0);
                            }
                            ui.add(egui::Label::new(
                                egui::RichText::new(source)
                                    .monospace()
                                    .color(theme.colors.code_text),
                            ));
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
        matches!(block.kind, BlockKind::Collapsible { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pajo_core::{Inline, SourceInfo};

    #[test]
    fn test_collapsible_renderer_new() {
        let renderer = CollapsibleRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::collapsible(Inline::text("Title"), vec![], false),
            SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_collapsible_renderer_supports() {
        let renderer = CollapsibleRenderer::new();
        let source = SourceInfo::core("test.md", 1..2);

        // 支持可折叠容器块
        let collapsible_block = Block::new(
            BlockKind::collapsible(Inline::text("Title"), vec![], false),
            source.clone(),
        );
        assert!(renderer.supports(&collapsible_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
