//! 辅助类型定义
//!
//! 本模块定义了数据模型中使用的辅助类型：
//! - [`ImageSource`]: 图片来源
//! - [`LinkTarget`]: 链接目标
//! - [`ListItemMarker`]: 列表项标记
//! - [`ColumnAlignment`]: 表格列对齐方式
//! - [`TableCell`]: 表格单元格

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::Inline;

/// 图片来源
///
/// 表示图片的来源位置，支持本地文件、网络链接和内嵌数据。
///
/// # 变体说明
/// - `Path`: 本地文件路径
/// - `Url`: 网络链接
/// - `Data`: 内嵌的二进制数据
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageSource {
    /// 本地文件路径
    Path(PathBuf),
    /// 网络链接
    Url(String),
    /// 内嵌数据
    Data(Vec<u8>),
}

impl ImageSource {
    /// 创建本地文件来源
    ///
    /// # 参数
    /// - `path`: 文件路径
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::ImageSource;
    /// use std::path::PathBuf;
    ///
    /// let source = ImageSource::from_path("image.png");
    /// ```
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        Self::Path(path.into())
    }

    /// 创建网络链接来源
    ///
    /// # 参数
    /// - `url`: 网络链接地址
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::ImageSource;
    ///
    /// let source = ImageSource::from_url("https://example.com/image.png");
    /// ```
    pub fn from_url(url: impl Into<String>) -> Self {
        Self::Url(url.into())
    }

    /// 创建内嵌数据来源
    ///
    /// # 参数
    /// - `data`: 图片的二进制数据
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::ImageSource;
    ///
    /// let source = ImageSource::from_data(vec![0x89, 0x50, 0x4E, 0x47]);
    /// ```
    pub fn from_data(data: Vec<u8>) -> Self {
        Self::Data(data)
    }

    /// 检查是否为本地文件
    pub fn is_local(&self) -> bool {
        matches!(self, Self::Path(_))
    }

    /// 检查是否为网络链接
    pub fn is_remote(&self) -> bool {
        matches!(self, Self::Url(_))
    }

    /// 检查是否为内嵌数据
    pub fn is_embedded(&self) -> bool {
        matches!(self, Self::Data(_))
    }
}

/// 链接目标
///
/// 表示链接的目标位置，支持内部文档位置、外部链接和文件路径。
///
/// # 变体说明
/// - `Internal`: 内部文档位置（指向特定块）
/// - `External`: 外部链接（URL）
/// - `File`: 文件路径
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LinkTarget {
    /// 内部文档位置
    Internal(crate::core::BlockId),
    /// 外部链接
    External(String),
    /// 文件路径
    File(PathBuf),
}

impl LinkTarget {
    /// 创建内部链接
    ///
    /// # 参数
    /// - `block_id`: 目标块的 ID
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::LinkTarget;
    /// use pajo_core::core::BlockId;
    ///
    /// let target = LinkTarget::internal(BlockId::new());
    /// ```
    pub fn internal(block_id: crate::core::BlockId) -> Self {
        Self::Internal(block_id)
    }

    /// 创建外部链接
    ///
    /// # 参数
    /// - `url`: 链接地址
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::LinkTarget;
    ///
    /// let target = LinkTarget::external("https://example.com");
    /// ```
    pub fn external(url: impl Into<String>) -> Self {
        Self::External(url.into())
    }

    /// 创建文件链接
    ///
    /// # 参数
    /// - `path`: 文件路径
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::LinkTarget;
    /// use std::path::PathBuf;
    ///
    /// let target = LinkTarget::file("document.md");
    /// ```
    pub fn file(path: impl Into<PathBuf>) -> Self {
        Self::File(path.into())
    }

    /// 检查是否为内部链接
    pub fn is_internal(&self) -> bool {
        matches!(self, Self::Internal(_))
    }

    /// 检查是否为外部链接
    pub fn is_external(&self) -> bool {
        matches!(self, Self::External(_))
    }

    /// 检查是否为文件链接
    pub fn is_file(&self) -> bool {
        matches!(self, Self::File(_))
    }
}

impl std::fmt::Display for LinkTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Internal(block_id) => write!(f, "#{}", block_id),
            Self::External(url) => write!(f, "{}", url),
            Self::File(path) => write!(f, "{}", path.display()),
        }
    }
}

/// 列表项标记
///
/// 表示列表项的标记类型，区分无序列表和有序列表。
///
/// # 变体说明
/// - `Bullet`: 无序列表标记（如 `*`, `-`, `+`）
/// - `Number`: 有序列表序号
///
/// # 示例
/// ```
/// use pajo_core::model::ListItemMarker;
///
/// // 无序列表标记
/// let bullet = ListItemMarker::Bullet('*');
/// assert!(bullet.is_bullet());
/// assert!(!bullet.is_numbered());
///
/// // 有序列表标记
/// let number = ListItemMarker::Number(1);
/// assert!(!number.is_bullet());
/// assert!(number.is_numbered());
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListItemMarker {
    /// 无序列表标记（如 `*`, `-`, `+`）
    Bullet(char),
    /// 有序列表序号
    Number(usize),
}

impl ListItemMarker {
    /// 创建无序列表标记
    ///
    /// # 参数
    /// - `ch`: 标记字符（通常是 `*`, `-`, `+`）
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::ListItemMarker;
    ///
    /// let marker = ListItemMarker::bullet('*');
    /// assert!(marker.is_bullet());
    /// ```
    pub fn bullet(ch: char) -> Self {
        Self::Bullet(ch)
    }

    /// 创建有序列表标记
    ///
    /// # 参数
    /// - `num`: 序号
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::ListItemMarker;
    ///
    /// let marker = ListItemMarker::number(1);
    /// assert!(marker.is_numbered());
    /// ```
    pub fn number(num: usize) -> Self {
        Self::Number(num)
    }

    /// 检查是否为无序列表标记
    pub fn is_bullet(&self) -> bool {
        matches!(self, Self::Bullet(_))
    }

    /// 检查是否为有序列表标记
    pub fn is_numbered(&self) -> bool {
        matches!(self, Self::Number(_))
    }

    /// 获取标记字符（仅对无序列表有效）
    ///
    /// # 返回
    /// - 对于无序列表，返回 `Some(char)`
    /// - 对于有序列表，返回 `None`
    pub fn as_bullet(&self) -> Option<char> {
        match self {
            Self::Bullet(ch) => Some(*ch),
            _ => None,
        }
    }

    /// 获取序号（仅对有序列表有效）
    ///
    /// # 返回
    /// - 对于有序列表，返回 `Some(usize)`
    /// - 对于无序列表，返回 `None`
    pub fn as_number(&self) -> Option<usize> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }
}

/// 表格列对齐方式
///
/// 表示表格列的对齐方式。
///
/// # 变体说明
/// - `Left`: 左对齐
/// - `Center`: 居中对齐
/// - `Right`: 右对齐
/// - `None`: 无对齐（使用默认）
///
/// # 示例
/// ```
/// use pajo_core::model::ColumnAlignment;
///
/// let left = ColumnAlignment::Left;
/// assert!(left.is_left());
///
/// let default = ColumnAlignment::default();
/// assert_eq!(default, ColumnAlignment::None);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnAlignment {
    /// 左对齐
    Left,
    /// 居中对齐
    Center,
    /// 右对齐
    Right,
    /// 无对齐（使用默认）
    #[default]
    None,
}

impl ColumnAlignment {
    /// 检查是否为左对齐
    pub fn is_left(&self) -> bool {
        matches!(self, Self::Left)
    }

    /// 检查是否为居中对齐
    pub fn is_center(&self) -> bool {
        matches!(self, Self::Center)
    }

    /// 检查是否为右对齐
    pub fn is_right(&self) -> bool {
        matches!(self, Self::Right)
    }

    /// 检查是否未指定对齐方式
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }
}

/// 表格单元格
///
/// 表示表格中的一个单元格，包含行内富文本内容。
///
/// # 字段说明
/// - `inlines`: 单元格内容（行内富文本集合）
///
/// # 示例
/// ```
/// use pajo_core::model::{TableCell, Inline};
///
/// // 创建空单元格
/// let empty_cell = TableCell::new();
/// assert!(empty_cell.is_empty());
///
/// // 创建包含内容的单元格
/// let cell = TableCell::from_text("Hello");
/// assert!(!cell.is_empty());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableCell {
    /// 单元格内容（行内富文本）
    pub inlines: Vec<Inline>,
}

impl TableCell {
    /// 创建新的空单元格
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::TableCell;
    ///
    /// let cell = TableCell::new();
    /// assert!(cell.is_empty());
    /// ```
    pub fn new() -> Self {
        Self {
            inlines: Vec::new(),
        }
    }

    /// 从行内元素集合创建单元格
    ///
    /// # 参数
    /// - `inlines`: 行内元素集合
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{TableCell, Inline};
    ///
    /// let cell = TableCell::from_inlines(vec![Inline::text("Hello")]);
    /// ```
    pub fn from_inlines(inlines: Vec<Inline>) -> Self {
        Self { inlines }
    }

    /// 从纯文本创建单元格
    ///
    /// # 参数
    /// - `text`: 文本内容
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::TableCell;
    ///
    /// let cell = TableCell::from_text("Hello, World!");
    /// ```
    pub fn from_text(text: impl Into<String>) -> Self {
        Self {
            inlines: vec![Inline::text(text)],
        }
    }

    /// 检查单元格是否为空
    pub fn is_empty(&self) -> bool {
        self.inlines.is_empty()
    }

    /// 获取单元格内容的文本表示
    ///
    /// # 返回
    /// 返回单元格中所有文本内容的拼接字符串
    pub fn to_plain_text(&self) -> String {
        self.inlines
            .iter()
            .filter_map(|inline| inline.as_text())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_source_from_path() {
        let source = ImageSource::from_path("test.png");
        assert!(source.is_local());
        assert!(!source.is_remote());
        assert!(!source.is_embedded());
    }

    #[test]
    fn test_image_source_from_url() {
        let source = ImageSource::from_url("https://example.com/image.png");
        assert!(!source.is_local());
        assert!(source.is_remote());
        assert!(!source.is_embedded());
    }

    #[test]
    fn test_image_source_from_data() {
        let source = ImageSource::from_data(vec![0x89, 0x50]);
        assert!(!source.is_local());
        assert!(!source.is_remote());
        assert!(source.is_embedded());
    }

    #[test]
    fn test_link_target_internal() {
        let block_id = crate::core::BlockId::new();
        let target = LinkTarget::internal(block_id.clone());
        assert!(target.is_internal());
        assert!(!target.is_external());
        assert!(!target.is_file());
    }

    #[test]
    fn test_link_target_external() {
        let target = LinkTarget::external("https://example.com");
        assert!(!target.is_internal());
        assert!(target.is_external());
        assert!(!target.is_file());
    }

    #[test]
    fn test_link_target_file() {
        let target = LinkTarget::file("document.md");
        assert!(!target.is_internal());
        assert!(!target.is_external());
        assert!(target.is_file());
    }

    // ========== ListItemMarker 测试 ==========

    #[test]
    fn test_list_item_marker_bullet() {
        let marker = ListItemMarker::bullet('*');
        assert!(marker.is_bullet());
        assert!(!marker.is_numbered());
        assert_eq!(marker.as_bullet(), Some('*'));
        assert_eq!(marker.as_number(), None);
    }

    #[test]
    fn test_list_item_marker_number() {
        let marker = ListItemMarker::number(42);
        assert!(!marker.is_bullet());
        assert!(marker.is_numbered());
        assert_eq!(marker.as_bullet(), None);
        assert_eq!(marker.as_number(), Some(42));
    }

    #[test]
    fn test_list_item_marker_various_chars() {
        // 测试不同的无序列表标记字符
        for ch in ['*', '-', '+'] {
            let marker = ListItemMarker::Bullet(ch);
            assert!(marker.is_bullet());
            assert_eq!(marker.as_bullet(), Some(ch));
        }
    }

    // ========== ColumnAlignment 测试 ==========

    #[test]
    fn test_column_alignment_default() {
        let alignment = ColumnAlignment::default();
        assert_eq!(alignment, ColumnAlignment::None);
        assert!(alignment.is_none());
    }

    #[test]
    fn test_column_alignment_left() {
        let alignment = ColumnAlignment::Left;
        assert!(alignment.is_left());
        assert!(!alignment.is_center());
        assert!(!alignment.is_right());
        assert!(!alignment.is_none());
    }

    #[test]
    fn test_column_alignment_center() {
        let alignment = ColumnAlignment::Center;
        assert!(!alignment.is_left());
        assert!(alignment.is_center());
        assert!(!alignment.is_right());
        assert!(!alignment.is_none());
    }

    #[test]
    fn test_column_alignment_right() {
        let alignment = ColumnAlignment::Right;
        assert!(!alignment.is_left());
        assert!(!alignment.is_center());
        assert!(alignment.is_right());
        assert!(!alignment.is_none());
    }

    // ========== TableCell 测试 ==========

    #[test]
    fn test_table_cell_new() {
        let cell = TableCell::new();
        assert!(cell.is_empty());
        assert_eq!(cell.inlines.len(), 0);
    }

    #[test]
    fn test_table_cell_default() {
        let cell = TableCell::default();
        assert!(cell.is_empty());
    }

    #[test]
    fn test_table_cell_from_text() {
        let cell = TableCell::from_text("Hello, World!");
        assert!(!cell.is_empty());
        assert_eq!(cell.inlines.len(), 1);
        assert_eq!(cell.to_plain_text(), "Hello, World!");
    }

    #[test]
    fn test_table_cell_from_inlines() {
        let inlines = vec![
            super::Inline::text("Hello"),
            super::Inline::text(" "),
            super::Inline::text("World"),
        ];
        let cell = TableCell::from_inlines(inlines);
        assert!(!cell.is_empty());
        assert_eq!(cell.inlines.len(), 3);
        assert_eq!(cell.to_plain_text(), "Hello World");
    }

    #[test]
    fn test_table_cell_to_plain_text_empty() {
        let cell = TableCell::new();
        assert_eq!(cell.to_plain_text(), "");
    }
}
