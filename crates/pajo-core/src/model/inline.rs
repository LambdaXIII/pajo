//! 行内内容定义
//!
//! 行内内容是文档中最小的文本单元，支持富文本格式。
//! 本模块定义了 [`Inline`]、[`Span`]、[`InlinePosition`] 和 [`TextSelection`] 等核心类型。
//!
//! # 设计架构
//! ```text
//! Inline（行内内容）
//!   └── Vec<Span>（文本片段集合）
//!         ├── Text("普通文本")
//!         ├── Emphasis(Inline)（斜体）
//!         ├── Strong(Inline)（粗体）
//!         ├── Code("行内代码")
//!         ├── Link { text, target }（链接）
//!         ├── Image { source, alt }（图片）
//!         └── AttachmentRef { text, attachment }（附件引用）
//! ```
//!
//! # 使用示例
//! ```
//! use pajo_core::model::{Inline, Span};
//!
//! // 简单文本
//! let simple = Inline::text("Hello World");
//!
//! // 富文本（多个格式混合）
//! let rich = Inline::from_spans(vec![
//!     Span::Text("这是".to_string()),
//!     Span::Strong(Inline::text("粗体")),
//!     Span::Text("和".to_string()),
//!     Span::Emphasis(Inline::text("斜体")),
//! ]);
//! ```

use std::ops::Range;

use serde::{Deserialize, Serialize};

use super::auxiliary::{Attachment, ImageSource, LinkTarget};

/// 行内内容
///
/// 表示一段可能包含多种格式的文本，由多个 [`Span`] 组成。
///
/// # 设计说明
/// - 使用 `Vec<Span>` 存储文本片段，支持多种格式混合
/// - 实现 `Clone` 和 `Debug`，便于复制和调试
/// - 渲染时按顺序显示所有片段，自动换行
///
/// # 性能考虑
/// - `spans` 使用 `Vec` 而非 `Arc<Vec>`，因为行内内容通常较小
/// - 如果需要共享大型行内内容，可以在上层使用 `Arc<Inline>`
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inline {
    /// 行内片段序列
    pub spans: Vec<Span>,
}

impl Inline {
    /// 创建空内容
    ///
    /// # 返回值
    /// 返回不包含任何片段的空行内内容
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let empty = Inline::empty();
    /// assert!(empty.is_empty());
    /// ```
    pub fn empty() -> Self {
        Self { spans: vec![] }
    }

    /// 从纯文本创建
    ///
    /// # 参数
    /// - `s`: 文本内容
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let text = Inline::text("Hello World");
    /// ```
    pub fn text(s: impl Into<String>) -> Self {
        Self {
            spans: vec![Span::Text(s.into())],
        }
    }

    /// 从多个片段创建
    ///
    /// # 参数
    /// - `spans`: 文本片段集合
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{Inline, Span};
    ///
    /// let content = Inline::from_spans(vec![
    ///     Span::Text("Hello ".to_string()),
    ///     Span::Strong(Inline::text("World")),
    /// ]);
    /// ```
    pub fn from_spans(spans: Vec<Span>) -> Self {
        Self { spans }
    }

    /// 获取纯文本
    ///
    /// 将所有片段的文本拼接成一个字符串，忽略格式。
    ///
    /// # 返回值
    /// 拼接后的纯文本字符串
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{Inline, Span};
    ///
    /// let content = Inline::from_spans(vec![
    ///     Span::Text("Hello ".to_string()),
    ///     Span::Strong(Inline::text("World")),
    /// ]);
    /// assert_eq!(content.as_plain_text(), "Hello World");
    /// ```
    pub fn as_plain_text(&self) -> String {
        self.spans.iter().map(|s| s.as_str()).collect()
    }

    /// 检查是否为空
    ///
    /// # 返回值
    /// 如果不包含任何片段，返回 `true`
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// 获取片段数量
    ///
    /// # 返回值
    /// 片段的数量
    pub fn span_count(&self) -> usize {
        self.spans.len()
    }

    /// 添加片段
    ///
    /// # 参数
    /// - `span`: 要添加的片段
    pub fn push(&mut self, span: Span) {
        self.spans.push(span);
    }

    /// 合并另一个行内内容
    ///
    /// # 参数
    /// - `other`: 要合并的行内内容
    pub fn extend(&mut self, other: Inline) {
        self.spans.extend(other.spans);
    }
}

/// 行内片段
///
/// 表示单个文本片段及其格式。每个片段有特定的渲染样式。
///
/// # 变体说明
/// - `Text`: 纯文本
/// - `Emphasis`: 强调（斜体）
/// - `Strong`: 加粗
/// - `Code`: 行内代码
/// - `Link`: 链接
/// - `Image`: 图片（行内）
/// - `AttachmentRef`: 附件引用
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Span {
    /// 纯文本
    Text(String),
    /// 强调（斜体）
    Emphasis(Inline),
    /// 加粗
    Strong(Inline),
    /// 行内代码
    Code(String),
    /// 链接
    Link {
        /// 显示文本
        text: String,
        /// 链接目标
        target: LinkTarget,
    },
    /// 图片（行内）
    Image {
        /// 图片来源
        source: ImageSource,
        /// 替代文本
        alt: String,
    },
    /// 附件引用
    AttachmentRef {
        /// 显示文本
        text: String,
        /// 附件
        attachment: Attachment,
    },
}

impl Span {
    /// 创建纯文本片段
    ///
    /// # 参数
    /// - `text`: 文本内容
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    /// 创建强调片段
    ///
    /// # 参数
    /// - `content`: 强调内容
    pub fn emphasis(content: Inline) -> Self {
        Self::Emphasis(content)
    }

    /// 创建加粗片段
    ///
    /// # 参数
    /// - `content`: 加粗内容
    pub fn strong(content: Inline) -> Self {
        Self::Strong(content)
    }

    /// 创建行内代码片段
    ///
    /// # 参数
    /// - `code`: 代码内容
    pub fn code(code: impl Into<String>) -> Self {
        Self::Code(code.into())
    }

    /// 创建链接片段
    ///
    /// # 参数
    /// - `text`: 显示文本
    /// - `target`: 链接目标
    pub fn link(text: impl Into<String>, target: LinkTarget) -> Self {
        Self::Link {
            text: text.into(),
            target,
        }
    }

    /// 创建图片片段
    ///
    /// # 参数
    /// - `source`: 图片来源
    /// - `alt`: 替代文本
    pub fn image(source: ImageSource, alt: impl Into<String>) -> Self {
        Self::Image {
            source,
            alt: alt.into(),
        }
    }

    /// 创建附件引用片段
    ///
    /// # 参数
    /// - `text`: 显示文本
    /// - `attachment`: 附件
    pub fn attachment_ref(text: impl Into<String>, attachment: Attachment) -> Self {
        Self::AttachmentRef {
            text: text.into(),
            attachment,
        }
    }

    /// 获取纯文本
    ///
    /// # 返回值
    /// 片段的纯文本内容（不包括格式信息）
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{Span, Inline};
    ///
    /// let span = Span::strong(Inline::text("Hello"));
    /// assert_eq!(span.as_str(), "Hello");
    /// ```
    pub fn as_str(&self) -> String {
        match self {
            Span::Text(s) => s.clone(),
            Span::Emphasis(inner) => inner.as_plain_text(),
            Span::Strong(inner) => inner.as_plain_text(),
            Span::Code(s) => s.clone(),
            Span::Link { text, .. } => text.clone(),
            Span::Image { alt, .. } => alt.clone(),
            Span::AttachmentRef { text, .. } => text.clone(),
        }
    }

    /// 检查是否为纯文本
    pub fn is_text(&self) -> bool {
        matches!(self, Self::Text(_))
    }

    /// 检查是否为强调
    pub fn is_emphasis(&self) -> bool {
        matches!(self, Self::Emphasis(_))
    }

    /// 检查是否为加粗
    pub fn is_strong(&self) -> bool {
        matches!(self, Self::Strong(_))
    }

    /// 检查是否为代码
    pub fn is_code(&self) -> bool {
        matches!(self, Self::Code(_))
    }

    /// 检查是否为链接
    pub fn is_link(&self) -> bool {
        matches!(self, Self::Link { .. })
    }

    /// 检查是否为图片
    pub fn is_image(&self) -> bool {
        matches!(self, Self::Image { .. })
    }

    /// 检查是否为附件引用
    pub fn is_attachment_ref(&self) -> bool {
        matches!(self, Self::AttachmentRef { .. })
    }
}

/// 行内位置
///
/// 表示行内内容中的特定位置，用于定位和选择。
///
/// # 字段说明
/// - `span_index`: 片段索引
/// - `char_offset`: 字符偏移量
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlinePosition {
    /// 片段索引
    pub span_index: usize,
    /// 字符偏移量
    pub char_offset: usize,
}

impl InlinePosition {
    /// 创建新的行内位置
    ///
    /// # 参数
    /// - `span_index`: 片段索引
    /// - `char_offset`: 字符偏移量
    pub fn new(span_index: usize, char_offset: usize) -> Self {
        Self {
            span_index,
            char_offset,
        }
    }

    /// 创建起始位置（第一个片段的第一个字符）
    pub fn start() -> Self {
        Self::new(0, 0)
    }
}

/// 文本选择
///
/// 表示行内内容中的一段选择范围。
///
/// # 字段说明
/// - `start`: 起始位置
/// - `end`: 结束位置
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextSelection {
    /// 起始位置
    pub start: InlinePosition,
    /// 结束位置
    pub end: InlinePosition,
}

impl TextSelection {
    /// 创建新的文本选择
    ///
    /// # 参数
    /// - `start`: 起始位置
    /// - `end`: 结束位置
    pub fn new(start: InlinePosition, end: InlinePosition) -> Self {
        Self { start, end }
    }

    /// 创建从指定范围的选择
    ///
    /// # 参数
    /// - `start_span`: 起始片段索引
    /// - `start_offset`: 起始字符偏移
    /// - `end_span`: 结束片段索引
    /// - `end_offset`: 结束字符偏移
    pub fn from_range(
        start_span: usize,
        start_offset: usize,
        end_span: usize,
        end_offset: usize,
    ) -> Self {
        Self {
            start: InlinePosition::new(start_span, start_offset),
            end: InlinePosition::new(end_span, end_offset),
        }
    }

    /// 检查选择是否为空（起始和结束位置相同）
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// 获取选择的片段范围
    ///
    /// # 返回值
    /// 返回包含的所有片段的索引范围
    pub fn span_range(&self) -> Range<usize> {
        self.start.span_index..self.end.span_index + 1
    }

    /// 规范化选择（确保 start <= end）
    pub fn normalized(&self) -> Self {
        if self.start.span_index > self.end.span_index
            || (self.start.span_index == self.end.span_index
                && self.start.char_offset > self.end.char_offset)
        {
            Self::new(self.end.clone(), self.start.clone())
        } else {
            self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_empty() {
        let inline = Inline::empty();
        assert!(inline.is_empty());
        assert_eq!(inline.span_count(), 0);
    }

    #[test]
    fn test_inline_text() {
        let inline = Inline::text("Hello");
        assert!(!inline.is_empty());
        assert_eq!(inline.span_count(), 1);
        assert_eq!(inline.as_plain_text(), "Hello");
    }

    #[test]
    fn test_inline_from_spans() {
        let inline = Inline::from_spans(vec![
            Span::text("Hello "),
            Span::strong(Inline::text("World")),
        ]);
        assert_eq!(inline.span_count(), 2);
        assert_eq!(inline.as_plain_text(), "Hello World");
    }

    #[test]
    fn test_inline_push() {
        let mut inline = Inline::text("Hello");
        inline.push(Span::text(" World"));
        assert_eq!(inline.span_count(), 2);
        assert_eq!(inline.as_plain_text(), "Hello World");
    }

    #[test]
    fn test_inline_extend() {
        let mut inline1 = Inline::text("Hello");
        let inline2 = Inline::text(" World");
        inline1.extend(inline2);
        assert_eq!(inline1.span_count(), 2);
        assert_eq!(inline1.as_plain_text(), "Hello World");
    }

    #[test]
    fn test_span_as_str() {
        assert_eq!(Span::text("Hello").as_str(), "Hello");
        assert_eq!(Span::code("fn main()").as_str(), "fn main()");
        assert_eq!(Span::strong(Inline::text("Bold")).as_str(), "Bold");
        assert_eq!(Span::emphasis(Inline::text("Italic")).as_str(), "Italic");
    }

    #[test]
    fn test_span_type_checks() {
        assert!(Span::text("text").is_text());
        assert!(Span::emphasis(Inline::empty()).is_emphasis());
        assert!(Span::strong(Inline::empty()).is_strong());
        assert!(Span::code("code").is_code());
        assert!(Span::link("text", LinkTarget::external("url")).is_link());
        assert!(Span::image(ImageSource::from_data(vec![]), "alt").is_image());
        assert!(
            Span::attachment_ref("text", Attachment::from_embedded("id", "name", vec![]))
                .is_attachment_ref()
        );
    }

    #[test]
    fn test_inline_position() {
        let pos = InlinePosition::new(2, 5);
        assert_eq!(pos.span_index, 2);
        assert_eq!(pos.char_offset, 5);

        let start = InlinePosition::start();
        assert_eq!(start.span_index, 0);
        assert_eq!(start.char_offset, 0);
    }

    #[test]
    fn test_text_selection() {
        let selection = TextSelection::from_range(0, 5, 2, 10);
        assert_eq!(selection.start.span_index, 0);
        assert_eq!(selection.start.char_offset, 5);
        assert_eq!(selection.end.span_index, 2);
        assert_eq!(selection.end.char_offset, 10);
        assert!(!selection.is_empty());
        assert_eq!(selection.span_range(), 0..3);
    }

    #[test]
    fn test_text_selection_empty() {
        let selection = TextSelection::from_range(1, 5, 1, 5);
        assert!(selection.is_empty());
    }

    #[test]
    fn test_text_selection_normalized() {
        // 反向选择
        let selection = TextSelection::from_range(2, 10, 0, 5);
        let normalized = selection.normalized();
        assert_eq!(normalized.start.span_index, 0);
        assert_eq!(normalized.end.span_index, 2);

        // 正向选择
        let selection = TextSelection::from_range(0, 5, 2, 10);
        let normalized = selection.normalized();
        assert_eq!(normalized.start.span_index, 0);
        assert_eq!(normalized.end.span_index, 2);
    }
}
