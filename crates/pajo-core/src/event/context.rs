//! 事件上下文定义
//!
//! 本模块定义了事件处理时需要的上下文信息。
//!
//! # 设计说明
//! EventContext 提供了事件处理器访问当前应用程序状态的途径，
//! 包括当前文档等信息。

use std::fmt;

use crate::core::BlockId;
use crate::model::Document;

/// 事件上下文
///
/// 提供事件处理器访问当前应用程序状态的途径。
///
/// # 生命周期说明
/// EventContext 的生命周期与事件处理过程绑定，不应在事件处理完成后保留引用。
///
/// # 字段说明
/// - `document`: 当前文档的引用
///
/// # 示例
/// ```no_run
/// use pajo_core::event::EventContext;
/// use pajo_core::model::Document;
///
/// let doc = Document::welcome();
/// let ctx = EventContext::new(&doc);
///
/// // 在事件处理器中使用上下文
/// if let Some(title) = ctx.document.title() {
///     println!("文档标题: {}", title);
/// }
/// ```
pub struct EventContext<'a> {
    /// 当前文档
    pub document: &'a Document,
}

impl<'a> EventContext<'a> {
    /// 创建新的事件上下文
    ///
    /// # 参数
    /// - `document`: 当前文档的引用
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::event::EventContext;
    /// use pajo_core::model::Document;
    ///
    /// let doc = Document::welcome();
    /// let ctx = EventContext::new(&doc);
    /// ```
    pub fn new(document: &'a Document) -> Self {
        Self { document }
    }
}

/// 行内位置
///
/// 表示文本在文档中的精确位置。
///
/// # 设计说明
/// 用于文本选择、批注定位等场景，提供精确到字符级别的定位能力。
///
/// # 字段说明
/// - `block_id`: 所在块的唯一标识符
/// - `span_index`: Span 索引（行内内容片段索引）
/// - `char_offset`: 字符偏移量
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InlinePosition {
    /// 所在块的唯一标识符
    pub block_id: BlockId,
    /// Span 索引（行内内容片段索引）
    pub span_index: usize,
    /// 字符偏移量
    pub char_offset: usize,
}

impl InlinePosition {
    /// 创建新的行内位置
    ///
    /// # 参数
    /// - `block_id`: 所在块的唯一标识符
    /// - `span_index`: Span 索引
    /// - `char_offset`: 字符偏移量
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::InlinePosition;
    /// use pajo_core::core::BlockId;
    ///
    /// let block_id = BlockId::new();
    /// let pos = InlinePosition::new(block_id, 0, 10);
    /// ```
    pub fn new(block_id: BlockId, span_index: usize, char_offset: usize) -> Self {
        Self {
            block_id,
            span_index,
            char_offset,
        }
    }
}

impl fmt::Display for InlinePosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "InlinePosition({}, span={}, offset={})",
            self.block_id, self.span_index, self.char_offset
        )
    }
}

/// 文本选择范围
///
/// 表示用户选择的文本范围，包含起始和结束位置以及选中的文本内容。
///
/// # 设计说明
/// 用于文本选择、批注创建等场景，提供完整的文本选择信息。
///
/// # 字段说明
/// - `start`: 选择起始位置
/// - `end`: 选择结束位置
/// - `selected_text`: 选中的文本内容
///
/// # 不变量
/// - `start` 应该在 `end` 之前或相同位置
/// - `selected_text` 应该与选择范围对应
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSelection {
    /// 起始位置
    pub start: InlinePosition,
    /// 结束位置
    pub end: InlinePosition,
    /// 选中的文本
    pub selected_text: String,
}

impl TextSelection {
    /// 创建新的文本选择范围
    ///
    /// # 参数
    /// - `start`: 起始位置
    /// - `end`: 结束位置
    /// - `selected_text`: 选中的文本
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::{TextSelection, InlinePosition};
    /// use pajo_core::core::BlockId;
    ///
    /// let block_id = BlockId::new();
    /// let start = InlinePosition::new(block_id.clone(), 0, 0);
    /// let end = InlinePosition::new(block_id, 0, 5);
    /// let selection = TextSelection::new(start, end, "Hello".to_string());
    /// ```
    pub fn new(start: InlinePosition, end: InlinePosition, selected_text: String) -> Self {
        Self {
            start,
            end,
            selected_text,
        }
    }

    /// 检查选择是否为空
    ///
    /// # 返回值
    /// 如果选择范围为空（起始位置等于结束位置），返回 true
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// 获取选择长度（字符数）
    ///
    /// # 返回值
    /// 返回选中文本的字符数
    pub fn len(&self) -> usize {
        self.selected_text.chars().count()
    }
}

impl fmt::Display for TextSelection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "TextSelection(\"{}\", {} -> {})",
            self.selected_text, self.start, self.end
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BlockId;
    use crate::model::block::{Block, SourceInfo};
    use std::any::Any;

    /// 测试用的简单块实现
    struct TestBlock {
        id: BlockId,
        source: SourceInfo,
    }

    impl TestBlock {
        fn new(source: SourceInfo) -> Self {
            Self {
                id: BlockId::new(),
                source,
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
            "test.block"
        }

        fn as_any(&self) -> &dyn Any {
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

    /// 创建测试文档
    fn create_test_document() -> Document {
        let source = crate::model::document::Source::single("test.md");
        let block_source = SourceInfo::core("test.md", 1..2);
        let blocks: Vec<Box<dyn Block>> = vec![Box::new(TestBlock::new(block_source))];
        Document::new(source, blocks).with_meta("title", "Test Document")
    }

    #[test]
    fn test_event_context_new() {
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);
        assert_eq!(ctx.document.title(), Some("Test Document".to_string()));
    }

    #[test]
    fn test_inline_position_new() {
        let block_id = BlockId::new();
        let pos = InlinePosition::new(block_id.clone(), 2, 10);
        assert_eq!(pos.block_id, block_id);
        assert_eq!(pos.span_index, 2);
        assert_eq!(pos.char_offset, 10);
    }

    #[test]
    fn test_inline_position_display() {
        let block_id = BlockId::new();
        let pos = InlinePosition::new(block_id, 1, 5);
        let display = format!("{}", pos);
        assert!(display.contains("InlinePosition"));
        assert!(display.contains("span=1"));
        assert!(display.contains("offset=5"));
    }

    #[test]
    fn test_text_selection_new() {
        let block_id = BlockId::new();
        let start = InlinePosition::new(block_id.clone(), 0, 0);
        let end = InlinePosition::new(block_id, 0, 5);
        let selection = TextSelection::new(start.clone(), end.clone(), "Hello".to_string());
        assert_eq!(selection.start, start);
        assert_eq!(selection.end, end);
        assert_eq!(selection.selected_text, "Hello");
    }

    #[test]
    fn test_text_selection_is_empty() {
        let block_id = BlockId::new();
        let pos = InlinePosition::new(block_id, 0, 0);
        let selection = TextSelection::new(pos.clone(), pos, "".to_string());
        assert!(selection.is_empty());
    }

    #[test]
    fn test_text_selection_len() {
        let block_id = BlockId::new();
        let start = InlinePosition::new(block_id.clone(), 0, 0);
        let end = InlinePosition::new(block_id, 0, 5);
        let selection = TextSelection::new(start, end, "Hello".to_string());
        assert_eq!(selection.len(), 5);
    }

    #[test]
    fn test_text_selection_display() {
        let block_id = BlockId::new();
        let start = InlinePosition::new(block_id.clone(), 0, 0);
        let end = InlinePosition::new(block_id, 0, 5);
        let selection = TextSelection::new(start, end, "Hello".to_string());
        let display = format!("{}", selection);
        assert!(display.contains("Hello"));
    }

    #[test]
    fn test_text_selection_clone() {
        let block_id = BlockId::new();
        let start = InlinePosition::new(block_id.clone(), 0, 0);
        let end = InlinePosition::new(block_id, 0, 5);
        let selection1 = TextSelection::new(start, end, "Test".to_string());
        let selection2 = selection1.clone();
        assert_eq!(selection1, selection2);
    }
}
