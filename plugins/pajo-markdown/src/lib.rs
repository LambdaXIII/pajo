//! Pajo Markdown 解析插件
//!
//! 本插件提供 Markdown 文件的解析功能。

use std::path::Path;

use pajo_core::{
    Block, BlockId, BlockKind, BlockMeta, Inline, ParseContext, ParseError, Parser, Plugin,
    PluginApi, PluginError, PluginId, SourceInfo,
};

/// Markdown 解析器
pub struct MarkdownParser;

impl MarkdownParser {
    /// 创建新的 Markdown 解析器
    pub fn new() -> Self {
        Self
    }
}

impl Default for MarkdownParser {
    fn default() -> Self {
        Self::new()
    }
}

impl Parser for MarkdownParser {
    fn extensions(&self) -> &[&str] {
        &["md", "markdown"]
    }

    fn parse(&self, path: &Path, _ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| ParseError::CannotReadFile(e))?;

        let mut blocks = Vec::new();
        let provider = PluginId::new("markdown");
        let parser = PluginId::new("markdown");

        // 简单的 Markdown 解析（按行处理）
        for (line_num, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            
            if trimmed.is_empty() {
                continue;
            }

            let block = if trimmed.starts_with("# ") {
                // Heading level 1
                Block {
                    id: BlockId::new(),
                    kind: BlockKind::Heading {
                        level: 1,
                        content: Inline::text(&trimmed[2..]),
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                }
            } else if trimmed.starts_with("## ") {
                // Heading level 2
                Block {
                    id: BlockId::new(),
                    kind: BlockKind::Heading {
                        level: 2,
                        content: Inline::text(&trimmed[3..]),
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                }
            } else if trimmed.starts_with("```") {
                // Code block (simplified - just create an empty code block)
                Block {
                    id: BlockId::new(),
                    kind: BlockKind::Code {
                        language: None,
                        source: String::new(),
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                }
            } else if trimmed.starts_with("> ") {
                // Quote - content is Vec<Block>, not Inline
                let inner_block = Block {
                    id: BlockId::new(),
                    kind: BlockKind::Paragraph {
                        content: Inline::text(&trimmed[2..]),
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                };
                Block {
                    id: BlockId::new(),
                    kind: BlockKind::Quote {
                        content: vec![inner_block],
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                }
            } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                // List item - content is Vec<Block>, checked is Option<bool>
                let inner_block = Block {
                    id: BlockId::new(),
                    kind: BlockKind::Paragraph {
                        content: Inline::text(&trimmed[2..]),
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                };
                Block {
                    id: BlockId::new(),
                    kind: BlockKind::ListItem {
                        content: vec![inner_block],
                        checked: None,
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                }
            } else {
                // Paragraph
                Block {
                    id: BlockId::new(),
                    kind: BlockKind::Paragraph {
                        content: Inline::text(trimmed),
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: line_num..line_num + 1,
                        provider: provider.clone(),
                        parser: parser.clone(),
                    },
                }
            };

            blocks.push(block);
        }

        Ok(blocks)
    }
}

/// Markdown 插件
pub struct MarkdownPlugin {
    id: PluginId,
}

impl MarkdownPlugin {
    /// 创建新的 Markdown 插件
    pub fn new() -> Self {
        Self {
            id: PluginId::new("markdown"),
        }
    }
}

impl Default for MarkdownPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Plugin for MarkdownPlugin {
    fn id(&self) -> &PluginId {
        &self.id
    }

    fn name(&self) -> &str {
        "Markdown Parser"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        // 注册 Markdown 解析器
        api.register_parser(Box::new(MarkdownParser::new()));
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), PluginError> {
        Ok(())
    }
}

/// 插件入口函数
/// 
/// 用于动态加载时创建插件实例
#[no_mangle]
pub extern "C" fn create_plugin() -> Box<dyn Plugin> {
    Box::new(MarkdownPlugin::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markdown_parser_extensions() {
        let parser = MarkdownParser::new();
        let exts = parser.extensions();
        assert!(exts.contains(&"md"));
        assert!(exts.contains(&"markdown"));
    }

    #[test]
    fn test_markdown_plugin_info() {
        let plugin = MarkdownPlugin::new();
        assert_eq!(plugin.name(), "Markdown Parser");
        assert_eq!(plugin.version(), "0.1.0");
    }
}
