//! 解析器 trait 定义
//!
//! 本模块定义了解析器的核心接口 Parser。
//!
//! # 设计说明
//! Parser 是所有文件解析器必须实现的 trait，用于将特定格式的文件解析为 Block 序列。

use std::path::Path;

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
/// - `name`: 返回解析器名称
/// - `supported_extensions`: 返回支持的文件扩展名列表
/// - `parse`: 解析文件内容，返回 Block 序列
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::Parser;
/// use pajo_core::core::ParseError;
/// use pajo_core::model::Block;
/// use std::path::Path;
///
/// struct MarkdownParser;
///
/// impl Parser for MarkdownParser {
///     fn name(&self) -> &str {
///         "markdown"
///     }
///
///     fn supported_extensions(&self) -> &[&str] {
///         &["md", "markdown"]
///     }
///
///     fn parse(&self, source: &str, path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError> {
///         // 解析逻辑...
///         Ok(vec![])
///     }
/// }
/// ```
pub trait Parser: Send + Sync {
    /// 返回解析器名称
    ///
    /// # 返回值
    /// 返回解析器的唯一标识名称。
    fn name(&self) -> &str;

    /// 返回支持的文件扩展名
    ///
    /// # 返回值
    /// 返回支持的文件扩展名列表（不含点号），如 `["md", "markdown"]`。
    ///
    /// # 设计说明
    /// 解析器注册表根据扩展名查找解析器，因此每个扩展名应该只对应一个解析器。
    fn supported_extensions(&self) -> &[&str];

    /// 解析文件内容
    ///
    /// # 参数
    /// - `source`: 文件内容字符串
    /// - `path`: 文件路径（用于错误报告和相对路径解析）
    ///
    /// # 返回值
    /// 返回解析后的 Block 序列。
    ///
    /// # 错误
    /// 如果解析失败，返回 ParseError。
    ///
    /// # 设计说明
    /// - 解析器应该为每个 Block 设置正确的 SourceInfo
    /// - 解析器不应该直接读取文件系统，而是通过 source 参数获取内容
    fn parse(&self, source: &str, path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BlockId;
    use crate::model::block::SourceInfo;

    /// 测试块类型
    struct TestBlock {
        id: BlockId,
        source: SourceInfo,
    }

    impl TestBlock {
        fn new() -> Self {
            Self {
                id: BlockId::new(),
                source: SourceInfo::core("test.md", 1..2),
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
            "test"
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(TestBlock {
                id: self.id.clone(),
                source: self.source.clone(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("TestBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .finish()
        }
    }

    /// 测试解析器
    struct TestParser;

    impl Parser for TestParser {
        fn name(&self) -> &str {
            "test"
        }

        fn supported_extensions(&self) -> &[&str] {
            &["test"]
        }

        fn parse(&self, _source: &str, _path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError> {
            Ok(vec![Box::new(TestBlock::new())])
        }
    }

    #[test]
    fn test_parser_name() {
        let parser = TestParser;
        assert_eq!(parser.name(), "test");
    }

    #[test]
    fn test_parser_extensions() {
        let parser = TestParser;
        assert_eq!(parser.supported_extensions(), &["test"]);
    }

    #[test]
    fn test_parser_parse() {
        let parser = TestParser;
        let result = parser.parse("test content", Path::new("test.test"));
        assert!(result.is_ok());
        assert_eq!(result.unwrap().len(), 1);
    }
}
