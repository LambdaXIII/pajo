//! 辅助类型定义
//!
//! 本模块定义了数据模型中使用的辅助类型：
//! - [`ImageSource`]: 图片来源
//! - [`LinkTarget`]: 链接目标
//! - [`Attachment`]: 附件
//! - [`AttachmentKind`]: 附件类型

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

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

/// 附件
///
/// 表示文档中的附件，可以是文件、URL 或内嵌数据。
///
/// # 字段说明
/// - `id`: 附件唯一标识符
/// - `name`: 显示名称
/// - `kind`: 附件类型
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    /// 附件标识
    pub id: String,
    /// 显示名称
    pub name: String,
    /// 附件类型
    pub kind: AttachmentKind,
}

impl Attachment {
    /// 创建新附件
    ///
    /// # 参数
    /// - `id`: 附件标识
    /// - `name`: 显示名称
    /// - `kind`: 附件类型
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{Attachment, AttachmentKind};
    /// use std::path::PathBuf;
    ///
    /// let attachment = Attachment::new(
    ///     "file-001",
    ///     "document.pdf",
    ///     AttachmentKind::file("document.pdf")
    /// );
    /// ```
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: AttachmentKind) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
        }
    }

    /// 创建文件附件
    ///
    /// # 参数
    /// - `id`: 附件标识
    /// - `path`: 文件路径
    pub fn from_file(id: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();
        Self {
            id: id.into(),
            name,
            kind: AttachmentKind::file(path),
        }
    }

    /// 创建 URL 附件
    ///
    /// # 参数
    /// - `id`: 附件标识
    /// - `url`: URL 地址
    /// - `name`: 显示名称
    pub fn from_url(
        id: impl Into<String>,
        url: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: AttachmentKind::url(url),
        }
    }

    /// 创建内嵌数据附件
    ///
    /// # 参数
    /// - `id`: 附件标识
    /// - `name`: 显示名称
    /// - `data`: 内嵌数据
    pub fn from_embedded(id: impl Into<String>, name: impl Into<String>, data: Vec<u8>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: AttachmentKind::embedded(data),
        }
    }
}

/// 附件类型
///
/// 表示附件的具体类型和存储位置。
///
/// # 变体说明
/// - `File`: 本地文件
/// - `Url`: 网络链接
/// - `Embedded`: 内嵌数据
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachmentKind {
    /// 文件
    File {
        /// 文件路径
        path: PathBuf,
    },
    /// URL
    Url {
        /// URL 地址
        url: String,
    },
    /// 内嵌数据
    Embedded {
        /// 数据内容
        data: Vec<u8>,
    },
}

impl AttachmentKind {
    /// 创建文件类型
    ///
    /// # 参数
    /// - `path`: 文件路径
    pub fn file(path: impl Into<PathBuf>) -> Self {
        Self::File { path: path.into() }
    }

    /// 创建 URL 类型
    ///
    /// # 参数
    /// - `url`: URL 地址
    pub fn url(url: impl Into<String>) -> Self {
        Self::Url { url: url.into() }
    }

    /// 创建内嵌数据类型
    ///
    /// # 参数
    /// - `data`: 数据内容
    pub fn embedded(data: Vec<u8>) -> Self {
        Self::Embedded { data }
    }

    /// 检查是否为文件类型
    pub fn is_file(&self) -> bool {
        matches!(self, Self::File { .. })
    }

    /// 检查是否为 URL 类型
    pub fn is_url(&self) -> bool {
        matches!(self, Self::Url { .. })
    }

    /// 检查是否为内嵌数据类型
    pub fn is_embedded(&self) -> bool {
        matches!(self, Self::Embedded { .. })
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

    #[test]
    fn test_attachment_from_file() {
        let attachment = Attachment::from_file("file-001", "test.pdf");
        assert_eq!(attachment.id, "file-001");
        assert_eq!(attachment.name, "test.pdf");
        assert!(attachment.kind.is_file());
    }

    #[test]
    fn test_attachment_from_url() {
        let attachment =
            Attachment::from_url("url-001", "https://example.com/doc.pdf", "document.pdf");
        assert_eq!(attachment.id, "url-001");
        assert_eq!(attachment.name, "document.pdf");
        assert!(attachment.kind.is_url());
    }

    #[test]
    fn test_attachment_from_embedded() {
        let attachment = Attachment::from_embedded("embed-001", "data.bin", vec![0x00, 0x01]);
        assert_eq!(attachment.id, "embed-001");
        assert_eq!(attachment.name, "data.bin");
        assert!(attachment.kind.is_embedded());
    }

    #[test]
    fn test_attachment_kind_checks() {
        let file_kind = AttachmentKind::file("test.txt");
        assert!(file_kind.is_file());
        assert!(!file_kind.is_url());
        assert!(!file_kind.is_embedded());

        let url_kind = AttachmentKind::url("https://example.com");
        assert!(!url_kind.is_file());
        assert!(url_kind.is_url());
        assert!(!url_kind.is_embedded());

        let embedded_kind = AttachmentKind::embedded(vec![0x00]);
        assert!(!embedded_kind.is_file());
        assert!(!embedded_kind.is_url());
        assert!(embedded_kind.is_embedded());
    }
}
