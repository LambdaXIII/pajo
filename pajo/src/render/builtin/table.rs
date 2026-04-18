//! 表格渲染器
//!
//! 本模块实现表格块（Table）的渲染逻辑。

use pajo_core::model::{Block, BlockKind};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 表格渲染器
///
/// 负责渲染 Table 块类型。
///
/// # 渲染规则
/// - 显示表头和数据行
/// - 使用主题的表面色作为表头背景
/// - 支持水平滚动（当表格较宽时）
/// - 添加表格边框
///
/// # 设计说明
/// 表格渲染需要处理：
/// - 表头样式
/// - 单元格内容（行内内容）
/// - 表格宽度和高度
#[derive(Debug, Clone)]
pub struct TableRenderer;

impl TableRenderer {
    /// 创建新的表格渲染器
    pub fn new() -> Self {
        Self
    }

    /// 表格单元格内边距
    const CELL_PADDING: f32 = 8.0;

    /// 表格圆角半径
    const ROUNDING: f32 = 4.0;
}

impl Default for TableRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TableRenderer {
    pub fn render(&self, block: &Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        if let BlockKind::Table { headers, rows } = &block.kind {
            let theme = ctx.concrete_theme().clone();

            egui::Frame::none()
                .rounding(Self::ROUNDING)
                .show(ctx.egui_ui(), |ui| {
                    egui::Grid::new(format!("table_{}", block.id))
                        .num_columns(headers.len())
                        .spacing(egui::vec2(Self::CELL_PADDING, Self::CELL_PADDING))
                        .min_col_width(60.0)
                        .show(ui, |ui| {
                            for header in headers {
                                egui::Frame::none()
                                    .fill(theme.colors.surface)
                                    .inner_margin(egui::vec2(Self::CELL_PADDING, Self::CELL_PADDING * 0.5))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new(header.as_plain_text())
                                                .strong()
                                                .color(theme.colors.text_primary),
                                        );
                                    });
                            }
                            ui.end_row();

                            for row in rows {
                                for cell in row {
                                    egui::Frame::none()
                                        .inner_margin(egui::vec2(Self::CELL_PADDING, Self::CELL_PADDING * 0.5))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(cell.as_plain_text())
                                                    .color(theme.colors.text_primary),
                                            );
                                        });
                                }
                                ui.end_row();
                            }
                        });
                });

            ctx.egui_ui().add_space(theme.spacing.paragraph_gap);

            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }

    pub fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Table { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pajo_core::{Inline, SourceInfo};

    #[test]
    fn test_table_renderer_new() {
        let renderer = TableRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::table(
                vec![Inline::text("Header")],
                vec![vec![Inline::text("Cell")]]
            ),
            SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_table_renderer_supports() {
        let renderer = TableRenderer::new();
        let source = SourceInfo::core("test.md", 1..2);

        // 支持表格块
        let table_block = Block::new(
            BlockKind::table(
                vec![Inline::text("Header")],
                vec![vec![Inline::text("Cell")]],
            ),
            source.clone(),
        );
        assert!(renderer.supports(&table_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
