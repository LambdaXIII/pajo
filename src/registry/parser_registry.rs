//! 解析器注册表
//!
//! 本模块实现 [`ParserRegistry`]，用于按扩展名管理文件解析器。
//!
//! # 工作流程
//! ```text
//! 文件路径 --> 提取扩展名 --> 查找解析器 --> 调用解析
//! ```

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::core::ParseError;
use crate::model::Block;
use crate::plugin::{ParseContext, Parser};

/// 解析器注册表
///
/// 按文件扩展名管理解析器，支持快速查找和文件解析。
///
/// # 示例
/// ```ignore
/// use pajo::registry::ParserRegistry;
/// use pajo::plugin::Parser;
///
/// let mut registry = ParserRegistry::new();
///
/// // 注册解析器
/// registry.register(Box::new(MarkdownParser::new()));
///
/// // 查找解析器
/// let parser = registry.find("md");
///
/// // 解析文件
/// let blocks = registry.parse(Path::new("test.md"), &mut ctx)?;
/// ```
pub struct ParserRegistry {
    /// 扩展名 -> 解析器映射
    ///
    /// 键为小写的扩展名（不含点），如 "md"、"markdown"
    by_extension: HashMap<String, Arc<dyn Parser>>,
}

impl std::fmt::Debug for ParserRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ParserRegistry")
            .field("extension_count", &self.by_extension.len())
            .field("extensions", &self.by_extension.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl ParserRegistry {
    /// 创建新的解析器注册表
    pub fn new() -> Self {
        Self {
            by_extension: HashMap::new(),
        }
    }

    /// 注册解析器
    ///
    /// 解析器会为其支持的所有扩展名注册。如果扩展名已有解析器，
    /// 新的解析器会覆盖旧的。
    ///
    /// # 参数
    /// - `parser`: 解析器实例
    ///
    /// # 示例
    /// ```ignore
    /// registry.register(Box::new(MarkdownParser::new()));
    /// ```
    pub fn register(&mut self, parser: Box<dyn Parser>) {
        let parser: Arc<dyn Parser> = Arc::from(parser);
        // 为解析器支持的所有扩展名注册
        for ext in parser.extensions() {
            // 转换为小写，确保查找时不区分大小写
            let ext_lower = ext.to_lowercase();
            self.by_extension.insert(ext_lower, Arc::clone(&parser));
        }
    }

    /// 根据扩展名查找解析器
    ///
    /// # 参数
    /// - `extension`: 文件扩展名（不含点，不区分大小写）
    ///
    /// # 返回值
    /// 返回解析器的引用，如果没有找到则返回 `None`
    ///
    /// # 示例
    /// ```ignore
    /// let parser = registry.find("md");
    /// let parser = registry.find("MD"); // 等效
    /// ```
    pub fn find(&self, extension: &str) -> Option<&dyn Parser> {
        let ext_lower = extension.to_lowercase();
        self.by_extension.get(&ext_lower).map(|p| p.as_ref())
    }

    /// 根据文件路径查找解析器
    ///
    /// 从文件路径中提取扩展名，然后查找对应的解析器。
    ///
    /// # 参数
    /// - `path`: 文件路径
    ///
    /// # 返回值
    /// 返回解析器的引用，如果没有找到则返回 `None`
    ///
    /// # 示例
    /// ```ignore
    /// let parser = registry.find_by_path(Path::new("document.md"));
    /// ```
    pub fn find_by_path(&self, path: &Path) -> Option<&dyn Parser> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(|ext| self.find(ext))
    }

    /// 解析文件
    ///
    /// 根据文件扩展名查找解析器，然后解析文件。
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `ctx`: 解析上下文
    ///
    /// # 返回值
    /// 返回解析后的块列表
    ///
    /// # 错误
    /// - `ParseError::NoParser`: 没有找到对应的解析器
    /// - 其他错误由解析器返回
    ///
    /// # 示例
    /// ```ignore
    /// let mut ctx = ParseContext::new();
    /// let blocks = registry.parse(Path::new("test.md"), &mut ctx)?;
    /// ```
    pub fn parse(&self, path: &Path, ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
        // 查找解析器
        let parser = self.find_by_path(path).ok_or_else(|| {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("unknown");
            ParseError::NoParser(ext.to_string())
        })?;

        // 调用解析器
        parser.parse(path, ctx)
    }

    /// 获取已注册的扩展名列表
    ///
    /// # 返回值
    /// 返回所有已注册的扩展名（小写）
    pub fn registered_extensions(&self) -> Vec<&str> {
        self.by_extension.keys().map(|s| s.as_str()).collect()
    }

    /// 检查扩展名是否已注册
    ///
    /// # 参数
    /// - `extension`: 文件扩展名（不区分大小写）
    pub fn has_extension(&self, extension: &str) -> bool {
        let ext_lower = extension.to_lowercase();
        self.by_extension.contains_key(&ext_lower)
    }

    /// 清空所有注册的解析器
    pub fn clear(&mut self) {
        self.by_extension.clear();
    }
}

impl Default for ParserRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试用的空解析器
    struct MockParser {
        extensions: Vec<&'static str>,
    }

    impl MockParser {
        fn new(extensions: Vec<&'static str>) -> Self {
            Self { extensions }
        }
    }

    impl Parser for MockParser {
        fn extensions(&self) -> &[&str] {
            &self.extensions
        }

        fn parse(&self, _path: &Path, _ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
            Ok(vec![])
        }
    }

    #[test]
    fn test_parser_registry_new() {
        let registry = ParserRegistry::new();
        assert!(registry.registered_extensions().is_empty());
    }

    #[test]
    fn test_parser_registry_register() {
        let mut registry = ParserRegistry::new();
        registry.register(Box::new(MockParser::new(vec!["md", "markdown"])));

        assert!(registry.has_extension("md"));
        assert!(registry.has_extension("markdown"));
        assert!(!registry.has_extension("txt"));
    }

    #[test]
    fn test_parser_registry_case_insensitive() {
        let mut registry = ParserRegistry::new();
        registry.register(Box::new(MockParser::new(vec!["md"])));

        // 查找时不区分大小写
        assert!(registry.has_extension("md"));
        assert!(registry.has_extension("MD"));
        assert!(registry.has_extension("Md"));

        // find 方法也不区分大小写
        assert!(registry.find("md").is_some());
        assert!(registry.find("MD").is_some());
    }

    #[test]
    fn test_parser_registry_find_by_path() {
        let mut registry = ParserRegistry::new();
        registry.register(Box::new(MockParser::new(vec!["md"])));

        let parser = registry.find_by_path(Path::new("test.md"));
        assert!(parser.is_some());

        let parser = registry.find_by_path(Path::new("test.txt"));
        assert!(parser.is_none());
    }

    #[test]
    fn test_parser_registry_parse_no_parser() {
        let registry = ParserRegistry::new();
        let mut resolve_fn = |_path: &Path| -> Result<Vec<Block>, ParseError> {
            Ok(vec![])
        };
        let mut ctx = ParseContext::new(Path::new("test.unknown"), Path::new("."), &mut resolve_fn);

        let result = registry.parse(Path::new("test.unknown"), &mut ctx);
        assert!(matches!(result, Err(ParseError::NoParser(_))));
    }

    #[test]
    fn test_parser_registry_clear() {
        let mut registry = ParserRegistry::new();
        registry.register(Box::new(MockParser::new(vec!["md"])));

        assert!(registry.has_extension("md"));

        registry.clear();
        assert!(!registry.has_extension("md"));
    }

    #[test]
    fn test_parser_registry_override() {
        let mut registry = ParserRegistry::new();

        // 注册第一个解析器
        registry.register(Box::new(MockParser::new(vec!["md"])));

        // 注册第二个解析器，覆盖第一个
        registry.register(Box::new(MockParser::new(vec!["md", "markdown"])));

        // 应该有两个扩展名
        let exts = registry.registered_extensions();
        assert_eq!(exts.len(), 2);
    }
}
