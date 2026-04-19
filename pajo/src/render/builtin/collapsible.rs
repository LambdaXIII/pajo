//! 可折叠容器渲染器
//!
//! 本模块实现可折叠容器块（Collapsible）的渲染逻辑。

use pajo_core::model::Block;
use pajo_core::plugin::RenderResult;

use crate::render::EguiRenderContext;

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

impl CollapsibleRenderer {
    /// 渲染可折叠容器块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    ///
    /// # TODO
    /// 需要具体的 CollapsibleBlock 类型实现后，通过 as_any() downcast 获取 title, content, open
    pub fn render(&self, block: &dyn Block, ctx: &mut impl EguiRenderContext) -> RenderResult {
        // 验证块类型
        if block.block_type_id() != "collapsible" {
            return RenderResult::UseDefault;
        }

        // TODO: 当 CollapsibleBlock 类型实现后，使用 as_any() downcast 获取具体内容
        // let collapsible_block = block.as_any().downcast_ref::<CollapsibleBlock>().unwrap();
        // let title = collapsible_block.title();
        // let content = collapsible_block.content();
        // let open = collapsible_block.open();

        let theme = ctx.concrete_theme().clone();

        // 临时实现：显示占位符折叠头
        egui::CollapsingHeader::new(
            egui::RichText::new("[Collapsible Title]")
                .color(theme.colors.text_primary),
        )
        .default_open(false)
        .show(ctx.egui_ui(), |ui| {
            ui.label(
                egui::RichText::new("[Collapsible content]")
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
        block_type_id == "collapsible"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collapsible_renderer_new() {
        let renderer = CollapsibleRenderer::new();
        assert!(renderer.supports("collapsible"));
    }

    #[test]
    fn test_collapsible_renderer_supports() {
        let renderer = CollapsibleRenderer::new();

        // 支持可折叠容器块
        assert!(renderer.supports("collapsible"));

        // 不支持段落块
        assert!(!renderer.supports("paragraph"));
        assert!(!renderer.supports("heading"));
    }
}
