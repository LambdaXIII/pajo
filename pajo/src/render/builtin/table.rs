//! 表格渲染器
//!
//! 本模块实现表格块（Table）的渲染逻辑。

use pajo_core::model::{Block, Inline, TableBlock};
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
    /// 渲染表格块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "table" {
            return RenderResult::UseDefault;
        }

        // 通过 as_any() downcast 获取 TableBlock
        let table_block = match block.as_any().downcast_ref::<TableBlock>() {
            Some(t) => t,
            None => {
                tracing::warn!("无法将块 downcast 为 TableBlock");
                return RenderResult::UseDefault;
            }
        };

        let headers = &table_block.headers;
        let rows = &table_block.rows;
        let theme = ctx.concrete_theme().clone();

        if headers.is_empty() {
            ctx.egui_ui().label(
                egui::RichText::new("[空表格]")
                    .color(theme.colors.text_secondary),
            );
            ctx.egui_ui().add_space(theme.spacing.paragraph_gap);
            return RenderResult::Ok;
        }

        egui::Frame::none()
            .rounding(Self::ROUNDING)
            .show(ctx.egui_ui(), |ui| {
                egui::Grid::new(format!("table_{}", block.id()))
                    .num_columns(headers.len())
                    .spacing(egui::vec2(Self::CELL_PADDING, Self::CELL_PADDING))
                    .min_col_width(60.0)
                    .show(ui, |ui| {
                        // 渲染表头
                        for header in headers {
                            ui.label(
                                egui::RichText::new(Self::inlines_to_text(&header.inlines))
                                    .strong()
                                    .color(theme.colors.text_primary),
                            );
                        }
                        ui.end_row();

                        // 渲染数据行
                        for row in rows {
                            for cell in row {
                                ui.label(
                                    egui::RichText::new(Self::inlines_to_text(&cell.inlines))
                                        .color(theme.colors.text_primary),
                                );
                            }
                            ui.end_row();
                        }
                    });
            });

        ctx.egui_ui().add_space(theme.spacing.paragraph_gap);

        RenderResult::Ok
    }

    /// 将行内内容列表转换为纯文本
    fn inlines_to_text(inlines: &[Inline]) -> String {
        Inline::extract_plain_text(inlines)
    }

    /// 检查是否支持指定的块类型
    ///
    /// # 参数
    /// - `block_type_id`: 块类型标识
    ///
    /// # 返回值
    /// 如果支持该块类型，返回 `true`
    pub fn supports(&self, block_type_id: &str) -> bool {
        block_type_id == "table"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_renderer_new() {
        let renderer = TableRenderer::new();
        assert!(renderer.supports("table"));
    }

    #[test]
    fn test_table_renderer_supports() {
        let renderer = TableRenderer::new();

        // 支持表格块
        assert!(renderer.supports("table"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
    }
}
