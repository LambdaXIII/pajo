//! 代码块渲染器
//!
//! 本模块实现代码块（Code）的渲染逻辑。

use pajo_core::model::{Block, CodeBlock, RawContent};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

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

impl CodeRenderer {
    /// 渲染代码块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "code" {
            return RenderResult::UseDefault;
        }

        // 通过 as_any() downcast 获取 CodeBlock
        let code_block = match block.as_any().downcast_ref::<CodeBlock>() {
            Some(c) => c,
            None => {
                tracing::warn!("无法将块 downcast 为 CodeBlock");
                return RenderResult::UseDefault;
            }
        };

        let content = code_block.content();
        let language = code_block.language();
        let theme = ctx.concrete_theme().clone();

        egui::Frame::none()
            .fill(theme.colors.code_background)
            .inner_margin(egui::vec2(
                theme.spacing.code_padding.x,
                theme.spacing.code_padding.y,
            ))
            .rounding(Self::ROUNDING)
            .show(ctx.egui_ui(), |ui| {
                // 显示语言标签（如果有）
                if let Some(lang) = language {
                    ui.label(
                        egui::RichText::new(lang)
                            .small()
                            .color(theme.colors.text_secondary),
                    );
                    ui.add_space(4.0);
                }

                // 显示代码内容
                egui::ScrollArea::vertical()
                    .max_height(Self::MAX_HEIGHT)
                    .id_salt(format!("code_{}", block.id()))
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(
                            egui::RichText::new(content)
                                .monospace()
                                .color(theme.colors.code_text),
                        ).wrap_mode(egui::TextWrapMode::Extend));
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
        block_type_id == "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_renderer_new() {
        let renderer = CodeRenderer::new();
        assert!(renderer.supports("code"));
    }

    #[test]
    fn test_code_renderer_supports() {
        let renderer = CodeRenderer::new();

        // 支持代码块
        assert!(renderer.supports("code"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
    }
}
