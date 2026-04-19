//! Pajo Markdown 解析插件
//!
//! 本插件提供 Markdown 文件的解析功能。
//! 
//! **注意**: 当前为架构重构期间的存根实现。根据规范，
//! 内置插件暂时不需要完整实现，仅需确保编译通过。

use std::path::Path;

use pajo_core::{
    model::Block, BlockId, ParseError, Parser, Plugin, PluginApi, PluginError, PluginId,
};

/// Markdown 解析器
/// 
/// **注意**: 当前为存根实现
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
    fn name(&self) -> &str {
        "Markdown Parser"
    }

    fn supported_extensions(&self) -> &[&str] {
        &["md", "markdown"]
    }

    fn parse(&self, _source: &str, _path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError> {
        // 存根实现：返回空列表
        // TODO: 实现完整的 Markdown 解析
        Ok(vec![])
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
        let exts = parser.supported_extensions();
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
