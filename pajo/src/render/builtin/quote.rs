//! 引用块渲染器
//!
//! 本模块实现引用块（Quote）的渲染逻辑。

use pajo_core::model::{Block, ContainerContent, QuoteBlock};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;
use crate::render::builtin::BuiltinRenderers;

/// 引用块渲染器
///
/// 负责渲染 Quote 块类型。
///
/// # 渲染规则
/// - 左侧显示竖线边框
/// - 使用主题的表面色作为背景
/// - 缩进嵌套内容
/// - 递归渲染嵌套块
///
/// # 设计说明
/// 引用块可以包含任意类型的嵌套块，
/// 渲染器需要递归处理这些嵌套块。
#[derive(Debug, Clone)]
pub struct QuoteRenderer;

impl QuoteRenderer {
    /// 创建新的引用块渲染器
    pub fn new() -> Self {
        Self
    }

    /// 引用块左侧边框宽度
    const BORDER_WIDTH: f32 = 4.0;

    /// 引用块内边距
    const PADDING: f32 = 12.0;

    /// 引用块圆角半径
    const ROUNDING: f32 = 4.0;
}

impl Default for QuoteRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl QuoteRenderer {
    /// 渲染引用块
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

    /// 渲染引用块（带递归渲染支持）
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
        if block.block_type_id() != "quote" {
            return RenderResult::UseDefault;
        }

        // 通过 as_any() downcast 获取 QuoteBlock
        let quote_block = match block.as_any().downcast_ref::<QuoteBlock>() {
            Some(q) => q,
            None => {
                tracing::warn!("无法将块 downcast 为 QuoteBlock");
                return RenderResult::UseDefault;
            }
        };

        let children = quote_block.children();
        let theme = ctx.concrete_theme().clone();
        let parent_doc = ctx.document_ptr();

        egui::Frame::none()
            .fill(theme.colors.surface)
            .inner_margin(egui::vec2(Self::PADDING, Self::PADDING * 0.5))
            .rounding(Self::ROUNDING)
            .show(ctx.egui_ui(), |ui| {
                let rect = ui.available_rect_before_wrap();
                let border_rect = egui::Rect::from_min_size(
                    rect.min,
                    egui::vec2(Self::BORDER_WIDTH, rect.height()),
                );
                ui.painter().rect_filled(
                    border_rect,
                    0.0,
                    theme.colors.text_secondary,
                );

                ui.add_space(Self::BORDER_WIDTH + Self::PADDING);

                // 递归渲染嵌套块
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

        ctx.egui_ui().add_space(theme.spacing.paragraph_gap);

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
        block_type_id == "quote"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quote_renderer_new() {
        let renderer = QuoteRenderer::new();
        assert!(renderer.supports("quote"));
    }

    #[test]
    fn test_quote_renderer_supports() {
        let renderer = QuoteRenderer::new();

        // 支持引用块
        assert!(renderer.supports("quote"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
    }
}
