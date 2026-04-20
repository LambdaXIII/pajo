//! 图片渲染器
//!
//! 本模块实现图片块（Image）的渲染逻辑。

use pajo_core::model::{Block, ImageBlock};
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

/// 图片渲染器
///
/// 负责渲染 Image 块类型。
///
/// # 渲染规则
/// - 显示图片（本地、网络或内嵌）
/// - 显示替代文本（加载失败时）
/// - 支持图片缩放
/// - 使用主题的表面色作为占位符背景
///
/// # 设计说明
/// 图片渲染需要处理多种来源：
/// - 本地文件：直接加载
/// - 网络链接：异步加载（未来功能）
/// - 内嵌数据：直接解码
#[derive(Debug, Clone)]
pub struct ImageRenderer;

impl ImageRenderer {
    /// 创建新的图片渲染器
    pub fn new() -> Self {
        Self
    }

    /// 图片最大宽度比例（相对于可用宽度）
    const MAX_WIDTH_RATIO: f32 = 0.9;

    /// 图片圆角半径
    const ROUNDING: f32 = 4.0;

    /// 渲染图片占位符
    ///
    /// # 参数
    /// - `alt`: 替代文本
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    fn render_placeholder(
        &self,
        alt: &str,
        ui: &mut egui::Ui,
        theme: &crate::theme::Theme,
    ) {
        egui::Frame::none()
            .fill(theme.colors.surface)
            .rounding(Self::ROUNDING)
            .inner_margin(egui::vec2(20.0, 20.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    // 显示图片图标
                    ui.label(
                        egui::RichText::new("🖼")
                            .size(32.0),
                    );
                    ui.add_space(8.0);
                    // 显示替代文本
                    ui.label(
                        egui::RichText::new(format!("[图片: {}]", alt))
                            .color(theme.colors.text_secondary),
                    );
                });
            });
    }
}

impl Default for ImageRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl ImageRenderer {
    /// 渲染图片块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "image" {
            return RenderResult::UseDefault;
        }

        // 通过 as_any() downcast 获取 ImageBlock
        let image_block = match block.as_any().downcast_ref::<ImageBlock>() {
            Some(i) => i,
            None => {
                tracing::warn!("无法将块 downcast 为 ImageBlock");
                return RenderResult::UseDefault;
            }
        };

        let source = &image_block.image_source;
        let alt = &image_block.alt;
        let _title = image_block.title.as_ref();
        let theme = ctx.concrete_theme().clone();
        let available_width = ctx.egui_ui().available_width() * Self::MAX_WIDTH_RATIO;

        egui::Frame::none()
            .rounding(Self::ROUNDING)
            .show(ctx.egui_ui(), |ui| {
                ui.set_max_width(available_width);

                // 显示图片占位符（实际图片加载需要异步支持）
                self.render_placeholder(alt, ui, &theme);

                // 显示图片来源
                let source_text = match source {
                    pajo_core::model::ImageSource::Path(path) => path.to_string_lossy().to_string(),
                    pajo_core::model::ImageSource::Url(url) => url.clone(),
                    pajo_core::model::ImageSource::Data(_) => "[内嵌图片]".to_string(),
                };
                ui.label(
                    egui::RichText::new(source_text)
                        .small()
                        .color(theme.colors.text_secondary),
                );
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
        block_type_id == "image"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_renderer_new() {
        let renderer = ImageRenderer::new();
        assert!(renderer.supports("image"));
    }

    #[test]
    fn test_image_renderer_supports() {
        let renderer = ImageRenderer::new();

        // 支持图片块
        assert!(renderer.supports("image"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
    }
}
