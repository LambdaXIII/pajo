//! 列表渲染器
//!
//! 本模块实现列表项（ListItem）的渲染逻辑。

use pajo_core::model::Block;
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
    /// 渲染列表项块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    ///
    /// # TODO
    /// 需要具体的 ListItemBlock 类型实现后，通过 as_any() downcast 获取 content 和 checked
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "list_item" {
            return RenderResult::UseDefault;
        }

        // TODO: 当 ListItemBlock 类型实现后，使用 as_any() downcast 获取具体内容
        // let list_block = block.as_any().downcast_ref::<ListItemBlock>().unwrap();
        // let content = list_block.content();
        // let checked = list_block.checked();

        let theme = ctx.concrete_theme().clone();

        egui::Frame::none()
            .inner_margin(egui::vec2(0.0, 2.0))
            .show(ctx.egui_ui(), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(theme.spacing.list_indent);

                    // TODO: 根据 checked 状态显示复选框或圆点
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(Self::BULLET_SIZE * 2.0, Self::BULLET_SIZE * 2.0), egui::Sense::hover());
                    let center = rect.center();
                    ui.painter().circle_filled(
                        center,
                        Self::BULLET_SIZE / 2.0,
                        theme.colors.list_bullet,
                    );

                    ui.add_space(4.0);

                    // TODO: 渲染嵌套内容
                    ui.label(
                        egui::RichText::new("[List item content]")
                            .color(theme.colors.text_primary),
                    );
                });
            });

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
        block_type_id == "list_item"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_renderer_new() {
        let renderer = ListRenderer::new();
        assert!(renderer.supports("list_item"));
    }

    #[test]
    fn test_list_renderer_supports() {
        let renderer = ListRenderer::new();

        // 支持列表项
        assert!(renderer.supports("list_item"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
    }
}
