//! 错误块渲染器
//!
//! 本模块实现错误块（ErrorBlock）的渲染逻辑。

use std::cell::RefCell;

use pajo_core::model::Block;
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 错误块渲染器
///
/// 负责渲染 ErrorBlock 块类型。
///
/// # 渲染规则
/// - 默认显示错误摘要（红色警告样式）
/// - 点击可展开/收起详情
/// - 展开后显示详细错误信息
#[derive(Debug, Clone)]
pub struct ErrorRenderer {
    /// 展开状态存储（BlockId -> 是否展开）
    expanded_states: RefCell<std::collections::HashMap<String, bool>>,
}

impl ErrorRenderer {
    /// 创建新的错误块渲染器
    pub fn new() -> Self {
        Self {
            expanded_states: RefCell::new(std::collections::HashMap::new()),
        }
    }

    /// 错误图标（收起状态）
    const ICON_COLLAPSED: &'static str = "▶";
    /// 错误图标（展开状态）
    const ICON_EXPANDED: &'static str = "▼";
    /// 警告图标
    const WARNING_ICON: &'static str = "⚠";

    /// 渲染错误块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "error" {
            return RenderResult::UseDefault;
        }

        // 向下转型为 ErrorBlock
        let error_block = match block.as_any().downcast_ref::<pajo_core::model::ErrorBlock>() {
            Some(b) => b,
            None => return RenderResult::UseDefault,
        };

        let theme = ctx.concrete_theme().clone();
        let ui = ctx.egui_ui();
        let block_id = error_block.id.to_string();

        // 获取当前展开状态
        let is_expanded = *self.expanded_states.borrow().get(&block_id).unwrap_or(&false);

        // 错误颜色（使用红色系）
        let error_color = egui::Color32::from_rgb(220, 53, 69);

        // 获取可用宽度
        let available_width = ui.available_width();

        // 创建外框区域（使用 Group 样式）
        egui::Frame::group(ui.style())
            .fill(theme.colors.surface)
            .stroke(egui::Stroke::new(1.0, error_color))
            .inner_margin(egui::vec2(12.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_width(available_width - 24.0);

                ui.vertical(|ui| {
                    // 创建可点击的标题行
                    let header_text = format!(
                        "{} {} {}",
                        if is_expanded {
                            Self::ICON_EXPANDED
                        } else {
                            Self::ICON_COLLAPSED
                        },
                        Self::WARNING_ICON,
                        error_block.summary
                    );

                    // 使用 Label 并添加交互区域
                    let header_label = ui.label(
                        egui::RichText::new(header_text)
                            .color(error_color)
                            .size(theme.typography.base_size)
                            .strong(),
                    );

                    // 添加交互区域覆盖整个标题行
                    let header_response = ui.interact(
                        header_label.rect,
                        header_label.id,
                        egui::Sense::click(),
                    );

                    // 点击标题行切换展开状态
                    if header_response.clicked() {
                        let new_state = !is_expanded;
                        self.expanded_states.borrow_mut().insert(block_id.clone(), new_state);
                    }

                    // 展开后显示详情
                    if is_expanded {
                        ui.add_space(8.0);

                        // 分隔线
                        ui.separator();

                        ui.add_space(4.0);

                        // 详情文本
                        ui.label(
                            egui::RichText::new(&error_block.detail)
                                .color(theme.colors.text_secondary)
                                .size(theme.typography.base_size * 0.9),
                        );
                    }
                });
            });

        // 添加底部间距
        ui.add_space(8.0);

        RenderResult::Ok
    }

    /// 检查是否支持指定的块类型
    ///
    /// # 参数
    /// - `block_type_id`: 块类型标识
    ///
    /// # 返回值
    /// 如果支持该块类型，返回 `true`
    pub fn supports(&self, block_type_id: &str) -> bool {
        block_type_id == "error"
    }
}

impl Default for ErrorRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_renderer_new() {
        let renderer = ErrorRenderer::new();
        assert!(renderer.supports("error"));
    }

    #[test]
    fn test_error_renderer_supports() {
        let renderer = ErrorRenderer::new();

        // 支持错误块
        assert!(renderer.supports("error"));

        // 不支持其他块类型
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
        assert!(!renderer.supports("code"));
    }
}
