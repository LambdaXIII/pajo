//! 附件渲染器
//!
//! 本模块实现附件块（Attachment）的渲染逻辑。

use crate::model::{AttachmentKind, Block, BlockKind};
use crate::plugin::{BlockRenderer, RenderContext, RenderResult};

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

    /// 获取附件图标
    ///
    /// # 参数
    /// - `kind`: 附件类型
    ///
    /// # 返回值
    /// 返回对应的图标字符
    fn get_icon(&self, kind: &AttachmentKind) -> &'static str {
        match kind {
            AttachmentKind::File { path } => {
                // 根据文件扩展名返回不同图标
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                match ext.as_str() {
                    "pdf" => "📄",
                    "doc" | "docx" => "📝",
                    "xls" | "xlsx" => "📊",
                    "ppt" | "pptx" => "📽",
                    "zip" | "rar" | "7z" => "📦",
                    "mp3" | "wav" | "flac" => "🎵",
                    "mp4" | "avi" | "mkv" => "🎬",
                    _ => "📎",
                }
            }
            AttachmentKind::Url { .. } => "🔗",
            AttachmentKind::Embedded { .. } => "💾",
        }
    }

    /// 获取附件类型描述
    ///
    /// # 参数
    /// - `kind`: 附件类型
    ///
    /// # 返回值
    /// 返回类型描述字符串
    fn get_type_description(&self, kind: &AttachmentKind) -> String {
        match kind {
            AttachmentKind::File { path } => {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("未知")
                    .to_uppercase();
                format!("本地文件 ({})", ext)
            }
            AttachmentKind::Url { .. } => "网络链接".to_string(),
            AttachmentKind::Embedded { data } => {
                let size = data.len();
                if size < 1024 {
                    format!("内嵌数据 ({} B)", size)
                } else if size < 1024 * 1024 {
                    format!("内嵌数据 ({:.1} KB)", size as f64 / 1024.0)
                } else {
                    format!("内嵌数据 ({:.1} MB)", size as f64 / (1024.0 * 1024.0))
                }
            }
        }
    }
}

impl Default for AttachmentRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockRenderer for AttachmentRenderer {
    /// 渲染附件块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文
    ///
    /// # 返回值
    /// 返回渲染结果
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        if let BlockKind::Attachment { attachment } = &block.kind {
            let theme = ctx.theme;

            // 使用 Frame 创建附件容器
            egui::Frame::none()
                .fill(theme.colors.surface)
                .rounding(Self::ROUNDING)
                .inner_margin(egui::vec2(Self::PADDING, Self::PADDING))
                .show(ctx.ui, |ui| {
                    ui.horizontal(|ui| {
                        // 显示图标
                        let icon = self.get_icon(&attachment.kind);
                        ui.label(egui::RichText::new(icon).size(Self::ICON_SIZE));

                        // 添加间距
                        ui.add_space(8.0);

                        // 显示附件信息
                        ui.vertical(|ui| {
                            // 显示附件名称
                            ui.label(
                                egui::RichText::new(&attachment.name)
                                    .strong()
                                    .color(theme.colors.text_primary),
                            );

                            // 显示类型描述
                            let type_desc = self.get_type_description(&attachment.kind);
                            ui.label(
                                egui::RichText::new(type_desc)
                                    .small()
                                    .color(theme.colors.text_secondary),
                            );
                        });
                    });
                });

            // 添加附件后的间距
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
    /// 如果是 Attachment 块，返回 `true`
    fn supports(&self, block: &Block) -> bool {
        matches!(block.kind, BlockKind::Attachment { .. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attachment_renderer_new() {
        let renderer = AttachmentRenderer::new();
        assert!(renderer.supports(&Block::new(
            BlockKind::attachment(crate::model::Attachment::from_file(
                "file-001",
                "test.pdf"
            )),
            crate::model::block::SourceInfo::core("test.md", 1..2)
        )));
    }

    #[test]
    fn test_attachment_renderer_supports() {
        let renderer = AttachmentRenderer::new();
        let source = crate::model::block::SourceInfo::core("test.md", 1..2);

        // 支持附件块
        let attachment_block = Block::new(
            BlockKind::attachment(crate::model::Attachment::from_file("file-001", "test.pdf")),
            source.clone(),
        );
        assert!(renderer.supports(&attachment_block));

        // 不支持段落块
        let paragraph_block = Block::new(
            BlockKind::paragraph(crate::model::Inline::text("Content")),
            source,
        );
        assert!(!renderer.supports(&paragraph_block));
    }

    #[test]
    fn test_attachment_renderer_icon() {
        let renderer = AttachmentRenderer::new();

        // 测试文件图标
        let file_kind = AttachmentKind::file("document.pdf");
        assert_eq!(renderer.get_icon(&file_kind), "📄");

        // 测试 URL 图标
        let url_kind = AttachmentKind::url("https://example.com");
        assert_eq!(renderer.get_icon(&url_kind), "🔗");

        // 测试内嵌数据图标
        let embedded_kind = AttachmentKind::embedded(vec![0x00, 0x01]);
        assert_eq!(renderer.get_icon(&embedded_kind), "💾");
    }
}
