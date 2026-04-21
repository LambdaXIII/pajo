//! Pajo Markdown 解析插件
//! 
//! 本插件提供 Markdown 文件的解析和渲染功能，支持块级元素和行内元素的解析与渲染。

use std::path::Path;

use pajo_core::{
    model::{Block, Inline, LinkTarget, SourceInfo}, ParseError, Parser, Plugin, PluginApi, PluginError, PluginId,
};

use pulldown_cmark::Options;

/// Markdown 解析器
pub struct MarkdownParser;

impl MarkdownParser {
    /// 创建新的 Markdown 解析器
    pub fn new() -> Self {
        Self
    }
}

/// 解析栈项
#[derive(Debug)]
enum StackItem {
    Strong,
    Emphasis,
    Strikethrough,
    Link { url: String, title: Option<String> },
    Image { url: String, title: Option<String> },
    List(bool, usize), // (ordered, start)
    Quote,
    Heading(u32), // 保存标题级别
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

    fn parse(&self, source: &str, path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError> {
        use pulldown_cmark::{Event, Parser as CmarkParser, Tag, TagEnd};
        
        // 处理空文件情况
        if source.is_empty() {
            return Ok(Vec::new());
        }
        
        // 配置解析选项
        let options = self.configure_parser_options();
        
        let mut parser = CmarkParser::new_ext(source, options);
        let mut blocks = Vec::new();
        let mut current_inlines = Vec::new();
        let mut stack = Vec::new();
        
        // 用于跟踪块级结构的辅助栈
        let mut block_stack: Vec<Vec<Box<dyn Block>>> = Vec::new();
        
        // 用于跟踪行内元素的栈
        let mut inline_stack: Vec<Vec<Inline>> = Vec::new();
        
        // 处理解析事件
        for event in &mut parser {
            self.handle_event(
                event,
                &mut blocks,
                &mut current_inlines,
                &mut stack,
                &mut block_stack,
                &mut inline_stack,
                path,
            )?;
        }
        
        // 处理剩余的内容
        self.flush_inlines(&mut blocks, &mut current_inlines, path)?;
        
        // 检查栈是否为空，确保所有标签都已匹配
        self.check_stack_consistency(&stack, &inline_stack)?;
        
        Ok(blocks)
    }
}

impl MarkdownParser {
    /// 配置解析器选项
    fn configure_parser_options(&self) -> Options {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_FOOTNOTES);
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TASKLISTS);
        options.insert(Options::ENABLE_SMART_PUNCTUATION);
        options.insert(Options::ENABLE_HEADING_ATTRIBUTES);
        options
    }
    
    /// 处理解析事件
    fn handle_event(
        &self,
        event: pulldown_cmark::Event<'_>,
        blocks: &mut Vec<Box<dyn Block>>,
        current_inlines: &mut Vec<Inline>,
        stack: &mut Vec<StackItem>,
        block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        inline_stack: &mut Vec<Vec<Inline>>,
        path: &Path,
    ) -> Result<(), ParseError> {
        use pajo_core::model::{CodeBlock, HeadingBlock, ImageBlock, ListBlock, ListItemBlock, QuoteBlock, ThematicBreakBlock};
        use pajo_core::model::ImageSource;
        use pulldown_cmark::{Event, Tag, TagEnd};
        
        match event {
            // 块级元素开始
            Event::Start(Tag::Heading { level, id: _, classes: _, attrs: _ }) => {
                self.flush_inlines(blocks, current_inlines, path)?;
                stack.push(StackItem::Heading(level as u32));
            }
            Event::End(TagEnd::Heading(_)) => {
                self.handle_heading_end(blocks, current_inlines, stack, block_stack, path)?;
            }
            Event::Start(Tag::CodeBlock(_)) => {
                self.flush_inlines(blocks, current_inlines, path)?;
                stack.push(StackItem::Strong); // 临时占位
            }
            Event::End(TagEnd::CodeBlock) => {
                self.handle_code_block_end(blocks, current_inlines, stack, block_stack, path)?;
            }
            Event::Start(Tag::BlockQuote) => {
                self.flush_inlines(blocks, current_inlines, path)?;
                stack.push(StackItem::Quote);
                block_stack.push(Vec::new()); // 开始收集引用内的块
            }
            Event::End(TagEnd::BlockQuote) => {
                self.handle_blockquote_end(blocks, stack, block_stack, path)?;
            }
            Event::Start(Tag::List(_)) => {
                self.flush_inlines(blocks, current_inlines, path)?;
                stack.push(StackItem::List(false, 1)); // 简化处理，默认无序列表
                block_stack.push(Vec::new()); // 开始收集列表项
            }
            Event::End(TagEnd::List(_)) => {
                self.handle_list_end(blocks, stack, block_stack, path)?;
            }
            Event::Start(Tag::Item) => {
                // 列表项开始，开始收集列表项内容
                block_stack.push(Vec::new());
            }
            Event::End(TagEnd::Item) => {
                self.handle_list_item_end(stack, block_stack, path)?;
            }
            Event::Rule => {
                self.flush_inlines(blocks, current_inlines, path)?;
                let source_info = SourceInfo::core(path, 1..2);
                let break_block = ThematicBreakBlock::new(source_info);
                self.push_block(blocks, block_stack, Box::new(break_block) as Box<dyn Block>);
            }
            Event::Start(Tag::Table(_)) => {
                self.flush_inlines(blocks, current_inlines, path)?;
                stack.push(StackItem::Strong); // 临时占位
            }
            Event::End(TagEnd::Table) => {
                if stack.pop().is_none() {
                    return Err(ParseError::ParseFailed("未匹配的表格结束标签".to_string()));
                }
                // 表格处理需要更复杂的逻辑，这里简化处理
            }
            Event::Start(Tag::TableHead) => {
                // 表格头部开始
            }
            Event::End(TagEnd::TableHead) => {
                // 表格头部结束
            }
            Event::Start(Tag::TableRow) => {
                // 表格行开始
            }
            Event::End(TagEnd::TableRow) => {
                // 表格行结束
            }
            Event::Start(Tag::TableCell) => {
                // 表格单元格开始
            }
            Event::End(TagEnd::TableCell) => {
                // 表格单元格结束
            }
            Event::Start(Tag::Image { link_type: _, dest_url, title, id: _ }) => {
                stack.push(StackItem::Image { 
                    url: dest_url.to_string(), 
                    title: if title.is_empty() { None } else { Some(title.to_string()) } 
                });
                // 开始收集图片的替代文本
                inline_stack.push(Vec::new());
            }
            Event::End(TagEnd::Image) => {
                self.handle_image_end(blocks, stack, inline_stack, block_stack, path)?;
            }
            // 行内元素
            Event::Text(text) => {
                self.handle_inline_text(&text, inline_stack, current_inlines);
            }
            Event::Code(code) => {
                self.handle_inline_code(&code, inline_stack, current_inlines);
            }
            Event::SoftBreak => {
                self.handle_inline_break(Inline::soft_break(), inline_stack, current_inlines);
            }
            Event::HardBreak => {
                self.handle_inline_break(Inline::line_break(), inline_stack, current_inlines);
            }
            Event::Start(Tag::Strong) => {
                stack.push(StackItem::Strong);
                // 开始收集粗体内容
                inline_stack.push(Vec::new());
            }
            Event::End(TagEnd::Strong) => {
                self.handle_inline_end(blocks, stack, inline_stack, current_inlines, Inline::strong)?;
            }
            Event::Start(Tag::Emphasis) => {
                stack.push(StackItem::Emphasis);
                // 开始收集斜体内容
                inline_stack.push(Vec::new());
            }
            Event::End(TagEnd::Emphasis) => {
                self.handle_inline_end(blocks, stack, inline_stack, current_inlines, Inline::emphasis)?;
            }
            Event::Start(Tag::Strikethrough) => {
                stack.push(StackItem::Strikethrough);
                // 开始收集删除线内容
                inline_stack.push(Vec::new());
            }
            Event::End(TagEnd::Strikethrough) => {
                self.handle_inline_end(blocks, stack, inline_stack, current_inlines, Inline::strikethrough)?;
            }
            Event::Start(Tag::Link { link_type: _, dest_url, title, id: _ }) => {
                stack.push(StackItem::Link { 
                    url: dest_url.to_string(), 
                    title: if title.is_empty() { None } else { Some(title.to_string()) } 
                });
                // 开始收集链接文本
                inline_stack.push(Vec::new());
            }
            Event::End(TagEnd::Link) => {
                self.handle_link_end(blocks, stack, inline_stack, current_inlines, block_stack, path)?;
            }
            _ => {
                // 其他暂不处理的事件，记录为错误块
                // 这保证了即使遇到不支持的语法，文档结构也能保持完整
                use pajo_core::model::ErrorBlock;

                self.flush_inlines(blocks, current_inlines, path)?;
                let source_info = SourceInfo::core(path, 1..2);
                let error_block = ErrorBlock::new(
                    "不支持的 Markdown 语法",
                    &format!("遇到未处理的解析事件，类型: {:?}", std::mem::discriminant(&event)),
                    source_info
                );
                self.push_block(blocks, block_stack, Box::new(error_block) as Box<dyn Block>);
            }
        }
        
        Ok(())
    }
    
    /// 处理标题结束
    fn handle_heading_end(
        &self,
        blocks: &mut Vec<Box<dyn Block>>,
        current_inlines: &mut Vec<Inline>,
        stack: &mut Vec<StackItem>,
        block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        path: &Path,
    ) -> Result<(), ParseError> {
        use pajo_core::model::HeadingBlock;
        
        if let Some(StackItem::Heading(level)) = stack.pop() {
            if !current_inlines.is_empty() {
                let source_info = SourceInfo::core(path, 1..2);
                let heading = HeadingBlock::new(level as u8, std::mem::take(current_inlines), source_info);
                self.push_block(blocks, block_stack, Box::new(heading) as Box<dyn Block>);
            }
        } else {
            return Err(ParseError::ParseFailed("未匹配的标题结束标签".to_string()));
        }
        
        Ok(())
    }
    
    /// 处理代码块结束
    fn handle_code_block_end(
        &self,
        blocks: &mut Vec<Box<dyn Block>>,
        current_inlines: &mut Vec<Inline>,
        stack: &mut Vec<StackItem>,
        block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        path: &Path,
    ) -> Result<(), ParseError> {
        use pajo_core::model::CodeBlock;
        
        if stack.pop().is_none() {
            return Err(ParseError::ParseFailed("未匹配的代码块结束标签".to_string()));
        }
        
        if !current_inlines.is_empty() {
            let source_info = SourceInfo::core(path, 1..2);
            let code_content = Inline::extract_plain_text(&current_inlines);
            let code = CodeBlock::new(code_content, source_info);
            self.push_block(blocks, block_stack, Box::new(code) as Box<dyn Block>);
            current_inlines.clear();
        }
        
        Ok(())
    }
    
    /// 处理引用块结束
    fn handle_blockquote_end(
        &self,
        blocks: &mut Vec<Box<dyn Block>>,
        stack: &mut Vec<StackItem>,
        block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        path: &Path,
    ) -> Result<(), ParseError> {
        use pajo_core::model::QuoteBlock;
        
        if let Some(StackItem::Quote) = stack.pop() {
            if let Some(quote_blocks) = block_stack.pop() {
                let source_info = SourceInfo::core(path, 1..2);
                let quote = QuoteBlock::new(quote_blocks, source_info);
                self.push_block(blocks, block_stack, Box::new(quote) as Box<dyn Block>);
            } else {
                return Err(ParseError::ParseFailed("引用块栈异常".to_string()));
            }
        } else {
            return Err(ParseError::ParseFailed("未匹配的引用块结束标签".to_string()));
        }
        
        Ok(())
    }
    
    /// 处理列表结束
    fn handle_list_end(
        &self,
        blocks: &mut Vec<Box<dyn Block>>,
        stack: &mut Vec<StackItem>,
        block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        path: &Path,
    ) -> Result<(), ParseError> {
        use pajo_core::model::ListBlock;
        
        if let Some(StackItem::List(ordered, start)) = stack.pop() {
            if let Some(list_items) = block_stack.pop() {
                let source_info = SourceInfo::core(path, 1..2);
                let list = if ordered {
                    ListBlock::ordered(list_items, start, source_info)
                } else {
                    ListBlock::unordered(list_items, source_info)
                };
                self.push_block(blocks, block_stack, Box::new(list) as Box<dyn Block>);
            } else {
                return Err(ParseError::ParseFailed("列表栈异常".to_string()));
            }
        } else {
            return Err(ParseError::ParseFailed("未匹配的列表结束标签".to_string()));
        }
        
        Ok(())
    }
    
    /// 处理列表项结束
    fn handle_list_item_end(
        &self,
        _stack: &mut Vec<StackItem>,
        block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        path: &Path,
    ) -> Result<(), ParseError> {
        use pajo_core::model::ListItemBlock;
        use pajo_core::model::ListItemMarker;
        
        if let Some(item_blocks) = block_stack.pop() {
            let source_info = SourceInfo::core(path, 1..2);
            let list_item = ListItemBlock::new(ListItemMarker::Bullet('*'), item_blocks, source_info);
            if let Some(last_stack) = block_stack.last_mut() {
                last_stack.push(Box::new(list_item) as Box<dyn Block>);
            } else {
                return Err(ParseError::ParseFailed("列表项不在列表内".to_string()));
            }
        } else {
            return Err(ParseError::ParseFailed("列表项栈异常".to_string()));
        }
        
        Ok(())
    }
    
    /// 处理图片结束
    fn handle_image_end(
        &self,
        blocks: &mut Vec<Box<dyn Block>>,
        stack: &mut Vec<StackItem>,
        inline_stack: &mut Vec<Vec<Inline>>,
        block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        path: &Path,
    ) -> Result<(), ParseError> {
        use pajo_core::model::ImageBlock;
        use pajo_core::model::ImageSource;
        
        if let Some(StackItem::Image { url, title }) = stack.pop() {
            // 从行内栈中弹出图片的替代文本
            if let Some(alt_inlines) = inline_stack.pop() {
                let alt = Inline::extract_plain_text(&alt_inlines);
                
                // 创建图片块
                let source_info = SourceInfo::core(path, 1..2);
                let image_source = ImageSource::from_url(&url);
                let mut image_block = ImageBlock::new(image_source, alt, source_info);
                if let Some(title) = title {
                    image_block = image_block.with_title(title);
                }
                self.push_block(blocks, block_stack, Box::new(image_block) as Box<dyn Block>);
            } else {
                return Err(ParseError::ParseFailed("图片替代文本栈异常".to_string()));
            }
        } else {
            return Err(ParseError::ParseFailed("未匹配的图片结束标签".to_string()));
        }
        
        Ok(())
    }
    
    /// 处理行内文本
    fn handle_inline_text(
        &self,
        text: &str,
        inline_stack: &mut Vec<Vec<Inline>>,
        current_inlines: &mut Vec<Inline>,
    ) {
        if let Some(last_inline) = inline_stack.last_mut() {
            last_inline.push(Inline::text(text));
        } else {
            current_inlines.push(Inline::text(text));
        }
    }
    
    /// 处理行内代码
    fn handle_inline_code(
        &self,
        code: &str,
        inline_stack: &mut Vec<Vec<Inline>>,
        current_inlines: &mut Vec<Inline>,
    ) {
        if let Some(last_inline) = inline_stack.last_mut() {
            last_inline.push(Inline::code(code));
        } else {
            current_inlines.push(Inline::code(code));
        }
    }
    
    /// 处理行内换行
    fn handle_inline_break(
        &self,
        break_inline: Inline,
        inline_stack: &mut Vec<Vec<Inline>>,
        current_inlines: &mut Vec<Inline>,
    ) {
        if let Some(last_inline) = inline_stack.last_mut() {
            last_inline.push(break_inline);
        } else {
            current_inlines.push(break_inline);
        }
    }
    
    /// 处理行内元素结束
    fn handle_inline_end<F>(
        &self,
        _blocks: &mut Vec<Box<dyn Block>>,
        stack: &mut Vec<StackItem>,
        inline_stack: &mut Vec<Vec<Inline>>,
        current_inlines: &mut Vec<Inline>,
        create_inline: F,
    ) -> Result<(), ParseError>
    where
        F: Fn(Vec<Inline>) -> Inline,
    {
        if let Some(_) = stack.pop() {
            // 从行内栈中弹出内容
            if let Some(content) = inline_stack.pop() {
                let inline = create_inline(content);
                if let Some(last_inline) = inline_stack.last_mut() {
                    last_inline.push(inline);
                } else {
                    current_inlines.push(inline);
                }
            } else {
                return Err(ParseError::ParseFailed("行内内容栈异常".to_string()));
            }
        } else {
            return Err(ParseError::ParseFailed("未匹配的行内元素结束标签".to_string()));
        }
        
        Ok(())
    }
    
    /// 处理链接结束
    fn handle_link_end(
        &self,
        _blocks: &mut Vec<Box<dyn Block>>,
        stack: &mut Vec<StackItem>,
        inline_stack: &mut Vec<Vec<Inline>>,
        current_inlines: &mut Vec<Inline>,
        _block_stack: &mut Vec<Vec<Box<dyn Block>>>,
        _path: &Path,
    ) -> Result<(), ParseError> {
        if let Some(StackItem::Link { url, title: _ }) = stack.pop() {
            // 从行内栈中弹出链接文本
            if let Some(link_inlines) = inline_stack.pop() {
                let text = Inline::extract_plain_text(&link_inlines);
                let link_inline = Inline::link(text, LinkTarget::external(&url));
                if let Some(last_inline) = inline_stack.last_mut() {
                    last_inline.push(link_inline);
                } else {
                    current_inlines.push(link_inline);
                }
            } else {
                return Err(ParseError::ParseFailed("链接文本栈异常".to_string()));
            }
        } else {
            return Err(ParseError::ParseFailed("未匹配的链接结束标签".to_string()));
        }
        
        Ok(())
    }
    
    /// 检查栈的一致性
    fn check_stack_consistency(
        &self,
        stack: &Vec<StackItem>,
        inline_stack: &Vec<Vec<Inline>>,
    ) -> Result<(), ParseError> {
        if !stack.is_empty() {
            return Err(ParseError::ParseFailed(format!("未闭合的标签: {:?}", stack)));
        }
        
        if !inline_stack.is_empty() {
            return Err(ParseError::ParseFailed("未闭合的行内元素".to_string()));
        }
        
        Ok(())
    }
    
    /// 刷新当前行内内容为段落
    fn flush_inlines(&self, blocks: &mut Vec<Box<dyn Block>>, inlines: &mut Vec<Inline>, path: &Path) -> Result<(), ParseError> {
        if !inlines.is_empty() {
            use pajo_core::model::ParagraphBlock;
            let source_info = SourceInfo::core(path, 1..2);
            let paragraph = ParagraphBlock::new(std::mem::take(inlines), source_info);
            self.push_block(blocks, &mut Vec::new(), Box::new(paragraph) as Box<dyn Block>);
        }
        Ok(())
    }
    
    /// 将块添加到适当的位置
    fn push_block(&self, blocks: &mut Vec<Box<dyn Block>>, block_stack: &mut Vec<Vec<Box<dyn Block>>>, block: Box<dyn Block>) {
        if let Some(last_stack) = block_stack.last_mut() {
            last_stack.push(block);
        } else {
            blocks.push(block);
        }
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
            id: PluginId::new("pajo.markdown"),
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
        api.register_parser(Box::new(MarkdownParser::new()));
        api.register_file_format(
            "Markdown Document",
            &["md", "markdown"],
            Some("text/markdown"),
        );
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), PluginError> {
        Ok(())
    }
}

/// 创建 Markdown 插件实例
///
/// 使用 PluginPtr 来安全地传递 Box<dyn Plugin> 跨越 FFI 边界。
/// PluginPtr 将 fat pointer 拆分为两个 thin pointer，避免 ABI 不兼容问题。
#[no_mangle]
pub extern "C" fn create_plugin() -> pajo_core::plugin::PluginPtr {
    let plugin: Box<dyn pajo_core::Plugin> = Box::new(MarkdownPlugin::new());
    unsafe { pajo_core::plugin::PluginPtr::from_box(plugin) }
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
    
    #[test]
    fn test_markdown_parsing() {
        let parser = MarkdownParser::new();
        let source = "# Hello World\n\nThis is a **bold** and *italic* text.";
        let path = Path::new("test.md");
        let result = parser.parse(source, path);
        assert!(result.is_ok());
        let blocks = result.unwrap();
        assert!(!blocks.is_empty());
    }
}

#[cfg(test)]
mod test_comprehensive;
