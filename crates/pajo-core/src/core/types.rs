//! 核心类型定义
//!
//! 本模块定义了 Pajo 核心系统中使用的基础类型，包括：
//! - BlockId: 块唯一标识符
//! - DocumentId: 文档唯一标识符
//! - PluginId: 插件标识符
//! - 各种错误类型

use std::fmt;
use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

/// 块唯一标识符
///
/// 每个 Block 都有一个全局唯一的 BlockId，使用 UUID v4 生成。
/// 这保证了在多文件拼接场景下，所有块都有唯一标识。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(pub Uuid);

impl BlockId {
    /// 创建新的 BlockId
    ///
    /// 使用 UUID v4 生成全局唯一标识符。
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// 从 UUID 创建 BlockId
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// 获取内部 UUID
    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for BlockId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for BlockId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "BlockId({})", self.0)
    }
}

/// 文档唯一标识符
///
/// 每个 Document 都有一个全局唯一的 DocumentId。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocumentId(pub Uuid);

impl DocumentId {
    /// 创建新的 DocumentId
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// 从 UUID 创建 DocumentId
    pub fn from_uuid(uuid: Uuid) -> Self {
        Self(uuid)
    }

    /// 获取内部 UUID
    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Default for DocumentId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for DocumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DocumentId({})", self.0)
    }
}

/// 插件标识符
///
/// 用于唯一标识一个插件实例。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PluginId {
    /// 插件唯一标识
    pub value: String,
}

impl PluginId {
    /// 创建核心系统插件 ID
    ///
    /// 用于标识核心系统本身作为提供者或解析者。
    pub fn core() -> Self {
        Self {
            value: "core".to_string(),
        }
    }

    /// 创建新的插件 ID
    ///
    /// # 参数
    /// - `name`: 插件名称
    pub fn new(name: &str) -> Self {
        Self {
            value: name.to_string(),
        }
    }

    /// 获取插件名称
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PluginId({})", self.value)
    }
}

/// 插件错误类型
///
/// 插件加载、初始化、卸载过程中可能发生的错误。
#[derive(Debug, Error)]
pub enum PluginError {
    /// 插件初始化失败
    #[error("插件初始化失败: {0}")]
    InitializationFailed(String),

    /// 插件卸载失败
    #[error("插件卸载失败: {0}")]
    ShutdownFailed(String),

    /// 插件未找到
    #[error("插件未找到: {0}")]
    NotFound(String),

    /// 插件已存在
    #[error("插件已存在: {0}")]
    AlreadyExists(String),

    /// 插件版本不兼容
    #[error("插件版本不兼容: 期望 {expected}, 实际 {actual}")]
    VersionMismatch {
        /// 期望版本
        expected: String,
        /// 实际版本
        actual: String,
    },

    /// 插件加载失败
    #[error("插件加载失败: {0}")]
    LoadFailed(String),

    /// 符号未找到
    #[error("符号未找到: {0}")]
    SymbolNotFound(String),

    /// 插件创建失败
    #[error("插件创建失败: {0}")]
    CreateFailed(String),

    /// IO 错误
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    /// 其他错误
    #[error("{0}")]
    Other(String),
}

/// 解析错误类型
///
/// 文件解析过程中可能发生的错误。
#[derive(Debug, Error)]
pub enum ParseError {
    /// 文件未找到
    #[error("文件未找到: {0}")]
    FileNotFound(PathBuf),

    /// 无法读取文件
    #[error("无法读取文件: {0}")]
    CannotReadFile(#[source] std::io::Error),

    /// 不支持的文件格式
    #[error("不支持的文件格式: {0}")]
    UnsupportedFormat(String),

    /// 解析失败
    #[error("解析失败: {0}")]
    ParseFailed(String),

    /// 无解析器
    #[error("无解析器: {0}")]
    NoParser(String),

    /// 编码错误
    #[error("编码错误: {0}")]
    EncodingError(String),

    /// 其他错误
    #[error("{0}")]
    Other(String),
}

/// 注册错误类型
///
/// 注册解析器、渲染器、资源处理器时可能发生的错误。
#[derive(Debug, Error)]
pub enum RegisterError {
    /// 无法覆盖内置类型
    #[error("无法覆盖内置块类型: {0}")]
    CannotOverrideBuiltin(String),

    /// 已存在
    #[error("已存在: {0}")]
    AlreadyExists(String),

    /// 无效的块类型
    #[error("无效的块类型: {0}")]
    InvalidBlockType(String),

    /// 其他错误
    #[error("{0}")]
    Other(String),
}

/// 资源错误类型
///
/// 资源加载、处理过程中可能发生的错误。
#[derive(Debug, Error)]
pub enum ResourceError {
    /// 资源未找到
    #[error("资源未找到: {0}")]
    NotFound(PathBuf),

    /// 无法读取资源
    #[error("无法读取资源: {0}")]
    CannotRead(#[source] std::io::Error),

    /// 不支持的资源类型
    #[error("不支持的资源类型: {0}")]
    UnsupportedType(String),

    /// 无处理器
    #[error("无资源处理器: {0}")]
    NoHandler(String),

    /// 不支持的来源
    #[error("不支持的资源来源")]
    UnsupportedSource,

    /// 加载失败
    #[error("资源加载失败: {0}")]
    LoadFailed(String),

    /// IO 错误
    #[error("IO 错误: {0}")]
    Io(String),

    /// 异步加载不支持
    #[error("异步加载不支持")]
    AsyncNotSupported,

    /// 其他错误
    #[error("{0}")]
    Other(String),
}

/// 主题错误类型
///
/// 主题切换、加载过程中可能发生的错误。
#[derive(Debug, Error)]
pub enum ThemeError {
    /// 主题未找到
    #[error("主题未找到: {0}")]
    NotFound(String),

    /// 主题加载失败
    #[error("主题加载失败: {0}")]
    LoadFailed(String),

    /// 无效的主题配置
    #[error("无效的主题配置: {0}")]
    InvalidConfig(String),

    /// 其他错误
    #[error("{0}")]
    Other(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_id_new() {
        let id1 = BlockId::new();
        let id2 = BlockId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_block_id_display() {
        let id = BlockId::new();
        let display = format!("{}", id);
        assert!(display.starts_with("BlockId("));
    }

    #[test]
    fn test_document_id_new() {
        let id1 = DocumentId::new();
        let id2 = DocumentId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_plugin_id_core() {
        let core_id = PluginId::core();
        assert_eq!(core_id.as_str(), "core");
    }

    #[test]
    fn test_plugin_id_new() {
        let plugin_id = PluginId::new("markdown");
        assert_eq!(plugin_id.as_str(), "markdown");
    }

    #[test]
    fn test_plugin_error_display() {
        let err = PluginError::InitializationFailed("test error".to_string());
        assert_eq!(format!("{}", err), "插件初始化失败: test error");
    }

    #[test]
    fn test_parse_error_display() {
        let err = ParseError::UnsupportedFormat("pdf".to_string());
        assert_eq!(format!("{}", err), "不支持的文件格式: pdf");
    }

    #[test]
    fn test_register_error_display() {
        let err = RegisterError::CannotOverrideBuiltin("heading".to_string());
        assert_eq!(format!("{}", err), "无法覆盖内置块类型: heading");
    }

    #[test]
    fn test_resource_error_display() {
        let err = ResourceError::UnsupportedType("webp".to_string());
        assert_eq!(format!("{}", err), "不支持的资源类型: webp");
    }

    #[test]
    fn test_theme_error_display() {
        let err = ThemeError::NotFound("custom".to_string());
        assert_eq!(format!("{}", err), "主题未找到: custom");
    }
}
