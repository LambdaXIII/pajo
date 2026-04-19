//! 代码块渲染器
//!
//! 本模块实现代码块（Code）的渲染逻辑。

use pajo_core::model::Block;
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
    ///
    /// # TODO
    /// 需要具体的 CodeBlock 类型实现后，通过 as_any() downcast 获取 language 和 source
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "code" {
            return RenderResult::UseDefault;
        }

        // TODO: 当 CodeBlock 类型实现后，使用 as_any() downcast 获取具体内容
        // let code_block = block.as_any().downcast_ref::<CodeBlock>().unwrap();
        // let language = code_block.language();
        // let source = code_block.source();

        // 临时实现：显示占位符
        let theme = ctx.concrete_theme().clone();

        egui::Frame::none()
            .fill(theme.colors.code_background)
            .inner_margin(egui::vec2(
                theme.spacing.code_padding.x,
                theme.spacing.code_padding.y,
            ))
            .rounding(Self::ROUNDING)
            .show(ctx.egui_ui(), |ui| {
                ui.label(
                    egui::RichText::new("[Code Block]")
                        .small()
                        .weak()
                        .color(theme.colors.text_secondary),
                );
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .max_height(Self::MAX_HEIGHT)
                    .id_salt(format!("code_{}", block.id()))
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(
                            egui::RichText::new("// TODO: Code content")
                                .monospace()
                                .color(theme.colors.code_text),
                        ));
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
