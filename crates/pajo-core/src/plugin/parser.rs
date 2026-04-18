//! 解析器 trait 定义
//!
//! 本模块定义了解析器的核心接口 Parser 和解析上下文 ParseContext。
//!
//! # 设计说明
//! Parser 是所有文件解析器必须实现的 trait，用于将特定格式的文件解析为 Block 序列。
//! ParseContext 提供了解析过程中的上下文信息，包括当前文件路径、基础目录和子文件解析回调。

use std::path::{Path, PathBuf};

use crate::core::ParseError;
use crate::model::Block;

/// 解析器 trait
///
/// 所有文件解析器必须实现此 trait，用于将特定格式的文件解析为 Block 序列。
///
/// # 线程安全
/// Parser 必须实现 Send 和 Sync，以支持多线程解析。
///
/// # 设计说明
/// - `extensions`: 返回支持的文件扩展名列表
/// - `parse`: 解析文件，返回 Block 序列
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::{Parser, ParseContext};
/// use pajo_core::core::ParseError;
/// use pajo_core::model::Block;
/// use std::path::Path;
///
/// struct MarkdownParser;
///
/// impl Parser for MarkdownParser {
///     fn extensions(&self) -> &[&str] {
///         &["md", "markdown"]
///     }
///
///     fn parse(&self, path: &Path, ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
///         // 解析逻辑...
///         Ok(vec![])
///     }
/// }
/// ```
pub trait Parser: Send + Sync {
    /// 返回支持的文件扩展名
    ///
    /// # 返回值
    /// 返回支持的文件扩展名列表（不含点号），如 `["md", "markdown"]`。
    ///
    /// # 设计说明
    /// 解析器注册表根据扩展名查找解析器，因此每个扩展名应该只对应一个解析器。
    fn extensions(&self) -> &[&str];

    /// 解析文件
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `ctx`: 解析上下文
    ///
    /// # 返回值
    /// 返回解析后的 Block 序列。
    ///
    /// # 错误
    /// 如果解析失败，返回 ParseError。
    ///
    /// # 设计说明
    /// - 解析器应该为每个 Block 设置正确的 SourceInfo
    /// - 如果需要解析子文件（如 include 指令），应该通过 ctx.resolve_sub_file() 调用
    /// - 解析器不应该直接读取文件系统，而是通过 ctx 获取信息
    fn parse(&self, path: &Path, ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError>;
}

/// 解析上下文
///
/// 提供解析过程中的上下文信息，包括当前文件路径、基础目录和子文件解析回调。
///
/// # 设计说明
/// - `current_file`: 当前正在解析的文件路径
/// - `base_dir`: 基础目录，用于解析相对路径
/// - `resolve_sub_file`: 解析子文件的回调函数
///
/// # 使用示例
/// ```no_run
/// use pajo_core::plugin::ParseContext;
/// use std::path::Path;
///
/// fn parse_file(ctx: &mut ParseContext) {
///     // 获取当前文件路径
///     let current = ctx.current_file;
///
///     // 解析子文件
///     let sub_path = Path::new("included.md");
///     if let Ok(blocks) = ctx.resolve_sub_file(sub_path) {
///         // 处理子文件的块
///     }
/// }
/// ```
pub struct ParseContext<'a> {
    /// 当前文件路径
    pub current_file: &'a Path,

    /// 基础目录
    ///
    /// 用于解析相对路径引用。
    pub base_dir: &'a Path,

    /// 解析子文件的回调
    ///
    /// 当解析器遇到子文件引用（如 Markdown 的 include 指令）时，
    /// 调用此回调来解析子文件。
    resolve_sub_file: &'a mut dyn FnMut(&Path) -> Result<Vec<Block>, ParseError>,
}

impl<'a> ParseContext<'a> {
    /// 创建新的解析上下文
    ///
    /// # 参数
    /// - `current_file`: 当前文件路径
    /// - `base_dir`: 基础目录
    /// - `resolve_sub_file`: 解析子文件的回调
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::ParseContext;
    /// use pajo_core::core::ParseError;
    /// use pajo_core::model::Block;
    /// use std::path::Path;
    ///
    /// let current = Path::new("doc.md");
    /// let base = Path::new(".");
    /// let mut resolve = |path: &Path| Ok(vec![]);
    ///
    /// let ctx = ParseContext::new(current, base, &mut resolve);
    /// ```
    pub fn new(
        current_file: &'a Path,
        base_dir: &'a Path,
        resolve_sub_file: &'a mut dyn FnMut(&Path) -> Result<Vec<Block>, ParseError>,
    ) -> Self {
        Self {
            current_file,
            base_dir,
            resolve_sub_file,
        }
    }

    /// 解析子文件
    ///
    /// # 参数
    /// - `path`: 子文件路径（可以是相对路径或绝对路径）
    ///
    /// # 返回值
    /// 返回解析后的 Block 序列。
    ///
    /// # 错误
    /// 如果解析失败，返回 ParseError。
    ///
    /// # 设计说明
    /// - 如果 path 是相对路径，会相对于 base_dir 解析
    /// - 此方法会自动选择合适的解析器
    /// - 返回的 Block 的 SourceInfo 会正确指向子文件
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::ParseContext;
    /// use std::path::Path;
    ///
    /// fn parse_include(ctx: &mut ParseContext) {
    ///     let sub_path = Path::new("chapter1.md");
    ///     match ctx.resolve_sub_file(sub_path) {
    ///         Ok(blocks) => {
    ///             // 处理子文件的块
    ///         }
    ///         Err(e) => {
    ///             eprintln!("Failed to parse sub file: {}", e);
    ///         }
    ///     }
    /// }
    /// ```
    pub fn resolve_sub_file(&mut self, path: &Path) -> Result<Vec<Block>, ParseError> {
        (self.resolve_sub_file)(path)
    }

    /// 解析相对路径
    ///
    /// # 参数
    /// - `path`: 相对路径
    ///
    /// # 返回值
    /// 返回相对于 base_dir 的绝对路径。
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::ParseContext;
    /// use std::path::Path;
    ///
    /// fn resolve_path(ctx: &ParseContext) {
    ///     let relative = Path::new("images/logo.png");
    ///     let absolute = ctx.resolve_path(relative);
    ///     println!("Absolute path: {:?}", absolute);
    /// }
    /// ```
    pub fn resolve_path(&self, path: &Path) -> PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.base_dir.join(path)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// 测试解析器
    struct TestParser;

    impl Parser for TestParser {
        fn extensions(&self) -> &[&str] {
            &["test"]
        }

        fn parse(&self, _path: &Path, _ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
            Ok(vec![])
        }
    }

    #[test]
    fn test_parser_extensions() {
        let parser = TestParser;
        assert_eq!(parser.extensions(), &["test"]);
    }

    #[test]
    fn test_parse_context_new() {
        let current = Path::new("test.md");
        let base = Path::new(".");
        let mut resolve = |_path: &Path| Ok(vec![]);

        let ctx = ParseContext::new(current, base, &mut resolve);

        assert_eq!(ctx.current_file, Path::new("test.md"));
        assert_eq!(ctx.base_dir, Path::new("."));
    }

    #[test]
    fn test_parse_context_resolve_path() {
        let current = Path::new("doc/test.md");
        let base = Path::new("doc");
        let mut resolve = |_path: &Path| Ok(vec![]);

        let ctx = ParseContext::new(current, base, &mut resolve);

        // 相对路径
        let relative = Path::new("images/logo.png");
        let resolved = ctx.resolve_path(relative);
        assert_eq!(resolved, PathBuf::from("doc/images/logo.png"));

        // 绝对路径
        let absolute = Path::new("/absolute/path");
        let resolved = ctx.resolve_path(absolute);
        assert_eq!(resolved, PathBuf::from("/absolute/path"));
    }

    #[test]
    fn test_parse_context_resolve_sub_file() {
        let current = Path::new("test.md");
        let base = Path::new(".");
        let mut call_count = 0;
        let mut resolve = |_path: &Path| {
            call_count += 1;
            Ok(vec![])
        };

        {
            let mut ctx = ParseContext::new(current, base, &mut resolve);
            let result = ctx.resolve_sub_file(Path::new("included.md"));
            assert!(result.is_ok());
        }

        assert_eq!(call_count, 1);
    }
}
