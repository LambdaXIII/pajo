//! 附件渲染器
//!
//! 本模块实现附件块（Attachment）的渲染逻辑。

use pajo_core::model::Block;
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 附件渲染器
///
/// 负责渲染 Attachment 块类型。
///
/// # 渲染规则
/// - 显示附件图标和名称
/// - 显示附件类型信息
/// - 提供下载/打开按钮（未来功能）
/// - 使用主题的表面色作为背景
///
/// # 设计说明
/// 附件可以是文件、URL 或内嵌数据，
/// 渲染器需要根据附件类型显示不同的信息。
#[derive(Debug, Clone)]
pub struct AttachmentRenderer;

impl AttachmentRenderer {
    /// 创建新的附件渲染器
    pub fn new() -> Self {
        Self
    }

    /// 附件图标大小
    const ICON_SIZE: f32 = 24.0;

    /// 圆角半径
    const ROUNDING: f32 = 4.0;

    /// 内边距
    const PADDING: f32 = 12.0;
}

impl Default for AttachmentRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl AttachmentRenderer {
    /// 渲染附件块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    ///
    /// # TODO
    /// 需要具体的 AttachmentBlock 类型实现后，通过 as_any() downcast 获取 attachment
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "attachment" {
            return RenderResult::UseDefault;
        }

        // TODO: 当 AttachmentBlock 类型实现后，使用 as_any() downcast 获取具体内容
        // let attachment_block = block.as_any().downcast_ref::<AttachmentBlock>().unwrap();
        // let attachment = attachment_block.attachment();

        let theme = ctx.concrete_theme().clone();

        egui::Frame::none()
            .fill(theme.colors.surface)
            .rounding(Self::ROUNDING)
            .inner_margin(egui::vec2(Self::PADDING, Self::PADDING))
            .show(ctx.egui_ui(), |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("📎").size(Self::ICON_SIZE));

                    ui.add_space(8.0);

                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("[Attachment Name]")
                                .strong()
                                .color(theme.colors.text_primary),
                        );

                        ui.label(
                            egui::RichText::new("[Attachment type]")
                                .small()
                                .color(theme.colors.text_secondary),
                        );
                    });
                });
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
        block_type_id == "attachment"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attachment_renderer_new() {
        let renderer = AttachmentRenderer::new();
        assert!(renderer.supports("attachment"));
    }

    #[test]
    fn test_attachment_renderer_supports() {
        let renderer = AttachmentRenderer::new();

        // 支持附件块
        assert!(renderer.supports("attachment"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
    }
}
