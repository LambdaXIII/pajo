//! 块级元素定义
//!
//! 块级元素是文档的主要结构单元，每个块占据独立的垂直空间。
//! 本模块定义了 [`Block`] trait 和 [`SourceInfo`] 等核心类型。
//!
//! # Block Trait 设计
//! - 每个块类型实现 Block trait
//! - 插件可以定义自己的块类型
//! - 通过 `as_any()` 实现向下转型
//!
//! # 使用示例
//! ```ignore
//! use pajo_core::model::{Block, BlockId, SourceInfo};
//! use std::any::Any;
//!
//! struct ParagraphBlock {
//!     id: BlockId,
//!     source: SourceInfo,
//!     content: String,
//! }
//!
//! impl Block for ParagraphBlock {
//!     fn id(&self) -> BlockId {
//!         self.id.clone()
//!     }
//!
//!     fn source(&self) -> &SourceInfo {
//!         &self.source
//!     }
//!
//!     fn block_type_id(&self) -> &'static str {
//!         "paragraph"
//!     }
//!
//!     fn as_any(&self) -> &dyn Any {
//!         self
//!     }
//! }
//! ```

use std::any::Any;
use std::ops::Range;
use std::path::PathBuf;

use super::Inline;
use super::{ColumnAlignment, ImageSource, ListItemMarker, TableCell};
use crate::core::{BlockId, PluginId};

/// Block trait
///
/// 文档内容的基本单元接口，每个块有唯一的 BlockId。
///
/// # 设计原理
/// - 使用 trait 而非 enum，支持插件扩展新的块类型
/// - BlockId 使用 UUID，保证全局唯一
/// - SourceInfo 记录块的来源信息，支持批注追踪和多文件拼接
/// - 通过 `as_any()` 实现向下转型到具体类型
///
/// # 核心方法
/// - `id()`: 获取块唯一标识符
/// - `source()`: 获取来源信息（文件路径、行号范围、插件信息）
/// - `block_type_id()`: 获取块类型标识字符串
/// - `heading_level()`: 获取标题级别（可选，默认 None）
/// - `as_any()`: 转换为 Any 类型，用于向下转型
pub trait Block: Send + Sync {
    /// 获取块唯一标识符
    fn id(&self) -> BlockId;

    /// 获取来源信息
    ///
    /// 返回块的原始来源信息，包括文件路径、行号范围和插件信息。
    fn source(&self) -> &SourceInfo;

    /// 获取块类型标识
    ///
    /// 返回静态字符串，用于标识块类型。
    /// 例如："paragraph", "heading", "code", "divider" 等。
    fn block_type_id(&self) -> &'static str;

    /// 获取标题级别（如果是标题块）
    ///
    /// 返回 None 表示不是标题块。
    /// 返回 Some(level) 表示标题级别，level 范围为 1-6。
    fn heading_level(&self) -> Option<u8> {
        None
    }

    /// 转换为 Any 类型，用于向下转型
    ///
    /// 允许调用者将 trait 对象转换回具体类型。
    fn as_any(&self) -> &dyn Any;

    /// 克隆为 Box<dyn Block>
    ///
    /// 用于实现容器块的 Clone trait。
    fn clone_box(&self) -> Box<dyn Block>;

    /// 格式化为 Debug
    ///
    /// 用于实现容器块的 Debug trait。
    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
}

/// 文本内容 trait
///
/// 用于包含行内内容的块（如 Heading, Paragraph）。
///
/// # 设计原理
/// - 提供统一的接口访问行内内容
/// - 便于渲染器处理文本类块
/// - 支持富文本格式的统一处理
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{Block, TextContent, Inline};
///
/// struct ParagraphBlock {
///     id: BlockId,
///     source: SourceInfo,
///     inlines: Vec<Inline>,
/// }
///
/// impl TextContent for ParagraphBlock {
///     fn inlines(&self) -> &[Inline] {
///         &self.inlines
///     }
/// }
/// ```
pub trait TextContent: Block {
    /// 获取行内内容
    ///
    /// 返回块的行内内容切片，包含文本、格式、链接等元素。
    fn inlines(&self) -> &[Inline];
}

/// 原始内容 trait
///
/// 用于包含原始文本内容的块（如 Code）。
///
/// # 设计原理
/// - 代码块保持原始内容，不解析为 Inline
/// - 语言标识符用于语法高亮
/// - 保持原始格式，避免不必要的转换
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{Block, RawContent};
///
/// struct CodeBlock {
///     id: BlockId,
///     source: SourceInfo,
///     content: String,
///     language: Option<String>,
/// }
///
/// impl RawContent for CodeBlock {
///     fn content(&self) -> &str {
///         &self.content
///     }
/// }
/// ```
pub trait RawContent: Block {
    /// 获取原始内容
    ///
    /// 返回块的原始文本内容，不进行任何解析。
    fn content(&self) -> &str;
}

/// 容器内容 trait
///
/// 用于包含子块的容器块（如 Quote, List, ListItem）。
///
/// # 设计原理
/// - 提供统一的接口访问子块
/// - 支持递归遍历文档结构
/// - 支持嵌套的块级结构
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{Block, ContainerContent};
///
/// struct QuoteBlock {
///     id: BlockId,
///     source: SourceInfo,
///     children: Vec<Box<dyn Block>>,
/// }
///
/// impl ContainerContent for QuoteBlock {
///     fn children(&self) -> &[Box<dyn Block>] {
///         &self.children
///     }
/// }
/// ```
pub trait ContainerContent: Block {
    /// 获取子块
    ///
    /// 返回容器包含的子块切片。
    fn children(&self) -> &[Box<dyn Block>];
}

/// 来源信息
///
/// 记录 Block 的原始来源，支持批注追踪和多文件拼接。
///
/// # 字段说明
/// - `file`: 原始文件路径
/// - `line_range`: 原始行号范围
/// - `provider`: 提供者插件（如文件夹浏览插件）
/// - `parser`: 解析者插件（如 Markdown 插件）
///
/// # 设计原理
/// - 记录 Block 的原始来源
/// - 支持批注追踪：批注可以定位到原始文件的具体行
/// - 支持多文件拼接：区分提供者和解析者
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceInfo {
    /// 原始文件路径
    pub file: PathBuf,
    /// 原始行号范围
    pub line_range: Range<usize>,
    /// 提供者插件（如文件夹浏览插件）
    pub provider: PluginId,
    /// 解析者插件（如 Markdown 插件）
    pub parser: PluginId,
}

impl SourceInfo {
    /// 创建新的来源信息
    ///
    /// # 参数
    /// - `file`: 原始文件路径
    /// - `line_range`: 原始行号范围
    /// - `provider`: 提供者插件
    /// - `parser`: 解析者插件
    pub fn new(
        file: impl Into<PathBuf>,
        line_range: Range<usize>,
        provider: PluginId,
        parser: PluginId,
    ) -> Self {
        Self {
            file: file.into(),
            line_range,
            provider,
            parser,
        }
    }

    /// 创建核心系统来源
    ///
    /// 用于核心系统生成的块。
    ///
    /// # 参数
    /// - `file`: 文件路径
    /// - `line_range`: 行号范围
    pub fn core(file: impl Into<PathBuf>, line_range: Range<usize>) -> Self {
        Self {
            file: file.into(),
            line_range,
            provider: PluginId::core(),
            parser: PluginId::core(),
        }
    }

    /// 创建单行来源
    ///
    /// # 参数
    /// - `file`: 文件路径
    /// - `line`: 行号
    /// - `provider`: 提供者插件
    /// - `parser`: 解析者插件
    pub fn single_line(
        file: impl Into<PathBuf>,
        line: usize,
        provider: PluginId,
        parser: PluginId,
    ) -> Self {
        Self {
            file: file.into(),
            line_range: line..line + 1,
            provider,
            parser,
        }
    }

    /// 获取起始行号
    pub fn start_line(&self) -> usize {
        self.line_range.start
    }

    /// 获取结束行号
    pub fn end_line(&self) -> usize {
        self.line_range.end
    }

    /// 获取行数
    pub fn line_count(&self) -> usize {
        self.line_range.end - self.line_range.start
    }
}

// ========== 具体 Block 类型实现 ==========

/// 图片块
///
/// 表示文档中的独立图片。
///
/// # 设计原理
/// - 支持多种图片来源：本地文件、网络链接、内嵌数据
/// - alt 文本用于无障碍访问和图片加载失败时显示
/// - title 字段可选，用于提供额外信息
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{ImageBlock, ImageSource, SourceInfo};
///
/// // 创建本地图片块
/// let source = SourceInfo::core("doc.md", 1..2);
/// let image_source = ImageSource::from_path("images/photo.png");
/// let block = ImageBlock::new(image_source, "A beautiful landscape", source)
///     .with_title("Landscape Photo");
///
/// assert_eq!(block.block_type_id(), "image");
/// assert_eq!(block.alt, "A beautiful landscape");
/// ```
#[derive(Clone, Debug)]
pub struct ImageBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 图片来源
    pub image_source: ImageSource,
    /// 替代文本
    pub alt: String,
    /// 标题（可选）
    pub title: Option<String>,
}

impl ImageBlock {
    /// 创建新的图片块
    ///
    /// # 参数
    /// - `image_source`: 图片来源（本地路径、URL 或内嵌数据）
    /// - `alt`: 替代文本，用于无障碍访问
    /// - `source`: 块的来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ImageBlock, ImageSource, SourceInfo};
    ///
    /// let source = SourceInfo::core("doc.md", 1..2);
    /// let image_source = ImageSource::from_url("https://example.com/image.png");
    /// let block = ImageBlock::new(image_source, "Example image", source);
    /// ```
    pub fn new(image_source: ImageSource, alt: impl Into<String>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            image_source,
            alt: alt.into(),
            title: None,
        }
    }

    /// Builder 模式：设置标题
    ///
    /// # 参数
    /// - `title`: 图片标题
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ImageBlock, ImageSource, SourceInfo};
    ///
    /// let source = SourceInfo::core("doc.md", 1..2);
    /// let block = ImageBlock::new(
    ///     ImageSource::from_path("photo.png"),
    ///     "Photo",
    ///     source
    /// ).with_title("My Photo");
    ///
    /// assert_eq!(block.title, Some("My Photo".to_string()));
    /// ```
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl Block for ImageBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "image"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

/// 表格块
///
/// 表示文档中的表格。
///
/// # 设计原理
/// - 表头和数据行分离，便于渲染器处理
/// - 支持列对齐方式设置
/// - 单元格支持富文本内容（Inline）
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{TableBlock, TableCell, ColumnAlignment, SourceInfo};
///
/// let source = SourceInfo::core("doc.md", 1..5);
///
/// // 创建表头
/// let headers = vec![
///     TableCell::from_text("Name"),
///     TableCell::from_text("Age"),
/// ];
///
/// // 创建数据行
/// let rows = vec![
///     vec![TableCell::from_text("Alice"), TableCell::from_text("30")],
///     vec![TableCell::from_text("Bob"), TableCell::from_text("25")],
/// ];
///
/// // 创建表格并设置对齐方式
/// let block = TableBlock::new(headers, rows, source)
///     .with_alignments(vec![ColumnAlignment::Left, ColumnAlignment::Center]);
///
/// assert_eq!(block.block_type_id(), "table");
/// assert_eq!(block.headers.len(), 2);
/// ```
#[derive(Clone, Debug)]
pub struct TableBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 表头单元格
    pub headers: Vec<TableCell>,
    /// 数据行
    pub rows: Vec<Vec<TableCell>>,
    /// 列对齐方式
    pub alignments: Vec<ColumnAlignment>,
}

impl TableBlock {
    /// 创建新的表格
    ///
    /// # 参数
    /// - `headers`: 表头单元格集合
    /// - `rows`: 数据行集合
    /// - `source`: 块的来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{TableBlock, TableCell, SourceInfo};
    ///
    /// let source = SourceInfo::core("doc.md", 1..5);
    /// let headers = vec![TableCell::from_text("Column 1")];
    /// let rows = vec![vec![TableCell::from_text("Data")]];
    ///
    /// let block = TableBlock::new(headers, rows, source);
    /// ```
    pub fn new(headers: Vec<TableCell>, rows: Vec<Vec<TableCell>>, source: SourceInfo) -> Self {
        let alignments = vec![ColumnAlignment::default(); headers.len()];
        Self {
            id: BlockId::new(),
            source,
            headers,
            rows,
            alignments,
        }
    }

    /// Builder 模式：设置对齐方式
    ///
    /// # 参数
    /// - `alignments`: 列对齐方式集合
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{TableBlock, TableCell, ColumnAlignment, SourceInfo};
    ///
    /// let source = SourceInfo::core("doc.md", 1..5);
    /// let headers = vec![TableCell::from_text("A"), TableCell::from_text("B")];
    /// let rows = vec![];
    ///
    /// let block = TableBlock::new(headers, rows, source)
    ///     .with_alignments(vec![ColumnAlignment::Left, ColumnAlignment::Right]);
    /// ```
    pub fn with_alignments(mut self, alignments: Vec<ColumnAlignment>) -> Self {
        self.alignments = alignments;
        self
    }

    /// 获取列数
    pub fn column_count(&self) -> usize {
        self.headers.len()
    }

    /// 获取行数（不包括表头）
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
}

impl Block for TableBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "table"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

/// 分隔线块
///
/// 表示文档中的水平分隔线。
///
/// # 设计原理
/// - 简单的结构，仅包含 ID 和来源信息
/// - 用于分隔文档的不同部分
/// - 对应 Markdown 中的 `---` 或 `***`
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{ThematicBreakBlock, SourceInfo};
///
/// let source = SourceInfo::core("doc.md", 5..6);
/// let block = ThematicBreakBlock::new(source);
///
/// assert_eq!(block.block_type_id(), "thematic_break");
/// ```
#[derive(Clone, Debug)]
pub struct ThematicBreakBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
}

impl ThematicBreakBlock {
    /// 创建新的分隔线块
    ///
    /// # 参数
    /// - `source`: 块的来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ThematicBreakBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("doc.md", 5..6);
    /// let block = ThematicBreakBlock::new(source);
    /// ```
    pub fn new(source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
        }
    }
}

impl Block for ThematicBreakBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "thematic_break"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

// ========== 标准块类型实现 ==========

/// 标题块
///
/// 表示文档中的标题，支持 1-6 级。
///
/// # 设计原理
/// - 标题级别限制在 1-6 范围内，超出范围会自动调整
/// - 继承 `TextContent` trait，支持富文本内容
/// - 通过 `heading_level()` 返回标题级别，便于目录生成
///
/// # 使用示例
/// ```
/// use pajo_core::model::{HeadingBlock, Block, TextContent, Inline, SourceInfo};
///
/// let source = SourceInfo::core("test.md", 1..2);
/// let heading = HeadingBlock::new(1, vec![Inline::text("Introduction")], source);
///
/// assert_eq!(heading.level(), 1);
/// assert_eq!(heading.heading_level(), Some(1));
/// assert_eq!(heading.inlines().len(), 1);
/// ```
#[derive(Clone, Debug)]
pub struct HeadingBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 标题级别 (1-6)
    pub level: u8,
    /// 行内内容
    pub inlines: Vec<Inline>,
}

impl HeadingBlock {
    /// 创建新的标题块
    ///
    /// # 参数
    /// - `level`: 标题级别，会自动限制在 1-6 范围内
    /// - `inlines`: 行内内容
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{HeadingBlock, Inline, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.md", 1..2);
    /// let heading = HeadingBlock::new(1, vec![Inline::text("Title")], source);
    /// assert_eq!(heading.level(), 1);
    /// ```
    pub fn new(level: u8, inlines: Vec<Inline>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            level: level.min(6).max(1),
            inlines,
        }
    }

    /// Builder 模式：设置级别
    ///
    /// # 参数
    /// - `level`: 标题级别，会自动限制在 1-6 范围内
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{HeadingBlock, Inline, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.md", 1..2);
    /// let heading = HeadingBlock::new(1, vec![Inline::text("Title")], source)
    ///     .with_level(2);
    /// assert_eq!(heading.level(), 2);
    /// ```
    pub fn with_level(mut self, level: u8) -> Self {
        self.level = level.min(6).max(1);
        self
    }

    /// 获取标题级别
    ///
    /// 返回标题级别，范围始终为 1-6。
    pub fn level(&self) -> u8 {
        self.level
    }
}

impl Block for HeadingBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "heading"
    }

    fn heading_level(&self) -> Option<u8> {
        Some(self.level)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl TextContent for HeadingBlock {
    fn inlines(&self) -> &[Inline] {
        &self.inlines
    }
}

/// 段落块
///
/// 表示文档中的段落，包含行内内容。
///
/// # 设计原理
/// - 段落是文档的基本文本单元
/// - 继承 `TextContent` trait，支持富文本格式
/// - 提供便捷的 `from_text()` 方法，用于创建纯文本段落
///
/// # 使用示例
/// ```
/// use pajo_core::model::{ParagraphBlock, Block, TextContent, Inline, SourceInfo};
///
/// let source = SourceInfo::core("test.md", 1..2);
///
/// // 从行内内容创建
/// let paragraph = ParagraphBlock::new(
///     vec![Inline::text("Hello, "), Inline::strong(vec![Inline::text("World")])],
///     source.clone()
/// );
/// assert_eq!(paragraph.inlines().len(), 2);
///
/// // 从纯文本创建
/// let simple = ParagraphBlock::from_text("Simple text", source);
/// assert_eq!(simple.inlines().len(), 1);
/// ```
#[derive(Clone, Debug)]
pub struct ParagraphBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 行内内容
    pub inlines: Vec<Inline>,
}

impl ParagraphBlock {
    /// 创建新的段落块
    ///
    /// # 参数
    /// - `inlines`: 行内内容
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{ParagraphBlock, Inline, SourceInfo, TextContent};
    ///
    /// let source = SourceInfo::core("test.md", 1..2);
    /// let paragraph = ParagraphBlock::new(
    ///     vec![Inline::text("Hello")],
    ///     source
    /// );
    /// assert_eq!(paragraph.inlines().len(), 1);
    /// ```
    pub fn new(inlines: Vec<Inline>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            inlines,
        }
    }

    /// 从文本创建段落
    ///
    /// 便捷方法，用于创建包含单个纯文本的段落。
    ///
    /// # 参数
    /// - `text`: 文本内容
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{ParagraphBlock, Inline, SourceInfo, TextContent};
    ///
    /// let source = SourceInfo::core("test.md", 1..2);
    /// let paragraph = ParagraphBlock::from_text("Simple text", source);
    /// assert_eq!(paragraph.inlines().len(), 1);
    /// ```
    pub fn from_text(text: impl Into<String>, source: SourceInfo) -> Self {
        Self::new(vec![Inline::text(text)], source)
    }
}

impl Block for ParagraphBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "paragraph"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl TextContent for ParagraphBlock {
    fn inlines(&self) -> &[Inline] {
        &self.inlines
    }
}

/// 代码块
///
/// 表示文档中的代码块，包含原始代码内容和语言标识。
///
/// # 设计原理
/// - 代码块保持原始内容，不解析为 Inline
/// - 语言标识符用于语法高亮
/// - 保持原始格式，避免不必要的转换
///
/// # 使用示例
/// ```
/// use pajo_core::model::{Block, CodeBlock, RawContent, SourceInfo};
///
/// // 创建简单的代码块
/// let source = SourceInfo::core("example.rs", 1..10);
/// let block = CodeBlock::new("fn main() {}", source);
///
/// // 创建带语言标识的代码块
/// let source2 = SourceInfo::core("example.rs", 1..10);
/// let block = CodeBlock::with_code("fn main() {}", "rust", source2);
///
/// // 使用 Builder 模式
/// let source3 = SourceInfo::core("example.py", 1..5);
/// let block = CodeBlock::new("print('hello')", source3)
///     .with_language("python");
///
/// // 访问内容
/// assert_eq!(block.content(), "print('hello')");
/// assert_eq!(block.language(), Some("python"));
/// ```
#[derive(Clone, Debug)]
pub struct CodeBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 代码语言（如 "rust", "python"）
    pub language: Option<String>,
    /// 原始代码内容
    pub content: String,
}

impl CodeBlock {
    /// 创建新的代码块
    ///
    /// # 参数
    /// - `content`: 代码内容
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{CodeBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.rs", 1..5);
    /// let block = CodeBlock::new("fn main() {}", source);
    /// ```
    pub fn new(content: impl Into<String>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            language: None,
            content: content.into(),
        }
    }

    /// Builder 模式：设置语言
    ///
    /// # 参数
    /// - `language`: 代码语言标识符
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{CodeBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.rs", 1..5);
    /// let block = CodeBlock::new("fn main() {}", source)
    ///     .with_language("rust");
    /// ```
    pub fn with_language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// 从代码和语言创建
    ///
    /// # 参数
    /// - `content`: 代码内容
    /// - `language`: 代码语言标识符
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{CodeBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.rs", 1..5);
    /// let block = CodeBlock::with_code("fn main() {}", "rust", source);
    /// ```
    pub fn with_code(
        content: impl Into<String>,
        language: impl Into<String>,
        source: SourceInfo,
    ) -> Self {
        Self {
            id: BlockId::new(),
            source,
            language: Some(language.into()),
            content: content.into(),
        }
    }

    /// 获取语言标识
    ///
    /// 返回代码块的语言标识符，如 "rust", "python" 等。
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }
}

impl Block for CodeBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "code"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl RawContent for CodeBlock {
    fn content(&self) -> &str {
        &self.content
    }
}

// ========== 容器块类型 ==========

/// 引用块
///
/// 表示文档中的引用块，包含子块。
///
/// # 设计原理
/// - 引用块是一种容器块，可以包含任意类型的子块
/// - 支持嵌套结构，引用块内可以包含其他引用块
/// - 通过 `ContainerContent` trait 提供统一的子块访问接口
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{QuoteBlock, Block, SourceInfo, DividerBlock};
///
/// let source = SourceInfo::core("test.md", 1..5);
/// let children = vec![Box::new(DividerBlock::new(source.clone()))];
/// let quote = QuoteBlock::new(children, source);
///
/// assert_eq!(quote.block_type_id(), "quote");
/// assert_eq!(quote.children().len(), 1);
/// ```
pub struct QuoteBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 子块
    pub children: Vec<Box<dyn Block>>,
}

impl Clone for QuoteBlock {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            source: self.source.clone(),
            children: self.children.iter().map(|c| c.clone_box()).collect(),
        }
    }
}

impl std::fmt::Debug for QuoteBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuoteBlock")
            .field("id", &self.id)
            .field("source", &self.source)
            .field("children", &self.children.iter().map(|c| c.block_type_id()).collect::<Vec<_>>())
            .finish()
    }
}

impl QuoteBlock {
    /// 创建新的引用块
    ///
    /// # 参数
    /// - `children`: 子块集合
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{QuoteBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.md", 1..5);
    /// let quote = QuoteBlock::new(vec![], source);
    /// ```
    pub fn new(children: Vec<Box<dyn Block>>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            children,
        }
    }

    /// 创建空引用块
    ///
    /// # 参数
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{QuoteBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.md", 1..5);
    /// let quote = QuoteBlock::empty(source);
    /// assert_eq!(quote.children().len(), 0);
    /// ```
    pub fn empty(source: SourceInfo) -> Self {
        Self::new(vec![], source)
    }
}

impl Block for QuoteBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "quote"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl ContainerContent for QuoteBlock {
    fn children(&self) -> &[Box<dyn Block>] {
        &self.children
    }
}

/// 列表块
///
/// 表示有序或无序列表。
///
/// # 设计原理
/// - 列表块是一种容器块，包含 `ListItemBlock` 作为子块
/// - 支持有序列表和无序列表两种类型
/// - 有序列表支持自定义起始序号
/// - 通过 `ContainerContent` trait 提供统一的子块访问接口
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{ListBlock, Block, SourceInfo, ListItemBlock, ListItemMarker};
///
/// let source = SourceInfo::core("test.md", 1..5);
///
/// // 创建无序列表
/// let unordered = ListBlock::unordered(vec![], source.clone());
/// assert!(!unordered.ordered);
///
/// // 创建有序列表
/// let ordered = ListBlock::ordered(vec![], 1, source);
/// assert!(ordered.ordered);
/// assert_eq!(ordered.start, 1);
/// ```
pub struct ListBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 是否为有序列表
    pub ordered: bool,
    /// 有序列表起始序号
    pub start: usize,
    /// 子块（ListItemBlock）
    pub children: Vec<Box<dyn Block>>,
}

impl Clone for ListBlock {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            source: self.source.clone(),
            ordered: self.ordered,
            start: self.start,
            children: self.children.iter().map(|c| c.clone_box()).collect(),
        }
    }
}

impl std::fmt::Debug for ListBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListBlock")
            .field("id", &self.id)
            .field("source", &self.source)
            .field("ordered", &self.ordered)
            .field("start", &self.start)
            .field("children", &self.children.iter().map(|c| c.block_type_id()).collect::<Vec<_>>())
            .finish()
    }
}

impl ListBlock {
    /// 创建无序列表
    ///
    /// # 参数
    /// - `children`: 子块集合（通常是 ListItemBlock）
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ListBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.md", 1..5);
    /// let list = ListBlock::unordered(vec![], source);
    /// assert!(!list.ordered);
    /// ```
    pub fn unordered(children: Vec<Box<dyn Block>>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            ordered: false,
            start: 1,
            children,
        }
    }

    /// 创建有序列表
    ///
    /// # 参数
    /// - `children`: 子块集合（通常是 ListItemBlock）
    /// - `start`: 起始序号
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ListBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.md", 1..5);
    /// let list = ListBlock::ordered(vec![], 1, source);
    /// assert!(list.ordered);
    /// assert_eq!(list.start, 1);
    /// ```
    pub fn ordered(children: Vec<Box<dyn Block>>, start: usize, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            ordered: true,
            start,
            children,
        }
    }
}

impl Block for ListBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "list"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl ContainerContent for ListBlock {
    fn children(&self) -> &[Box<dyn Block>] {
        &self.children
    }
}

/// 列表项块
///
/// 表示列表中的一项。
///
/// # 设计原理
/// - 列表项是一种容器块，可以包含任意类型的子块
/// - 支持普通列表项和任务列表项（带勾选框）
/// - 通过 `marker` 区分不同的列表项标记
/// - 通过 `ContainerContent` trait 提供统一的子块访问接口
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{ListItemBlock, Block, SourceInfo, ListItemMarker};
///
/// let source = SourceInfo::core("test.md", 1..2);
///
/// // 创建普通列表项
/// let item = ListItemBlock::new(ListItemMarker::bullet('*'), vec![], source.clone());
/// assert!(item.checked.is_none());
///
/// // 创建任务列表项
/// let task = ListItemBlock::task(true, vec![], source);
/// assert_eq!(task.checked, Some(true));
/// ```
pub struct ListItemBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 列表项标记
    pub marker: ListItemMarker,
    /// 任务列表勾选状态（None 表示非任务列表）
    pub checked: Option<bool>,
    /// 子块
    pub children: Vec<Box<dyn Block>>,
}

impl Clone for ListItemBlock {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            source: self.source.clone(),
            marker: self.marker.clone(),
            checked: self.checked,
            children: self.children.iter().map(|c| c.clone_box()).collect(),
        }
    }
}

impl std::fmt::Debug for ListItemBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListItemBlock")
            .field("id", &self.id)
            .field("source", &self.source)
            .field("marker", &self.marker)
            .field("checked", &self.checked)
            .field("children", &self.children.iter().map(|c| c.block_type_id()).collect::<Vec<_>>())
            .finish()
    }
}

impl ListItemBlock {
    /// 创建列表项
    ///
    /// # 参数
    /// - `marker`: 列表项标记
    /// - `children`: 子块集合
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ListItemBlock, SourceInfo, ListItemMarker};
    ///
    /// let source = SourceInfo::core("test.md", 1..2);
    /// let item = ListItemBlock::new(ListItemMarker::bullet('*'), vec![], source);
    /// assert!(item.checked.is_none());
    /// ```
    pub fn new(marker: ListItemMarker, children: Vec<Box<dyn Block>>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            marker,
            checked: None,
            children,
        }
    }

    /// 创建任务列表项
    ///
    /// # 参数
    /// - `checked`: 勾选状态
    /// - `children`: 子块集合
    /// - `source`: 来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ListItemBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("test.md", 1..2);
    /// let task = ListItemBlock::task(true, vec![], source);
    /// assert_eq!(task.checked, Some(true));
    /// ```
    pub fn task(checked: bool, children: Vec<Box<dyn Block>>, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            source,
            marker: ListItemMarker::Bullet(' '),
            checked: Some(checked),
            children,
        }
    }
}

impl Block for ListItemBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "list_item"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

impl ContainerContent for ListItemBlock {
    fn children(&self) -> &[Box<dyn Block>] {
        &self.children
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ListItemMarker;

    /// 测试用的简单块实现
    struct TestBlock {
        id: BlockId,
        source: SourceInfo,
        level: Option<u8>,
    }

    impl TestBlock {
        fn new(source: SourceInfo, level: Option<u8>) -> Self {
            Self {
                id: BlockId::new(),
                source,
                level,
            }
        }
    }

    impl Block for TestBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            "test.block"
        }

        fn heading_level(&self) -> Option<u8> {
            self.level
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(TestBlock {
                id: self.id.clone(),
                source: self.source.clone(),
                level: self.level,
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("TestBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .field("level", &self.level)
                .finish()
        }
    }

    /// 测试用的分隔线块
    struct DividerBlock {
        id: BlockId,
        source: SourceInfo,
    }

    impl DividerBlock {
        fn new(source: SourceInfo) -> Self {
            Self {
                id: BlockId::new(),
                source,
            }
        }
    }

    impl Block for DividerBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            "divider"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(DividerBlock {
                id: self.id.clone(),
                source: self.source.clone(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("DividerBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .finish()
        }
    }

    #[test]
    fn test_block_trait_basic() {
        let source = SourceInfo::core("test.md", 1..5);
        let block = TestBlock::new(source.clone(), Some(1));

        assert!(!block.id().as_uuid().is_nil());
        assert_eq!(block.heading_level(), Some(1));
        assert_eq!(block.block_type_id(), "test.block");
        assert_eq!(block.source().file, PathBuf::from("test.md"));
    }

    #[test]
    fn test_divider_block() {
        let source = SourceInfo::core("test.md", 1..5);
        let block = DividerBlock::new(source.clone());

        assert!(!block.id().as_uuid().is_nil());
        assert_eq!(block.heading_level(), None);
        assert_eq!(block.block_type_id(), "divider");
        assert_eq!(block.source().file, PathBuf::from("test.md"));
    }

    #[test]
    fn test_block_as_any() {
        let source = SourceInfo::core("test.md", 1..5);
        let test_block = TestBlock::new(source, Some(2));

        // 通过 as_any 向下转型
        let any_ref = test_block.as_any();
        let downcast_result = any_ref.downcast_ref::<TestBlock>();
        assert!(downcast_result.is_some());
        assert_eq!(downcast_result.unwrap().heading_level(), Some(2));
    }

    #[test]
    fn test_source_info() {
        let source = SourceInfo::new(
            "test.md",
            10..20,
            PluginId::core(),
            PluginId::new("markdown"),
        );

        assert_eq!(source.start_line(), 10);
        assert_eq!(source.end_line(), 20);
        assert_eq!(source.line_count(), 10);
    }

    #[test]
    fn test_source_info_single_line() {
        let source = SourceInfo::single_line("test.md", 5, PluginId::core(), PluginId::core());

        assert_eq!(source.start_line(), 5);
        assert_eq!(source.line_count(), 1);
    }

    #[test]
    fn test_block_send_sync() {
        // 验证 Block trait 对象可以安全地在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Box<dyn Block>>();
    }

    // ========== 共享 Trait 测试 ==========

    /// 测试用的文本块
    struct TextBlock {
        id: BlockId,
        source: SourceInfo,
        inlines: Vec<Inline>,
    }

    impl TextBlock {
        fn new(source: SourceInfo, inlines: Vec<Inline>) -> Self {
            Self {
                id: BlockId::new(),
                source,
                inlines,
            }
        }
    }

    impl Block for TextBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            "text"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(TextBlock {
                id: self.id.clone(),
                source: self.source.clone(),
                inlines: self.inlines.clone(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("TextBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .field("inlines", &self.inlines)
                .finish()
        }
    }

    impl TextContent for TextBlock {
        fn inlines(&self) -> &[Inline] {
            &self.inlines
        }
    }

    /// 测试用的简单代码块（用于 RawContent trait 测试）
    struct TestCodeBlock {
        id: BlockId,
        source: SourceInfo,
        content: String,
    }

    impl TestCodeBlock {
        fn new(source: SourceInfo, content: String) -> Self {
            Self {
                id: BlockId::new(),
                source,
                content,
            }
        }
    }

    impl Block for TestCodeBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            "test.code"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(TestCodeBlock {
                id: self.id.clone(),
                source: self.source.clone(),
                content: self.content.clone(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("TestCodeBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .field("content", &self.content)
                .finish()
        }
    }

    impl RawContent for TestCodeBlock {
        fn content(&self) -> &str {
            &self.content
        }
    }

    /// 测试用的容器块
    struct ContainerBlock {
        id: BlockId,
        source: SourceInfo,
        children: Vec<Box<dyn Block>>,
    }

    impl ContainerBlock {
        fn new(source: SourceInfo, children: Vec<Box<dyn Block>>) -> Self {
            Self {
                id: BlockId::new(),
                source,
                children,
            }
        }
    }

    impl Block for ContainerBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            "container"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(ContainerBlock {
                id: self.id.clone(),
                source: self.source.clone(),
                children: self.children.iter().map(|c| c.clone_box()).collect(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("ContainerBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .field("children", &self.children.iter().map(|c| c.block_type_id()).collect::<Vec<_>>())
                .finish()
        }
    }

    impl ContainerContent for ContainerBlock {
        fn children(&self) -> &[Box<dyn Block>] {
            &self.children
        }
    }

    #[test]
    fn test_text_content_trait() {
        let source = SourceInfo::core("test.md", 1..2);
        let inlines = vec![
            Inline::text("Hello "),
            Inline::strong(vec![Inline::text("World")]),
        ];
        let block = TextBlock::new(source, inlines);

        assert_eq!(block.inlines().len(), 2);
        assert_eq!(block.block_type_id(), "text");
    }

    #[test]
    fn test_raw_content_trait() {
        let source = SourceInfo::core("test.rs", 1..10);
        let code = "fn main() {\n    println!(\"Hello\");\n}";
        let block = TestCodeBlock::new(source, code.to_string());

        assert_eq!(block.content(), code);
        assert_eq!(block.block_type_id(), "test.code");
    }

    #[test]
    fn test_container_content_trait() {
        let source = SourceInfo::core("test.md", 1..5);
        let child1 = Box::new(DividerBlock::new(SourceInfo::core("test.md", 2..3)));
        let child2 = Box::new(DividerBlock::new(SourceInfo::core("test.md", 3..4)));
        let block = ContainerBlock::new(source, vec![child1, child2]);

        assert_eq!(block.children().len(), 2);
        assert_eq!(block.block_type_id(), "container");
    }

    #[test]
    fn test_trait_composition() {
        // 测试 trait 组合：一个类型可以同时实现多个 trait
        let source = SourceInfo::core("test.md", 1..2);
        let block = TextBlock::new(source, vec![Inline::text("test")]);

        // 可以作为 Block 使用
        let _: &dyn Block = &block;
        // 也可以作为 TextContent 使用
        let _: &dyn TextContent = &block;
    }

    #[test]
    fn test_shared_traits_send_sync() {
        // 验证共享 trait 对象可以安全地在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Box<dyn TextContent>>();
        assert_send_sync::<Box<dyn RawContent>>();
        assert_send_sync::<Box<dyn ContainerContent>>();
    }

    // ========== 标准块类型测试 ==========

    #[test]
    fn test_heading_block_basic() {
        let source = SourceInfo::core("test.md", 1..2);
        let heading = HeadingBlock::new(1, vec![Inline::text("Introduction")], source);

        assert!(!heading.id().as_uuid().is_nil());
        assert_eq!(heading.level(), 1);
        assert_eq!(heading.heading_level(), Some(1));
        assert_eq!(heading.block_type_id(), "heading");
        assert_eq!(heading.inlines().len(), 1);
    }

    #[test]
    fn test_heading_block_level_clamping() {
        let source = SourceInfo::core("test.md", 1..2);

        // 测试级别超出上限
        let heading = HeadingBlock::new(10, vec![Inline::text("Title")], source.clone());
        assert_eq!(heading.level(), 6);

        // 测试级别低于下限
        let heading = HeadingBlock::new(0, vec![Inline::text("Title")], source.clone());
        assert_eq!(heading.level(), 1);

        // 测试正常级别
        let heading = HeadingBlock::new(3, vec![Inline::text("Title")], source);
        assert_eq!(heading.level(), 3);
    }

    #[test]
    fn test_heading_block_with_level() {
        let source = SourceInfo::core("test.md", 1..2);
        let heading = HeadingBlock::new(1, vec![Inline::text("Title")], source).with_level(2);

        assert_eq!(heading.level(), 2);
    }

    #[test]
    fn test_heading_block_rich_content() {
        let source = SourceInfo::core("test.md", 1..2);
        let heading = HeadingBlock::new(
            1,
            vec![
                Inline::text("Hello "),
                Inline::strong(vec![Inline::text("World")]),
            ],
            source,
        );

        assert_eq!(heading.inlines().len(), 2);
    }

    #[test]
    fn test_heading_block_as_any() {
        let source = SourceInfo::core("test.md", 1..2);
        let heading = HeadingBlock::new(1, vec![Inline::text("Title")], source);

        // 通过 as_any 向下转型
        let any_ref = heading.as_any();
        let downcast_result = any_ref.downcast_ref::<HeadingBlock>();
        assert!(downcast_result.is_some());
        assert_eq!(downcast_result.unwrap().level(), 1);
    }

    #[test]
    fn test_paragraph_block_basic() {
        let source = SourceInfo::core("test.md", 1..2);
        let paragraph = ParagraphBlock::new(
            vec![
                Inline::text("Hello, "),
                Inline::strong(vec![Inline::text("World")]),
            ],
            source,
        );

        assert!(!paragraph.id().as_uuid().is_nil());
        assert_eq!(paragraph.heading_level(), None);
        assert_eq!(paragraph.block_type_id(), "paragraph");
        assert_eq!(paragraph.inlines().len(), 2);
    }

    #[test]
    fn test_paragraph_block_from_text() {
        let source = SourceInfo::core("test.md", 1..2);
        let paragraph = ParagraphBlock::from_text("Simple text", source);

        assert_eq!(paragraph.inlines().len(), 1);
        assert_eq!(paragraph.block_type_id(), "paragraph");
    }

    #[test]
    fn test_paragraph_block_as_any() {
        let source = SourceInfo::core("test.md", 1..2);
        let paragraph = ParagraphBlock::from_text("Test", source);

        // 通过 as_any 向下转型
        let any_ref = paragraph.as_any();
        let downcast_result = any_ref.downcast_ref::<ParagraphBlock>();
        assert!(downcast_result.is_some());
        assert_eq!(downcast_result.unwrap().inlines().len(), 1);
    }

    #[test]
    fn test_paragraph_block_trait_composition() {
        let source = SourceInfo::core("test.md", 1..2);
        let paragraph = ParagraphBlock::from_text("Test", source);

        // 可以作为 Block 使用
        let _: &dyn Block = &paragraph;
        // 也可以作为 TextContent 使用
        let _: &dyn TextContent = &paragraph;
    }

    #[test]
    fn test_heading_block_trait_composition() {
        let source = SourceInfo::core("test.md", 1..2);
        let heading = HeadingBlock::new(1, vec![Inline::text("Title")], source);

        // 可以作为 Block 使用
        let _: &dyn Block = &heading;
        // 也可以作为 TextContent 使用
        let _: &dyn TextContent = &heading;
    }

    #[test]
    fn test_standard_blocks_send_sync() {
        // 验证标准块类型可以安全地在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<HeadingBlock>();
        assert_send_sync::<ParagraphBlock>();
        assert_send_sync::<Box<dyn TextContent>>();
    }

    // ========== CodeBlock 正式实现测试 ==========

    #[test]
    fn test_code_block_new() {
        let source = SourceInfo::core("test.rs", 1..10);
        let block = CodeBlock::new("fn main() {}", source.clone());

        assert!(!block.id().as_uuid().is_nil());
        assert_eq!(block.block_type_id(), "code");
        assert_eq!(block.content(), "fn main() {}");
        assert_eq!(block.language(), None);
        assert_eq!(block.source().file, PathBuf::from("test.rs"));
    }

    #[test]
    fn test_code_block_with_language() {
        let source = SourceInfo::core("test.rs", 1..10);
        let block = CodeBlock::new("fn main() {}", source).with_language("rust");

        assert_eq!(block.language(), Some("rust"));
        assert_eq!(block.content(), "fn main() {}");
    }

    #[test]
    fn test_code_block_with_code() {
        let source = SourceInfo::core("test.py", 1..5);
        let block = CodeBlock::with_code("print('hello')", "python", source);

        assert_eq!(block.language(), Some("python"));
        assert_eq!(block.content(), "print('hello')");
        assert_eq!(block.block_type_id(), "code");
    }

    #[test]
    fn test_code_block_as_any() {
        let source = SourceInfo::core("test.rs", 1..10);
        let block = CodeBlock::new("fn main() {}", source);

        // 通过 as_any 向下转型
        let any_ref = block.as_any();
        let downcast_result = any_ref.downcast_ref::<CodeBlock>();
        assert!(downcast_result.is_some());
        assert_eq!(downcast_result.unwrap().content(), "fn main() {}");
    }

    #[test]
    fn test_code_block_clone() {
        let source = SourceInfo::core("test.rs", 1..10);
        let block = CodeBlock::with_code("fn main() {}", "rust", source);
        let cloned = block.clone();

        assert_eq!(block.content(), cloned.content());
        assert_eq!(block.language(), cloned.language());
        // Clone 后 ID 应该相同
        assert_eq!(block.id(), cloned.id());
    }

    #[test]
    fn test_code_block_raw_content_trait() {
        let source = SourceInfo::core("test.rs", 1..10);
        let block = CodeBlock::new("let x = 1;", source);

        // 可以作为 RawContent trait 对象使用
        let raw_content: &dyn RawContent = &block;
        assert_eq!(raw_content.content(), "let x = 1;");
    }

    #[test]
    fn test_code_block_block_trait() {
        let source = SourceInfo::core("test.rs", 1..10);
        let block = CodeBlock::new("fn main() {}", source.clone());

        // 可以作为 Block trait 对象使用
        let block_trait: &dyn Block = &block;
        assert_eq!(block_trait.block_type_id(), "code");
        assert_eq!(block_trait.source().file, PathBuf::from("test.rs"));
        assert_eq!(block_trait.heading_level(), None);
    }

    #[test]
    fn test_code_block_multiline() {
        let source = SourceInfo::core("test.rs", 1..5);
        let code = r#"fn main() {
    println!("Hello");
}"#;
        let block = CodeBlock::with_code(code, "rust", source);

        assert_eq!(block.content(), code);
        assert_eq!(block.language(), Some("rust"));
    }

    // ========== ImageBlock 测试 ==========

    #[test]
    fn test_image_block_basic() {
        let source = SourceInfo::core("doc.md", 1..2);
        let image_source = ImageSource::from_path("photo.png");
        let block = ImageBlock::new(image_source, "A photo", source.clone());

        assert!(!block.id().as_uuid().is_nil());
        assert_eq!(block.block_type_id(), "image");
        assert_eq!(block.alt, "A photo");
        assert_eq!(block.title, None);
        assert_eq!(block.source().file, PathBuf::from("doc.md"));
    }

    #[test]
    fn test_image_block_with_title() {
        let source = SourceInfo::core("doc.md", 1..2);
        let image_source = ImageSource::from_url("https://example.com/image.png");
        let block = ImageBlock::new(image_source, "Example", source).with_title("Example Image");

        assert_eq!(block.title, Some("Example Image".to_string()));
    }

    #[test]
    fn test_image_block_from_url() {
        let source = SourceInfo::core("doc.md", 1..2);
        let image_source = ImageSource::from_url("https://example.com/photo.jpg");
        let block = ImageBlock::new(image_source.clone(), "Remote image", source);

        assert_eq!(block.image_source, image_source);
        assert!(block.image_source.is_remote());
    }

    #[test]
    fn test_image_block_from_data() {
        let source = SourceInfo::core("doc.md", 1..2);
        let data = vec![0x89, 0x50, 0x4E, 0x47];
        let image_source = ImageSource::from_data(data.clone());
        let block = ImageBlock::new(image_source, "Embedded image", source);

        assert!(block.image_source.is_embedded());
    }

    #[test]
    fn test_image_block_as_any() {
        let source = SourceInfo::core("doc.md", 1..2);
        let image_source = ImageSource::from_path("test.png");
        let block = ImageBlock::new(image_source, "Test", source);

        let any_ref = block.as_any();
        let downcast = any_ref.downcast_ref::<ImageBlock>();
        assert!(downcast.is_some());
        assert_eq!(downcast.unwrap().alt, "Test");
    }

    // ========== TableBlock 测试 ==========

    #[test]
    fn test_table_block_basic() {
        let source = SourceInfo::core("doc.md", 1..5);
        let headers = vec![TableCell::from_text("Name"), TableCell::from_text("Age")];
        let rows = vec![
            vec![TableCell::from_text("Alice"), TableCell::from_text("30")],
            vec![TableCell::from_text("Bob"), TableCell::from_text("25")],
        ];

        let block = TableBlock::new(headers, rows, source.clone());

        assert!(!block.id().as_uuid().is_nil());
        assert_eq!(block.block_type_id(), "table");
        assert_eq!(block.column_count(), 2);
        assert_eq!(block.row_count(), 2);
        assert_eq!(block.alignments.len(), 2);
        // 默认对齐方式应该是 None
        assert_eq!(block.alignments[0], ColumnAlignment::None);
    }

    #[test]
    fn test_table_block_with_alignments() {
        let source = SourceInfo::core("doc.md", 1..5);
        let headers = vec![
            TableCell::from_text("Left"),
            TableCell::from_text("Center"),
            TableCell::from_text("Right"),
        ];
        let rows = vec![];

        let block = TableBlock::new(headers, rows, source).with_alignments(vec![
            ColumnAlignment::Left,
            ColumnAlignment::Center,
            ColumnAlignment::Right,
        ]);

        assert_eq!(block.alignments.len(), 3);
        assert!(block.alignments[0].is_left());
        assert!(block.alignments[1].is_center());
        assert!(block.alignments[2].is_right());
    }

    #[test]
    fn test_table_block_empty() {
        let source = SourceInfo::core("doc.md", 1..2);
        let headers = vec![TableCell::from_text("Header")];
        let rows = vec![];

        let block = TableBlock::new(headers, rows, source);

        assert_eq!(block.column_count(), 1);
        assert_eq!(block.row_count(), 0);
    }

    #[test]
    fn test_table_block_with_rich_content() {
        let source = SourceInfo::core("doc.md", 1..5);
        let headers = vec![TableCell::from_text("Content")];

        // 创建包含富文本的单元格
        let rich_cell = TableCell::from_inlines(vec![
            Inline::text("Hello "),
            Inline::strong(vec![Inline::text("World")]),
        ]);
        let rows = vec![vec![rich_cell]];

        let block = TableBlock::new(headers, rows, source);

        assert_eq!(block.rows[0][0].inlines.len(), 2);
    }

    #[test]
    fn test_table_block_as_any() {
        let source = SourceInfo::core("doc.md", 1..5);
        let headers = vec![TableCell::from_text("Test")];
        let rows = vec![];
        let block = TableBlock::new(headers, rows, source);

        let any_ref = block.as_any();
        let downcast = any_ref.downcast_ref::<TableBlock>();
        assert!(downcast.is_some());
        assert_eq!(downcast.unwrap().column_count(), 1);
    }

    // ========== ThematicBreakBlock 测试 ==========

    #[test]
    fn test_thematic_break_block_basic() {
        let source = SourceInfo::core("doc.md", 5..6);
        let block = ThematicBreakBlock::new(source.clone());

        assert!(!block.id().as_uuid().is_nil());
        assert_eq!(block.block_type_id(), "thematic_break");
        assert_eq!(block.source().file, PathBuf::from("doc.md"));
        assert_eq!(block.source().line_range, 5..6);
    }

    #[test]
    fn test_thematic_break_block_no_heading() {
        let source = SourceInfo::core("doc.md", 5..6);
        let block = ThematicBreakBlock::new(source);

        // 分隔线块不应该有标题级别
        assert_eq!(block.heading_level(), None);
    }

    #[test]
    fn test_thematic_break_block_as_any() {
        let source = SourceInfo::core("doc.md", 5..6);
        let block = ThematicBreakBlock::new(source);

        let any_ref = block.as_any();
        let downcast = any_ref.downcast_ref::<ThematicBreakBlock>();
        assert!(downcast.is_some());
    }

    #[test]
    fn test_thematic_break_block_send_sync() {
        let source = SourceInfo::core("doc.md", 5..6);
        let block = ThematicBreakBlock::new(source);

        // 验证可以在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ThematicBreakBlock>();
    }

    // ========== 容器块类型测试 ==========

    #[test]
    fn test_quote_block_new() {
        let source = SourceInfo::core("test.md", 1..5);
        let child = Box::new(DividerBlock::new(SourceInfo::core("test.md", 2..3)));
        let quote = QuoteBlock::new(vec![child], source.clone());

        assert!(!quote.id.as_uuid().is_nil());
        assert_eq!(quote.block_type_id(), "quote");
        assert_eq!(quote.children().len(), 1);
        assert_eq!(quote.source().file, PathBuf::from("test.md"));
    }

    #[test]
    fn test_quote_block_empty() {
        let source = SourceInfo::core("test.md", 1..5);
        let quote = QuoteBlock::empty(source);

        assert_eq!(quote.children().len(), 0);
    }

    #[test]
    fn test_quote_block_nested() {
        let source = SourceInfo::core("test.md", 1..10);
        let inner_quote = Box::new(QuoteBlock::empty(SourceInfo::core("test.md", 2..5)));
        let outer_quote = QuoteBlock::new(vec![inner_quote], source);

        assert_eq!(outer_quote.children().len(), 1);
        // 验证嵌套结构
        let inner = outer_quote.children()[0]
            .as_any()
            .downcast_ref::<QuoteBlock>()
            .unwrap();
        assert_eq!(inner.children().len(), 0);
    }

    #[test]
    fn test_quote_block_as_any() {
        let source = SourceInfo::core("test.md", 1..5);
        let quote = QuoteBlock::empty(source);

        let any_ref = quote.as_any();
        let downcast = any_ref.downcast_ref::<QuoteBlock>();
        assert!(downcast.is_some());
    }

    #[test]
    fn test_quote_block_send_sync() {
        let source = SourceInfo::core("test.md", 1..5);
        let quote = QuoteBlock::empty(source);

        // 验证可以在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<QuoteBlock>();
        assert_send_sync::<Box<dyn Block>>();
    }

    #[test]
    fn test_list_block_unordered() {
        let source = SourceInfo::core("test.md", 1..5);
        let list = ListBlock::unordered(vec![], source);

        assert!(!list.ordered);
        assert_eq!(list.start, 1);
        assert_eq!(list.block_type_id(), "list");
        assert_eq!(list.children().len(), 0);
    }

    #[test]
    fn test_list_block_ordered() {
        let source = SourceInfo::core("test.md", 1..5);
        let list = ListBlock::ordered(vec![], 5, source);

        assert!(list.ordered);
        assert_eq!(list.start, 5);
        assert_eq!(list.block_type_id(), "list");
    }

    #[test]
    fn test_list_block_with_items() {
        let source = SourceInfo::core("test.md", 1..10);
        let item1 = Box::new(ListItemBlock::new(
            ListItemMarker::bullet('*'),
            vec![],
            SourceInfo::core("test.md", 2..3),
        ));
        let item2 = Box::new(ListItemBlock::new(
            ListItemMarker::bullet('-'),
            vec![],
            SourceInfo::core("test.md", 3..4),
        ));
        let list = ListBlock::unordered(vec![item1, item2], source);

        assert_eq!(list.children().len(), 2);
    }

    #[test]
    fn test_list_block_as_any() {
        let source = SourceInfo::core("test.md", 1..5);
        let list = ListBlock::unordered(vec![], source);

        let any_ref = list.as_any();
        let downcast = any_ref.downcast_ref::<ListBlock>();
        assert!(downcast.is_some());
    }

    #[test]
    fn test_list_block_send_sync() {
        let source = SourceInfo::core("test.md", 1..5);
        let list = ListBlock::unordered(vec![], source);

        // 验证可以在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ListBlock>();
    }

    #[test]
    fn test_list_item_block_new() {
        let source = SourceInfo::core("test.md", 1..2);
        let item = ListItemBlock::new(ListItemMarker::bullet('*'), vec![], source);

        assert!(!item.id.as_uuid().is_nil());
        assert_eq!(item.block_type_id(), "list_item");
        assert!(item.marker.is_bullet());
        assert_eq!(item.marker.as_bullet(), Some('*'));
        assert!(item.checked.is_none());
        assert_eq!(item.children().len(), 0);
    }

    #[test]
    fn test_list_item_block_numbered() {
        let source = SourceInfo::core("test.md", 1..2);
        let item = ListItemBlock::new(ListItemMarker::number(42), vec![], source);

        assert!(item.marker.is_numbered());
        assert_eq!(item.marker.as_number(), Some(42));
        assert!(item.checked.is_none());
    }

    #[test]
    fn test_list_item_block_task() {
        let source = SourceInfo::core("test.md", 1..2);
        let task = ListItemBlock::task(true, vec![], source);

        assert_eq!(task.checked, Some(true));
        // 任务列表的 marker 是空格
        assert_eq!(task.marker.as_bullet(), Some(' '));
    }

    #[test]
    fn test_list_item_block_task_unchecked() {
        let source = SourceInfo::core("test.md", 1..2);
        let task = ListItemBlock::task(false, vec![], source);

        assert_eq!(task.checked, Some(false));
    }

    #[test]
    fn test_list_item_block_with_children() {
        let source = SourceInfo::core("test.md", 1..5);
        let child = Box::new(DividerBlock::new(SourceInfo::core("test.md", 2..3)));
        let item = ListItemBlock::new(ListItemMarker::bullet('*'), vec![child], source);

        assert_eq!(item.children().len(), 1);
    }

    #[test]
    fn test_list_item_block_nested_list() {
        let source = SourceInfo::core("test.md", 1..10);
        let nested_item = Box::new(ListItemBlock::new(
            ListItemMarker::bullet('-'),
            vec![],
            SourceInfo::core("test.md", 2..3),
        ));
        let nested_list = Box::new(ListBlock::unordered(
            vec![nested_item],
            SourceInfo::core("test.md", 2..4),
        ));
        let parent_item = ListItemBlock::new(
            ListItemMarker::bullet('*'),
            vec![nested_list],
            source,
        );

        assert_eq!(parent_item.children().len(), 1);
        // 验证嵌套的列表
        let nested = parent_item.children()[0]
            .as_any()
            .downcast_ref::<ListBlock>()
            .unwrap();
        assert_eq!(nested.children().len(), 1);
    }

    #[test]
    fn test_list_item_block_as_any() {
        let source = SourceInfo::core("test.md", 1..2);
        let item = ListItemBlock::new(ListItemMarker::bullet('*'), vec![], source);

        let any_ref = item.as_any();
        let downcast = any_ref.downcast_ref::<ListItemBlock>();
        assert!(downcast.is_some());
    }

    #[test]
    fn test_list_item_block_send_sync() {
        let source = SourceInfo::core("test.md", 1..2);
        let item = ListItemBlock::new(ListItemMarker::bullet('*'), vec![], source);

        // 验证可以在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ListItemBlock>();
    }

    #[test]
    fn test_container_content_trait_quote() {
        let source = SourceInfo::core("test.md", 1..5);
        let child1 = Box::new(DividerBlock::new(SourceInfo::core("test.md", 2..3)));
        let child2 = Box::new(DividerBlock::new(SourceInfo::core("test.md", 3..4)));
        let quote = QuoteBlock::new(vec![child1, child2], source);

        // 通过 ContainerContent trait 访问
        let container: &dyn ContainerContent = &quote;
        assert_eq!(container.children().len(), 2);
    }

    #[test]
    fn test_container_content_trait_list() {
        let source = SourceInfo::core("test.md", 1..5);
        let item = Box::new(ListItemBlock::new(
            ListItemMarker::bullet('*'),
            vec![],
            SourceInfo::core("test.md", 2..3),
        ));
        let list = ListBlock::unordered(vec![item], source);

        // 通过 ContainerContent trait 访问
        let container: &dyn ContainerContent = &list;
        assert_eq!(container.children().len(), 1);
    }

    #[test]
    fn test_container_content_trait_list_item() {
        let source = SourceInfo::core("test.md", 1..5);
        let child = Box::new(DividerBlock::new(SourceInfo::core("test.md", 2..3)));
        let item = ListItemBlock::new(ListItemMarker::bullet('*'), vec![child], source);

        // 通过 ContainerContent trait 访问
        let container: &dyn ContainerContent = &item;
        assert_eq!(container.children().len(), 1);
    }
}

/// 错误块
///
/// 表示解析器暂时不支持的内容。
///
/// # 设计原理
/// - 保证文档结构完整性，不会因为解析失败而中断
/// - 提供摘要和详情两个字段，便于用户理解问题
/// - 渲染为可展开的错误提示
///
/// # 使用示例
/// ```ignore
/// use pajo_core::model::{ErrorBlock, SourceInfo};
///
/// let source = SourceInfo::core("doc.md", 1..2);
/// let block = ErrorBlock::new(
///     "不支持的语法",
///     "此处使用了当前解析器尚未支持的语法结构",
///     source
/// );
///
/// assert_eq!(block.block_type_id(), "error");
/// ```
#[derive(Clone, Debug)]
pub struct ErrorBlock {
    /// 块唯一标识符
    pub id: BlockId,
    /// 来源信息
    pub source: SourceInfo,
    /// 错误摘要（默认显示）
    pub summary: String,
    /// 错误详情（展开后显示）
    pub detail: String,
}

impl ErrorBlock {
    /// 创建新的错误块
    ///
    /// # 参数
    /// - `summary`: 错误摘要，默认显示的内容
    /// - `detail`: 错误详情，点击展开后显示的内容
    /// - `source`: 块的来源信息
    ///
    /// # 示例
    /// ```ignore
    /// use pajo_core::model::{ErrorBlock, SourceInfo};
    ///
    /// let source = SourceInfo::core("doc.md", 1..2);
    /// let block = ErrorBlock::new("不支持的语法", "详情说明", source);
    /// ```
    pub fn new(
        summary: impl Into<String>,
        detail: impl Into<String>,
        source: SourceInfo,
    ) -> Self {
        Self {
            id: BlockId::new(),
            source,
            summary: summary.into(),
            detail: detail.into(),
        }
    }
}

impl Block for ErrorBlock {
    fn id(&self) -> BlockId {
        self.id.clone()
    }

    fn source(&self) -> &SourceInfo {
        &self.source
    }

    fn block_type_id(&self) -> &'static str {
        "error"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn clone_box(&self) -> Box<dyn Block> {
        Box::new(self.clone())
    }

    fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self, f)
    }
}

#[cfg(test)]
mod error_block_tests {
    use super::*;

    #[test]
    fn test_error_block_basic() {
        let source = SourceInfo::core("test.md", 1..2);
        let block = ErrorBlock::new("不支持", "详情", source);

        assert!(!block.id().as_uuid().is_nil());
        assert_eq!(block.block_type_id(), "error");
        assert_eq!(block.summary, "不支持");
        assert_eq!(block.detail, "详情");
    }

    #[test]
    fn test_error_block_trait() {
        let source = SourceInfo::core("test.md", 1..2);
        let block = ErrorBlock::new("错误摘要", "错误详情", source.clone());

        // 验证 Block trait 方法
        assert_eq!(block.block_type_id(), "error");
        assert_eq!(block.source().file, std::path::PathBuf::from("test.md"));
        assert_eq!(block.heading_level(), None);

        // 验证 as_any 向下转型
        let any_ref = block.as_any();
        let downcast = any_ref.downcast_ref::<ErrorBlock>();
        assert!(downcast.is_some());
        assert_eq!(downcast.unwrap().summary, "错误摘要");
    }

    #[test]
    fn test_error_block_clone() {
        let source = SourceInfo::core("test.md", 1..2);
        let block = ErrorBlock::new("原始摘要", "原始详情", source);
        let cloned = block.clone();

        assert_eq!(block.summary, cloned.summary);
        assert_eq!(block.detail, cloned.detail);
        assert_eq!(block.id, cloned.id);
    }

    #[test]
    fn test_error_block_send_sync() {
        // 验证可以在线程间传递
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ErrorBlock>();
    }
}
