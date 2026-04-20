//! 文件格式注册表
//!
//! 本模块提供了文件格式注册表 FileFormatRegistry，用于管理插件注册的文件格式。
//! 支持文件对话框筛选和拖拽功能。

use std::collections::HashMap;

/// 文件格式信息
///
/// 记录一种文件格式的名称、扩展名和 MIME 类型。
#[derive(Clone, Debug)]
pub struct FileFormat {
    /// 文件类型名称（用于显示）
    pub name: String,
    /// 支持的扩展名列表（不含点号）
    pub extensions: Vec<String>,
    /// MIME 类型（可选）
    pub mime_type: Option<String>,
}

impl FileFormat {
    /// 创建新的文件格式
    pub fn new(name: String, extensions: Vec<String>, mime_type: Option<String>) -> Self {
        Self {
            name,
            extensions,
            mime_type,
        }
    }

    /// 从扩展名列表创建（无 MIME 类型）
    pub fn from_extensions(name: String, extensions: Vec<&str>) -> Self {
        Self {
            name,
            extensions: extensions.iter().map(|s| s.to_string()).collect(),
            mime_type: None,
        }
    }
}

/// 文件格式注册表
///
/// 管理所有插件注册的文件格式，支持：
/// - 按扩展名查找文件格式
/// - 获取所有文件格式用于文件对话框筛选
/// - 获取所有支持的文件扩展名列表
pub struct FileFormatRegistry {
    /// 扩展名 -> 文件格式
    by_extension: HashMap<String, FileFormat>,
    /// 按优先级存储的文件格式（保留注册顺序）
    formats: Vec<FileFormat>,
}

impl FileFormatRegistry {
    /// 创建新的文件格式注册表
    pub fn new() -> Self {
        Self {
            by_extension: HashMap::new(),
            formats: Vec::new(),
        }
    }

    /// 注册文件格式
    ///
    /// # 参数
    /// - `format`: 文件格式信息
    pub fn register(&mut self, format: FileFormat) {
        for ext in &format.extensions {
            self.by_extension.insert(ext.clone(), format.clone());
        }
        self.formats.push(format);
    }

    /// 根据扩展名查找文件格式
    ///
    /// # 参数
    /// - `extension`: 文件扩展名（不含点号）
    ///
    /// # 返回值
    /// 返回对应的文件格式，如果未找到则返回 None。
    pub fn find(&self, extension: &str) -> Option<&FileFormat> {
        self.by_extension.get(extension)
    }

    /// 获取所有文件格式
    pub fn formats(&self) -> &[FileFormat] {
        &self.formats
    }

    /// 获取所有支持的扩展名
    pub fn extensions(&self) -> Vec<&str> {
        self.by_extension.keys().map(|s| s.as_str()).collect()
    }

    /// 检查是否存在指定扩展名的文件格式
    pub fn has_extension(&self, extension: &str) -> bool {
        self.by_extension.contains_key(extension)
    }

    /// 获取文件格式数量
    pub fn format_count(&self) -> usize {
        self.formats.len()
    }

    /// 清空所有注册的文件格式
    pub fn clear(&mut self) {
        self.by_extension.clear();
        self.formats.clear();
    }
}

impl Default for FileFormatRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_file_format_new() {
        let format = FileFormat::new(
            "Markdown Document".to_string(),
            vec!["md".to_string(), "markdown".to_string()],
            Some("text/markdown".to_string()),
        );

        assert_eq!(format.name, "Markdown Document");
        assert_eq!(format.extensions.len(), 2);
        assert_eq!(format.mime_type, Some("text/markdown".to_string()));
    }

    #[test]
    fn test_file_format_from_extensions() {
        let format = FileFormat::from_extensions("Markdown Document".to_string(), (&["md", "markdown"]).to_vec());

        assert_eq!(format.name, "Markdown Document");
        assert_eq!(format.extensions, vec!["md", "markdown"]);
        assert_eq!(format.mime_type, None);
    }

    #[test]
    fn test_registry_new() {
        let registry = FileFormatRegistry::new();
        assert_eq!(registry.format_count(), 0);
    }

    #[test]
    fn test_registry_register() {
        let mut registry = FileFormatRegistry::new();

        let format = FileFormat::from_extensions("Markdown Document".to_string(), (&["md", "markdown"]).to_vec());
        registry.register(format);

        assert_eq!(registry.format_count(), 1);
        assert!(registry.has_extension("md"));
        assert!(registry.has_extension("markdown"));
    }

    #[test]
    fn test_registry_find() {
        let mut registry = FileFormatRegistry::new();

        let format = FileFormat::from_extensions("Markdown Document".to_string(), (&["md", "markdown"]).to_vec());
        registry.register(format);

        let found = registry.find("md");
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Markdown Document");

        let not_found = registry.find("txt");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_registry_clear() {
        let mut registry = FileFormatRegistry::new();

        let format = FileFormat::from_extensions("Markdown Document".to_string(), (&["md"]).to_vec());
        registry.register(format);

        assert_eq!(registry.format_count(), 1);

        registry.clear();
        assert_eq!(registry.format_count(), 0);
    }
}