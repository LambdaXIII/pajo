//! 列表渲染器
//!
//! 本模块实现列表项（ListItem）的渲染逻辑。

use pajo_core::model::{Block, BlockKind};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 列表渲染器
///
/// 负责渲染 ListItem 块类型。
///
/// # 渲染规则
/// - 普通列表项显示圆点
/// - 任务列表显示复选框
/// - 支持嵌套列表
/// - 使用主题的列表缩进
///
/// # 设计说明
/// 列表项可以包含嵌套块，
/// 渲染器需要处理嵌套内容的缩进。
#[derive(Debug, Clone)]
pub struct ListRenderer;

impl ListRenderer {
    /// 创建新的列表渲染器
    pub fn new() -> Self {
        Self
    }

    /// 列表项圆点大小
    const BULLET_SIZE: f32 = 6.0;

    /// 复选框大小
    #[allow(dead_code)]
    const CHECKBOX_SIZE: f32 = 16.0;
}

impl Default for ListRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl ListRenderer {
    pub fn render(&self, block: &Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        if let BlockKind::ListItem { content, checked } = &block.kind {
            let theme = ctx.concrete_theme().clone();

            egui::Frame::none()
                .inner_margin(egui::vec2(0.0, 2.0))
                .show(ctx.egui_ui(), |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(theme.spacing.list_indent);

                        match checked {
                            Some(is_checked) => {
                                let mut check = *is_checked;
                                ui.checkbox(&mut check, "");
                            }
                            None => {
                                let (rect, _) =
                                    ui.allocate_exact_size(egui::vec2(Self::BULLET_SIZE * 2.0, Self::BULLET_SIZE * 2.0), egui::Sense::hover());
                                let center = rect.center();
                                ui.painter().circle_filled(
                                    center,
                                    Self::BULLET_SIZE / 2.0,
                                    theme.colors.list_bullet,
                                );
                            }
                        }

                        ui.add_space(4.0);

                        for nested_block in content {
                            match &nested_block.kind {
                                BlockKind::Paragraph { content } => {
                                    ui.label(
                                        egui::RichText::new(content.as_plain_text())
                                            .color(theme.colors.text_primary),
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
                });

            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }

    pub fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::ListItem { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pajo_core::{Inline, SourceInfo};

    #[test]
    fn test_list_renderer_new() {
        let renderer = ListRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::list_item(vec![]),
            SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_list_renderer_supports() {
        let renderer = ListRenderer::new();
        let source = SourceInfo::core("test.md", 1..2);

        // 支持普通列表项
        let list_block = Block::new(BlockKind::list_item(vec![]), source.clone());
        assert!(renderer.supports(&list_block));

        // 支持任务列表项
        let task_block = Block::new(BlockKind::task_item(vec![], true), source.clone());
        assert!(renderer.supports(&task_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
