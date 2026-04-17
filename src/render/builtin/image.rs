//! 图片渲染器
//!
//! 本模块实现图片块（Image）的渲染逻辑。

use crate::model::{Block, BlockKind, ImageSource};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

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

    /// 渲染图片来源信息
    ///
    /// # 参数
    /// - `source`: 图片来源
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    fn render_source_info(
        &self,
        source: &ImageSource,
        ui: &mut egui::Ui,
        theme: &crate::theme::Theme,
    ) {
        let info = match source {
            ImageSource::Path(path) => format!("本地文件: {}", path.display()),
            ImageSource::Url(url) => format!("网络链接: {}", url),
            ImageSource::Data(_) => "内嵌数据".to_string(),
        };

        ui.label(
            egui::RichText::new(info)
                .small()
                .color(theme.colors.text_secondary),
        );
    }
}

impl Default for ImageRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockRenderer for ImageRenderer {
    /// 渲染图片块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Image { source, alt } = &block.kind {
            let theme = ctx.theme;

            // 计算最大宽度
            let available_width = ctx.ui.available_width() * Self::MAX_WIDTH_RATIO;

            // 使用 Frame 创建图片容器
            egui::Frame::none()
                .rounding(Self::ROUNDING)
                .show(ctx.ui, |ui| {
                    ui.set_max_width(available_width);

                    // 显示图片占位符
                    // 注意：实际图片加载需要异步处理，这里简化为显示占位符
                    self.render_placeholder(alt, ui, theme);

                    // 显示图片来源信息
                    self.render_source_info(source, ui, theme);
                });

            // 添加图片后的间距
            ctx.ui.add_space(theme.spacing.paragraph_gap);

            RenderResult::Ok
        } else {
            RenderResult::UseDefault
        }
    }

    /// 检查是否支持渲染此块
    ///
    /// # 参数
    /// - `block`: 要检查的块
    ///
    /// # 返回值
    /// 如果是 Image 块，返回 `true`
    fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Image { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_renderer_new() {
        let renderer = ImageRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::image(ImageSource::from_path("test.png"), "test image"),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_image_renderer_supports() {
        let renderer = ImageRenderer::new();
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 支持图片块
        let image_block = Block::new(
            BlockKind::image(ImageSource::from_path("test.png"), "test"),
            source.clone(),
        );
        assert!(renderer.supports(&image_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
