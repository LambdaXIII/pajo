//! 文档模型定义
//!
//! 文档是 Pajo 的核心数据单元，包含块序列和来源信息。
//! 本模块定义了 [`Document`]、[`Source`] 和 [`SubDocument`] 等核心类型。
//!
//! # 设计架构
//! ```text
//! Document（文档）
//!   ├── id: DocumentId（文档唯一标识）
//!   ├── source: Source（文档来源）
//!   │     ├── Single: PathBuf（单文件来源）
//!   │     └── Composite: Vec<SubDocument>（多文件组合来源）
//!   ├── blocks: Vec<Block>（块序列）
//!   └── metadata: HashMap<String, String>（元数据）
//! ```
//!
//! # 内存管理
//! 使用 `Arc<Vec<Block>>` 共享内容数据：
//! - 避免文档复制时的深拷贝
//! - 支持多个视图共享同一文档
//! - 适合未来实现文档缓存和版本管理

use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::core::{DocumentId, PluginId};
use super::block::Block;

/// 文档
///
/// 表示一个完整的文档，是阅读区域显示的唯一内容实体。
///
/// # 字段说明
/// - `id`: 文档唯一标识
/// - `source`: 文档来源
/// - `blocks`: 块序列
/// - `metadata`: 元数据
///
/// # 设计原理
/// - Document 是阅读区域显示的唯一内容实体
/// - Source 区分单文件和多文件组合
/// - 多文件场景下，SubDocument 记录各部分的来源信息
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    /// 文档唯一标识
    pub id: DocumentId,
    /// 文档来源
    pub source: Source,
    /// 块序列
    pub blocks: Arc<Vec<Block>>,
    /// 元数据
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

impl Document {
    /// 创建新文档
    ///
    /// # 参数
    /// - `source`: 文档来源
    /// - `blocks`: 块序列
    ///
    /// # 返回值
    /// 返回带有新生成 ID 的文档
    pub fn new(source: Source, blocks: Vec<Block>) -> Self {
        Self {
            id: DocumentId::new(),
            source,
            blocks: Arc::new(blocks),
            metadata: HashMap::new(),
        }
    }

    /// 创建带指定 ID 的文档
    ///
    /// # 参数
    /// - `id`: 文档 ID
    /// - `source`: 文档来源
    /// - `blocks`: 块序列
    pub fn with_id(id: DocumentId, source: Source, blocks: Vec<Block>) -> Self {
        Self {
            id,
            source,
            blocks: Arc::new(blocks),
            metadata: HashMap::new(),
        }
    }

    /// 设置元数据
    ///
    /// # 参数
    /// - `metadata`: 元数据
    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }

    /// 添加元数据项
    ///
    /// # 参数
    /// - `key`: 元数据键
    /// - `value`: 元数据值
    pub fn with_meta(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// 创建单文件文档
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `blocks`: 块序列
    pub fn from_file(path: impl Into<PathBuf>, blocks: Vec<Block>) -> Self {
        Self::new(Source::single(path), blocks)
    }

    /// 创建空文档
    ///
    /// # 参数
    /// - `source`: 文档来源
    pub fn empty(source: Source) -> Self {
        Self::new(source, vec![])
    }

    /// 获取块数量
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// 检查是否为空文档
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// 获取块
    ///
    /// # 参数
    /// - `index`: 块索引
    pub fn get_block(&self, index: usize) -> Option<&Block> {
        self.blocks.get(index)
    }

    /// 获取块迭代器
    pub fn iter_blocks(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter()
    }

    /// 根据 ID 查找块
    ///
    /// # 参数
    /// - `block_id`: 块 ID
    ///
    /// # 返回值
    /// 返回块的引用，如果未找到则返回 None。
    pub fn find_block(&self, block_id: &crate::core::BlockId) -> Option<&Block> {
        self.blocks.iter().find(|block| &block.id == block_id)
    }

    /// 获取块序列
    ///
    /// # 返回值
    /// 返回块序列的切片引用。
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// 获取元数据
    ///
    /// # 参数
    /// - `key`: 元数据键
    pub fn get_meta(&self, key: &str) -> Option<&String> {
        self.metadata.get(key)
    }

    /// 检查是否有元数据
    pub fn has_meta(&self, key: &str) -> bool {
        self.metadata.contains_key(key)
    }

    /// 获取文档标题
    ///
    /// 从元数据中获取标题，如果没有则尝试从第一个标题块获取。
    pub fn title(&self) -> Option<String> {
        // 首先尝试从元数据获取
        if let Some(title) = self.get_meta("title") {
            return Some(title.clone());
        }

        // 尝试从第一个标题块获取
        for block in self.blocks.iter() {
            if let super::block::BlockKind::Heading { content, .. } = &block.kind {
                return Some(content.as_plain_text());
            }
        }

        None
    }

    /// 检查是否为单文件来源
    pub fn is_single_source(&self) -> bool {
        matches!(self.source, Source::Single { .. })
    }

    /// 检查是否为多文件组合来源
    pub fn is_composite_source(&self) -> bool {
        matches!(self.source, Source::Composite { .. })
    }

    /// 创建欢迎页面文档
    ///
    /// 这是应用程序启动时显示的默认文档，用于：
    /// 1. 展示 Pajo 的基本功能
    /// 2. 演示所有支持的渲染能力
    /// 3. 提供快速入门指南
    ///
    /// # 返回值
    /// 返回预配置的欢迎文档实例
    pub fn welcome() -> Self {
        use super::block::{BlockKind, SourceInfo};
        use super::inline::Inline;

        let source = SourceInfo::core("welcome.md", 1..1);
        let blocks = vec![
            // 主标题
            Block::new(BlockKind::h1(Inline::text("Pajo（一页书）")), source.clone()),
            // 副标题/简介
            Block::new(BlockKind::paragraph(Inline::text("一款专注于快速阅读与批注的文档阅读器")), source.clone()),
            // 分隔线
            Block::new(BlockKind::divider(), source.clone()),
            // 版本信息
            Block::new(BlockKind::h2(Inline::text("版本")), source.clone()),
            Block::new(BlockKind::paragraph(Inline::text("v0.1.0")), source.clone()),
            // 设计理念
            Block::new(BlockKind::h2(Inline::text("简介")), source.clone()),
            Block::new(BlockKind::paragraph(Inline::text("Pajo 的核心设计理念是：")), source.clone()),
            Block::new(
                BlockKind::list_item(vec![
                    Block::new(BlockKind::paragraph(Inline::text("极简专注：去除一切干扰，提供纯粹的阅读体验")), source.clone()),
                    Block::new(BlockKind::paragraph(Inline::text("极速响应：无论文件大小，瞬间打开即刻阅读")), source.clone()),
                    Block::new(BlockKind::paragraph(Inline::text("灵活扩展：几乎所有功能通过插件实现，核心保持极简")), source.clone()),
                    Block::new(BlockKind::paragraph(Inline::text("批注绑定：批注与原文深度绑定，支持灵活管理")), source.clone()),
                ]),
                source.clone(),
            ),
            // 分隔线
            Block::new(BlockKind::divider(), source.clone()),
            // 渲染能力展示
            Block::new(BlockKind::h2(Inline::text("渲染能力展示")), source.clone()),
            // 富文本格式展示
            Block::new(BlockKind::h3(Inline::text("富文本格式")), source.clone()),
            Block::new(
                BlockKind::paragraph(Inline::from_spans(vec![
                    super::inline::Span::text("支持 "),
                    super::inline::Span::strong(Inline::text("粗体")),
                    super::inline::Span::text("、"),
                    super::inline::Span::emphasis(Inline::text("斜体")),
                    super::inline::Span::text("、"),
                    super::inline::Span::code("行内代码"),
                    super::inline::Span::text(" 等格式。"),
                ])),
                source.clone(),
            ),
            // 代码块展示
            Block::new(BlockKind::h3(Inline::text("代码块")), source.clone()),
            Block::new(
                BlockKind::code(Some("rust".to_string()), r#"fn main() {
    println!("Hello, Pajo!");
}"#),
                source.clone(),
            ),
            // 多级标题展示
            Block::new(BlockKind::h3(Inline::text("多级标题")), source.clone()),
            Block::new(BlockKind::h4(Inline::text("四级标题")), source.clone()),
            Block::new(BlockKind::paragraph(Inline::text("这是四级标题下的内容。")), source.clone()),
            Block::new(BlockKind::h5(Inline::text("五级标题")), source.clone()),
            Block::new(BlockKind::paragraph(Inline::text("这是五级标题下的内容。")), source.clone()),
            // 分隔线
            Block::new(BlockKind::divider(), source.clone()),
            // 技术栈
            Block::new(BlockKind::h2(Inline::text("技术栈")), source.clone()),
            Block::new(
                BlockKind::code(Some("toml".to_string()), r#"[dependencies]
eframe = "0.29"
egui = "0.29"
serde = { version = "1.0", features = ["derive"] }"#),
                source.clone(),
            ),
        ];

        Self::new(Source::single("welcome.md"), blocks)
    }

    /// 渲染文档到 UI
    ///
    /// # 参数
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    ///
    /// # 注意
    /// 这是一个临时实现，未来渲染逻辑将由插件处理。
    pub fn render(&self, ui: &mut egui::Ui, theme: &crate::theme::Theme) {
        // 创建垂直滚动区域
        egui::ScrollArea::vertical().show(ui, |ui| {
            // 设置最小宽度，确保内容不会被过度压缩
            ui.set_min_width(ui.available_width());

            // 页边距（上下）
            let margin = 48.0;
            ui.add_space(margin);

            // 遍历渲染所有内容块
            for block in self.blocks.iter() {
                Self::render_block(block, ui, theme);
            }

            // 底部边距
            ui.add_space(margin);
        });
    }

    /// 渲染单个块
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    fn render_block(block: &Block, ui: &mut egui::Ui, theme: &crate::theme::Theme) {
        use egui::RichText;
        use super::block::BlockKind;

        match &block.kind {
            // 渲染标题
            BlockKind::Heading { level, content } => {
                let size = theme.typography.base_size
                    * theme.typography.heading_scale.get((*level as usize).saturating_sub(1)).unwrap_or(&1.0);
                ui.add_space(theme.spacing.heading_gap);
                let text = RichText::new(content.as_plain_text())
                    .size(size)
                    .color(theme.colors.heading)
                    .strong();
                ui.label(text);
                ui.add_space(theme.spacing.heading_gap / 2.0);
            }

            // 渲染段落
            BlockKind::Paragraph { content } => {
                ui.add_space(theme.spacing.paragraph_gap);
                Self::render_inline(content, ui, theme);
            }

            // 渲染代码块
            BlockKind::Code { language, source } => {
                ui.add_space(theme.spacing.paragraph_gap);
                egui::Frame::none()
                    .fill(theme.colors.code_background)
                    .inner_margin(theme.spacing.code_padding)
                    .rounding(4.0)
                    .show(ui, |ui| {
                        if let Some(lang) = language {
                            ui.label(RichText::new(lang)
                                .size(theme.typography.base_size * 0.8)
                                .color(theme.colors.text_secondary)
                                .italics());
                            ui.add_space(4.0);
                        }
                        for line in source.lines() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(line)
                                    .font(egui::FontId::monospace(theme.typography.base_size))
                                    .color(theme.colors.code_text));
                            });
                        }
                    });
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染引用块
            BlockKind::Quote { content } => {
                ui.add_space(theme.spacing.paragraph_gap);
                egui::Frame::none()
                    .fill(theme.colors.surface)
                    .inner_margin(egui::Vec2::new(16.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let rect = ui.available_rect_before_wrap();
                            let painter = ui.painter();
                            painter.line_segment(
                                [rect.left_top(), rect.left_bottom()],
                                egui::Stroke::new(3.0, theme.colors.primary),
                            );
                            ui.add_space(8.0);
                            for nested_block in content {
                                Self::render_block(nested_block, ui, theme);
                            }
                        });
                    });
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染列表项
            BlockKind::ListItem { content, checked } => {
                ui.add_space(theme.spacing.paragraph_gap / 2.0);
                
                // 遍历每个段落，分别渲染（因为每个段落应该独立一行）
                for (i, nested_block) in content.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add_space(theme.spacing.list_indent);
                        if i == 0 {
                            // 只有第一项显示列表符号
                            if let Some(is_checked) = checked {
                                ui.checkbox(&mut is_checked.clone(), "");
                            } else {
                                ui.label(RichText::new("•").color(theme.colors.list_bullet));
                            }
                        } else {
                            // 后续项留出与符号等宽的空位保持对齐
                            ui.add_space(12.0);
                        }
                        ui.add_space(8.0);
                        Self::render_block(nested_block, ui, theme);
                    });
                }
                
                ui.add_space(theme.spacing.paragraph_gap / 2.0);
            }

            // 渲染图片
            BlockKind::Image { alt, .. } => {
                ui.add_space(theme.spacing.paragraph_gap);
                ui.label(RichText::new(format!("[图片: {}]", alt))
                    .color(theme.colors.text_secondary));
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染表格
            BlockKind::Table { headers, rows } => {
                ui.add_space(theme.spacing.paragraph_gap);
                egui::Grid::new("table").show(ui, |ui| {
                    for header in headers {
                        ui.label(RichText::new(header.as_plain_text()).strong());
                    }
                    ui.end_row();
                    for row in rows {
                        for cell in row {
                            Self::render_inline(cell, ui, theme);
                        }
                        ui.end_row();
                    }
                });
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染分隔线
            BlockKind::Divider => {
                ui.add_space(theme.spacing.paragraph_gap);
                ui.add(egui::Separator::default().horizontal());
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染可折叠容器
            BlockKind::Collapsible { title, content, open } => {
                ui.add_space(theme.spacing.paragraph_gap);
                egui::CollapsingHeader::new(title.as_plain_text())
                    .default_open(*open)
                    .show(ui, |ui| {
                        for nested_block in content {
                            Self::render_block(nested_block, ui, theme);
                        }
                    });
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染附件
            BlockKind::Attachment { attachment } => {
                ui.add_space(theme.spacing.paragraph_gap);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("📎").size(theme.typography.base_size));
                    ui.label(RichText::new(&attachment.name).color(theme.colors.link));
                });
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染自定义块
            BlockKind::Custom { block_type, data } => {
                ui.add_space(theme.spacing.paragraph_gap);
                ui.label(RichText::new(format!("[自定义块: {}] {:?}", block_type, data))
                    .color(theme.colors.text_secondary));
                ui.add_space(theme.spacing.paragraph_gap);
            }
        }
    }

    /// 渲染行内内容
    ///
    /// # 参数
    /// - `inline`: 行内内容
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    pub(crate) fn render_inline(inline: &super::inline::Inline, ui: &mut egui::Ui, theme: &crate::theme::Theme) {
        use egui::RichText;
        use super::inline::Span;

        ui.horizontal_wrapped(|ui| {
            for span in &inline.spans {
                match span {
                    Span::Text(s) => {
                        ui.label(RichText::new(s)
                            .size(theme.typography.base_size)
                            .color(theme.colors.text_primary));
                    }
                    Span::Strong(inner) => {
                        ui.label(RichText::new(inner.as_plain_text())
                            .size(theme.typography.base_size)
                            .color(theme.colors.text_primary)
                            .strong());
                    }
                    Span::Emphasis(inner) => {
                        ui.label(RichText::new(inner.as_plain_text())
                            .size(theme.typography.base_size)
                            .color(theme.colors.text_primary)
                            .italics());
                    }
                    Span::Code(s) => {
                        egui::Frame::none()
                            .fill(theme.colors.code_background)
                            .inner_margin(egui::Vec2::new(4.0, 2.0))
                            .rounding(2.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new(s)
                                    .font(egui::FontId::monospace(theme.typography.base_size * 0.9))
                                    .color(theme.colors.code_text));
                            });
                    }
                    Span::Link { text, target } => {
                        let url = match target {
                            super::auxiliary::LinkTarget::External(url) => url.clone(),
                            super::auxiliary::LinkTarget::Internal(block_id) => format!("#{}", block_id),
                            super::auxiliary::LinkTarget::File(path) => path.to_string_lossy().to_string(),
                        };
                        ui.hyperlink_to(
                            RichText::new(text)
                                .size(theme.typography.base_size)
                                .color(theme.colors.link),
                            url,
                        );
                    }
                    Span::Image { alt, .. } => {
                        ui.label(RichText::new(format!("[{}]", alt))
                            .color(theme.colors.text_secondary));
                    }
                    Span::AttachmentRef { text, .. } => {
                        ui.label(RichText::new(text)
                            .size(theme.typography.base_size)
                            .color(theme.colors.link));
                    }
                }
            }
        });
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::empty(Source::single("untitled"))
    }
}

/// 文档来源
///
/// 表示文档的来源位置，区分单文件和多文件组合。
///
/// # 变体说明
/// - `Single`: 单文件来源
/// - `Composite`: 多文件组合来源
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    /// 单文件来源
    Single {
        /// 文件路径
        path: PathBuf,
    },
    /// 多文件组合来源
    Composite {
        /// 子文档列表
        parts: Vec<SubDocument>,
    },
}

impl Source {
    /// 创建单文件来源
    ///
    /// # 参数
    /// - `path`: 文件路径
    pub fn single(path: impl Into<PathBuf>) -> Self {
        Self::Single { path: path.into() }
    }

    /// 创建多文件组合来源
    ///
    /// # 参数
    /// - `parts`: 子文档列表
    pub fn composite(parts: Vec<SubDocument>) -> Self {
        Self::Composite { parts }
    }

    /// 从多个文件路径创建组合来源
    ///
    /// # 参数
    /// - `paths`: 文件路径列表
    /// - `parser`: 解析器插件 ID
    pub fn from_paths(paths: Vec<PathBuf>, parser: PluginId) -> Self {
        let parts = paths
            .into_iter()
            .map(|path| {
                // 初始时每个子文档的块范围都是空的，解析后更新
                SubDocument {
                    path,
                    block_range: 0..0,
                    parser: parser.clone(),
                }
            })
            .collect();
        Self::Composite { parts }
    }

    /// 获取主文件路径（单文件或组合的第一个文件）
    pub fn primary_path(&self) -> Option<&PathBuf> {
        match self {
            Self::Single { path } => Some(path),
            Self::Composite { parts } => parts.first().map(|p| &p.path),
        }
    }

    /// 获取所有文件路径
    pub fn all_paths(&self) -> Vec<&PathBuf> {
        match self {
            Self::Single { path } => vec![path],
            Self::Composite { parts } => parts.iter().map(|p| &p.path).collect(),
        }
    }

    /// 检查是否为单文件
    pub fn is_single(&self) -> bool {
        matches!(self, Self::Single { .. })
    }

    /// 检查是否为组合文件
    pub fn is_composite(&self) -> bool {
        matches!(self, Self::Composite { .. })
    }

    /// 获取文件数量
    pub fn file_count(&self) -> usize {
        match self {
            Self::Single { .. } => 1,
            Self::Composite { parts } => parts.len(),
        }
    }
}

/// 子文档
///
/// 多文件组合场景下，记录各部分的来源信息。
///
/// # 字段说明
/// - `path`: 文件路径
/// - `block_range`: 块索引范围
/// - `parser`: 解析者插件
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubDocument {
    /// 文件路径
    pub path: PathBuf,
    /// 块索引范围
    pub block_range: Range<usize>,
    /// 解析者插件
    pub parser: PluginId,
}

impl SubDocument {
    /// 创建新的子文档
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `block_range`: 块索引范围
    /// - `parser`: 解析者插件
    pub fn new(path: impl Into<PathBuf>, block_range: Range<usize>, parser: PluginId) -> Self {
        Self {
            path: path.into(),
            block_range,
            parser,
        }
    }

    /// 创建空的子文档（块范围待定）
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `parser`: 解析者插件
    pub fn pending(path: impl Into<PathBuf>, parser: PluginId) -> Self {
        Self {
            path: path.into(),
            block_range: 0..0,
            parser,
        }
    }

    /// 设置块范围
    ///
    /// # 参数
    /// - `start`: 起始索引
    /// - `end`: 结束索引
    pub fn with_block_range(mut self, start: usize, end: usize) -> Self {
        self.block_range = start..end;
        self
    }

    /// 获取块数量
    pub fn block_count(&self) -> usize {
        self.block_range.end - self.block_range.start
    }

    /// 检查块范围是否有效
    pub fn has_valid_range(&self) -> bool {
        self.block_range.start < self.block_range.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::block::{BlockKind, SourceInfo};
    use crate::model::inline::Inline;

    fn create_test_block() -> Block {
        let source = SourceInfo::core("test.md", 1..5);
        Block::new(BlockKind::paragraph(Inline::text("Test")), source)
    }

    #[test]
    fn test_document_new() {
        let source = Source::single("test.md");
        let blocks = vec![create_test_block()];
        let doc = Document::new(source.clone(), blocks);

        assert!(!doc.id.as_uuid().is_nil());
        assert!(doc.is_single_source());
        assert_eq!(doc.block_count(), 1);
    }

    #[test]
    fn test_document_with_metadata() {
        let source = Source::single("test.md");
        let doc = Document::empty(source)
            .with_meta("title", "Test Document")
            .with_meta("author", "Test Author");

        assert_eq!(doc.get_meta("title"), Some(&"Test Document".to_string()));
        assert_eq!(doc.get_meta("author"), Some(&"Test Author".to_string()));
        assert!(doc.has_meta("title"));
        assert!(!doc.has_meta("date"));
    }

    #[test]
    fn test_document_title_from_metadata() {
        let source = Source::single("test.md");
        let doc = Document::empty(source)
            .with_meta("title", "Metadata Title");

        assert_eq!(doc.title(), Some("Metadata Title".to_string()));
    }

    #[test]
    fn test_document_title_from_heading() {
        let source = Source::single("test.md");
        let block_source = SourceInfo::core("test.md", 1..2);
        let blocks = vec![
            Block::new(BlockKind::h1(Inline::text("Heading Title")), block_source),
        ];
        let doc = Document::new(source, blocks);

        assert_eq!(doc.title(), Some("Heading Title".to_string()));
    }

    #[test]
    fn test_document_empty() {
        let source = Source::single("empty.md");
        let doc = Document::empty(source);

        assert!(doc.is_empty());
        assert_eq!(doc.block_count(), 0);
    }

    #[test]
    fn test_document_get_block() {
        let source = Source::single("test.md");
        let blocks = vec![create_test_block(), create_test_block()];
        let doc = Document::new(source, blocks);

        assert!(doc.get_block(0).is_some());
        assert!(doc.get_block(1).is_some());
        assert!(doc.get_block(2).is_none());
    }

    #[test]
    fn test_source_single() {
        let source = Source::single("test.md");

        assert!(source.is_single());
        assert!(!source.is_composite());
        assert_eq!(source.file_count(), 1);
        assert_eq!(source.primary_path(), Some(&PathBuf::from("test.md")));
    }

    #[test]
    fn test_source_composite() {
        let parts = vec![
            SubDocument::pending("part1.md", PluginId::core()),
            SubDocument::pending("part2.md", PluginId::core()),
        ];
        let source = Source::composite(parts);

        assert!(!source.is_single());
        assert!(source.is_composite());
        assert_eq!(source.file_count(), 2);
        assert_eq!(source.primary_path(), Some(&PathBuf::from("part1.md")));
    }

    #[test]
    fn test_source_all_paths() {
        let source = Source::single("test.md");
        let paths = source.all_paths();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], &PathBuf::from("test.md"));

        let parts = vec![
            SubDocument::pending("a.md", PluginId::core()),
            SubDocument::pending("b.md", PluginId::core()),
        ];
        let source = Source::composite(parts);
        let paths = source.all_paths();
        assert_eq!(paths.len(), 2);
    }

    #[test]
    fn test_sub_document() {
        let sub = SubDocument::new("test.md", 0..10, PluginId::core());

        assert_eq!(sub.path, PathBuf::from("test.md"));
        assert_eq!(sub.block_count(), 10);
        assert!(sub.has_valid_range());
    }

    #[test]
    fn test_sub_document_pending() {
        let sub = SubDocument::pending("test.md", PluginId::core());

        assert!(!sub.has_valid_range());
        assert_eq!(sub.block_count(), 0);

        let sub = sub.with_block_range(5, 15);
        assert!(sub.has_valid_range());
        assert_eq!(sub.block_count(), 10);
    }

    #[test]
    fn test_document_default() {
        let doc = Document::default();

        assert!(doc.is_empty());
        assert!(doc.is_single_source());
    }
}
