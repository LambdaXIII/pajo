//! 列表渲染器
//!
//! 本模块实现列表项（ListItem）的渲染逻辑。

use pajo_core::model::{Block, ContainerContent, ListItemBlock};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;
use crate::render::builtin::BuiltinRenderers;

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
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        self.render_with_children(block, ctx, &BuiltinRenderers::new())
    }

    /// 渲染列表项块（带递归渲染支持）
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    /// - `renderers`: 渲染器集合，用于递归渲染子块
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render_with_children(
        &self,
        block: &dyn Block,
        ctx: &mut impl EguiRenderContext,
        renderers: &BuiltinRenderers,
    ) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "list_item" {
            return RenderResult::UseDefault;
        }

        // 通过 as_any() downcast 获取 ListItemBlock
        let list_item_block = match block.as_any().downcast_ref::<ListItemBlock>() {
            Some(l) => l,
            None => {
                tracing::warn!("无法将块 downcast 为 ListItemBlock");
                return RenderResult::UseDefault;
            }
        };

        let children = list_item_block.children();
        let checked = list_item_block.checked;
        let theme = ctx.concrete_theme().clone();
        let parent_doc = ctx.document_ptr();

        egui::Frame::none()
            .inner_margin(egui::vec2(0.0, 2.0))
            .show(ctx.egui_ui(), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(theme.spacing.list_indent);

                    // 根据 checked 状态显示复选框或圆点
                    if let Some(is_checked) = checked {
                        // 任务列表项，显示复选框
                        let mut checked_state = is_checked;
                        ui.checkbox(&mut checked_state, "");
                    } else {
                        // 普通列表项，显示圆点
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(Self::BULLET_SIZE * 2.0, Self::BULLET_SIZE * 2.0), egui::Sense::hover());
                        let center = rect.center();
                        ui.painter().circle_filled(
                            center,
                            Self::BULLET_SIZE / 2.0,
                            theme.colors.list_bullet,
                        );
                    }

                    ui.add_space(4.0);

                    // 递归渲染嵌套内容
                    ui.vertical(|ui| {
                        for child in children {
                            let mut child_ctx = crate::render::RenderContext::new(
                                ui,
                                child.id(),
                                unsafe { &*parent_doc },
                                &theme,
                            );
                            renderers.render_with_self(child.as_ref(), &mut child_ctx, renderers);
                        }
                    });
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
