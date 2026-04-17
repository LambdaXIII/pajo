//! 可折叠容器渲染器
//!
//! 本模块实现可折叠容器块（Collapsible）的渲染逻辑。

use crate::model::{Block, BlockKind};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

/// 可折叠容器渲染器
///
/// 负责渲染 Collapsible 块类型。
///
/// # 渲染规则
/// - 显示可点击的标题
/// - 标题左侧显示展开/折叠指示器
/// - 展开时显示嵌套内容
/// - 折叠时隐藏嵌套内容
///
/// # 设计说明
/// 可折叠容器用于创建可展开/折叠的内容区域，
/// 常用于 FAQ、详细说明等场景。
#[derive(Debug, Clone)]
pub struct CollapsibleRenderer;

impl CollapsibleRenderer {
    /// 创建新的可折叠容器渲染器
    pub fn new() -> Self {
        Self
    }

    /// 折叠指示器宽度
    #[allow(dead_code)]
    const INDICATOR_WIDTH: f32 = 20.0;

    /// 内容缩进
    #[allow(dead_code)]
    const CONTENT_INDENT: f32 = 24.0;

    /// 圆角半径
    const ROUNDING: f32 = 4.0;
}

impl Default for CollapsibleRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockRenderer for CollapsibleRenderer {
    /// 渲染可折叠容器块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Collapsible { title, content, open } = &block.kind {
            let theme = ctx.theme;

            // 使用 Frame 创建容器
            egui::Frame::none()
                .fill(theme.colors.surface)
                .rounding(Self::ROUNDING)
                .inner_margin(egui::vec2(8.0, 8.0))
                .show(ctx.ui, |ui| {
                    // 使用 CollapsingHeader 实现折叠功能
                    let id = egui::Id::new(format!("collapsible_{}", block.id));
                    let title_text = title.as_plain_text();

                    egui::CollapsingHeader::new(
                        egui::RichText::new(&title_text)
                            .color(theme.colors.text_primary)
                            .strong(),
                    )
                    .id_salt(id)
                    .default_open(*open)
                    .show(ui, |ui| {
                        // 添加内容缩进
                        ui.add_space(8.0);

                        // 渲染嵌套内容
                        // 注意：这里简化处理，实际需要递归调用渲染器注册表
                        for nested_block in content {
                            match &nested_block.kind {
                                BlockKind::Paragraph { content } => {
                                    ui.label(
                                        egui::RichText::new(content.as_plain_text())
                                            .color(theme.colors.text_primary),
                                    );
                                }
                                BlockKind::Heading { content, level } => {
                                    let text = content.as_plain_text();
                                    let size = theme.typography.base_size
                                        * match level {
                                            1 => 2.0,
                                            2 => 1.75,
                                            3 => 1.5,
                                            4 => 1.25,
                                            5 => 1.125,
                                            _ => 1.0,
                                        };
                                    ui.label(
                                        egui::RichText::new(text)
                                            .size(size)
                                            .strong()
                                            .color(theme.colors.heading),
                                    );
                                }
                                _ => {
                                    // 其他块类型显示占位符
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "[嵌套块: {:?}]",
                                            nested_block.kind
                                        ))
                                        .color(theme.colors.text_secondary),
                                    );
                                }
                            }
                        }
                    });
                });

            // 添加容器后的间距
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
    /// 如果是 Collapsible 块，返回 `true`
    fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Collapsible { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collapsible_renderer_new() {
        let renderer = CollapsibleRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::collapsible(crate::model::Inline::text("Title"), vec![], false),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_collapsible_renderer_supports() {
        let renderer = CollapsibleRenderer::new();
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 支持可折叠容器块
        let collapsible_block = Block::new(
            BlockKind::collapsible(crate::model::Inline::text("Title"), vec![], false),
            source.clone(),
        );
        assert!(renderer.supports(&collapsible_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }
}
