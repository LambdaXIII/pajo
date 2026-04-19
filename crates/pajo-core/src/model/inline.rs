//! 行内内容定义
//!
//! 行内内容是文档中最小的文本单元，支持富文本格式。
//! 本模块定义了 [`Inline`] 核心类型和 [`TextFormat`] 格式类型。
//!
//! # 设计架构
//! ```text
//! Inline（行内内容）
//!   ├── Text { content, format }（带格式的文本）
//!   ├── Strong(Vec<Inline>)（粗体，支持嵌套）
//!   ├── Emphasis(Vec<Inline>)（斜体，支持嵌套）
//!   ├── Strikethrough(Vec<Inline>)（删除线，支持嵌套）
//!   ├── Code("行内代码")
//!   ├── Link { text, target }（链接）
//!   ├── Image { source, alt }（图片）
//!   ├── Emoji("emoji")（表情符号）
//!   ├── LineBreak（换行）
//!   └── SoftBreak（软换行）
//! ```
//!
//! # 格式设计
//! - `TextFormat`: 样式属性（颜色、字体、下划线等）
//! - `Strong/Emphasis/Strikethrough`: 语义格式（粗体、斜体、删除线），支持嵌套
//!
//! # 使用示例
//! ```
//! use pajo_core::model::{Inline, TextFormat};
//!
//! // 简单文本
//! let simple = Inline::text("Hello World");
//!
//! // 带格式的文本
//! let formatted = Inline::text_with_format("红色文本", TextFormat::default().with_color("#FF0000"));
//!
//! // 粗体文本
//! let bold = Inline::strong(vec![Inline::text("粗体文本")]);
//!
//! // 嵌套格式：粗体 + 斜体
//! let bold_italic = Inline::strong(vec![
//!     Inline::text("粗体"),
//!     Inline::emphasis(vec![Inline::text("粗体斜体")]),
//! ]);
//!
//! // 删除线文本
//! let deleted = Inline::strikethrough(vec![Inline::text("已删除")]);
//!
//! // 富文本（多个格式混合）
//! let rich = vec![
//!     Inline::text("这是"),
//!     Inline::strong(vec![Inline::text("粗体")]),
//!     Inline::text("和"),
//!     Inline::emphasis(vec![Inline::text("斜体")]),
//! ];
//! ```

use serde::{Deserialize, Serialize};

use super::LinkTarget;

/// 文本格式
///
/// 表示文本的样式属性，不包含语义格式（粗体/斜体由 Strong/Emphasis 表示）。
///
/// # 设计说明
/// - 样式属性：颜色、背景色、字体大小等
/// - 语义格式由 `Strong` 和 `Emphasis` 表示
/// - 使用 Builder 模式构建
///
/// # 示例
/// ```
/// use pajo_core::model::TextFormat;
///
/// let format = TextFormat::default()
///     .with_color("#FF0000")
///     .with_underline(true);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextFormat {
    /// 文本颜色（CSS 颜色值）
    pub color: Option<String>,
    /// 背景色（CSS 颜色值）
    pub background: Option<String>,
    /// 字体大小（像素）
    pub font_size: Option<u16>,
    /// 字体族
    pub font_family: Option<String>,
    /// 下划线
    #[serde(default)]
    pub underline: bool,
    /// 删除线
    #[serde(default)]
    pub strikethrough: bool,
    /// 上标
    #[serde(default)]
    pub superscript: bool,
    /// 下标
    #[serde(default)]
    pub subscript: bool,
}

impl TextFormat {
    /// 创建新的文本格式
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置文本颜色
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// 设置背景色
    pub fn with_background(mut self, background: impl Into<String>) -> Self {
        self.background = Some(background.into());
        self
    }

    /// 设置字体大小
    pub fn with_font_size(mut self, size: u16) -> Self {
        self.font_size = Some(size);
        self
    }

    /// 设置字体族
    pub fn with_font_family(mut self, family: impl Into<String>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// 设置下划线
    pub fn with_underline(mut self, underline: bool) -> Self {
        self.underline = underline;
        self
    }

    /// 设置删除线
    pub fn with_strikethrough(mut self, strikethrough: bool) -> Self {
        self.strikethrough = strikethrough;
        self
    }

    /// 设置上标
    pub fn with_superscript(mut self, superscript: bool) -> Self {
        self.superscript = superscript;
        self
    }

    /// 设置下标
    pub fn with_subscript(mut self, subscript: bool) -> Self {
        self.subscript = subscript;
        self
    }

    /// 检查是否有任何格式
    pub fn has_any_format(&self) -> bool {
        self.color.is_some()
            || self.background.is_some()
            || self.font_size.is_some()
            || self.font_family.is_some()
            || self.underline
            || self.strikethrough
            || self.superscript
            || self.subscript
    }

    /// 合并两个格式（other 覆盖 self）
    pub fn merge(&self, other: &TextFormat) -> TextFormat {
        TextFormat {
            color: other.color.clone().or_else(|| self.color.clone()),
            background: other.background.clone().or_else(|| self.background.clone()),
            font_size: other.font_size.or(self.font_size),
            font_family: other
                .font_family
                .clone()
                .or_else(|| self.font_family.clone()),
            underline: other.underline || self.underline,
            strikethrough: other.strikethrough || self.strikethrough,
            superscript: other.superscript || self.superscript,
            subscript: other.subscript || self.subscript,
        }
    }
}

/// 行内内容
///
/// 表示一段可能包含多种格式的文本内容，采用 enum 设计直接表达不同类型的行内元素。
///
/// # 设计说明
/// - 使用 enum 直接表示不同类型的行内内容
/// - `Text` 携带 `TextFormat` 表示样式属性
/// - `Strong`、`Emphasis` 和 `Strikethrough` 包含 `Vec<Inline>` 支持嵌套格式
/// - 实现 `Clone` 和 `Debug`，便于复制和调试
/// - 渲染时按类型应用不同的样式
///
/// # 性能考虑
/// - 行内内容通常较小，直接使用 `Vec<Inline>` 而非 `Arc<Vec>`
/// - 如果需要共享大型行内内容，可以在上层使用 `Arc<Inline>`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Inline {
    /// 纯文本（带格式）
    Text {
        /// 文本内容
        content: String,
        /// 文本格式
        #[serde(default)]
        format: TextFormat,
    },
    /// 加粗（可包含嵌套行内内容）
    Strong(Vec<Inline>),
    /// 强调/斜体（可包含嵌套行内内容）
    Emphasis(Vec<Inline>),
    /// 删除线（可包含嵌套行内内容）
    Strikethrough(Vec<Inline>),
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
        source: String,
        /// 替代文本
        alt: String,
    },
    /// 表情符号
    Emoji(String),
    /// 换行
    LineBreak,
    /// 软换行
    SoftBreak,
}

impl Inline {
    /// 创建纯文本（无格式）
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
        Self::Text {
            content: s.into(),
            format: TextFormat::default(),
        }
    }

    /// 创建带格式的文本
    ///
    /// # 参数
    /// - `content`: 文本内容
    /// - `format`: 文本格式
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{Inline, TextFormat};
    ///
    /// let format = TextFormat::default().with_color("#FF0000");
    /// let text = Inline::text_with_format("红色文本", format);
    /// ```
    pub fn text_with_format(content: impl Into<String>, format: TextFormat) -> Self {
        Self::Text {
            content: content.into(),
            format,
        }
    }

    /// 获取文本内容（仅对 Text 变体有效）
    ///
    /// # 返回值
    /// - `Some(&str)`: 文本内容
    /// - `None`: 非 Text 变体
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text { content, .. } => Some(content),
            _ => None,
        }
    }

    /// 获取文本格式（仅对 Text 变体有效）
    ///
    /// # 返回值
    /// - `Some(&TextFormat)`: 文本格式
    /// - `None`: 非 Text 变体
    pub fn format(&self) -> Option<&TextFormat> {
        match self {
            Self::Text { format, .. } => Some(format),
            _ => None,
        }
    }

    /// 创建加粗内容
    ///
    /// # 参数
    /// - `content`: 要加粗的内容
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let bold = Inline::strong(vec![Inline::text("粗体文本")]);
    /// ```
    pub fn strong(content: Vec<Inline>) -> Self {
        Self::Strong(content)
    }

    /// 创建强调/斜体内容
    ///
    /// # 参数
    /// - `content`: 要强调的内容
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let italic = Inline::emphasis(vec![Inline::text("斜体文本")]);
    /// ```
    pub fn emphasis(content: Vec<Inline>) -> Self {
        Self::Emphasis(content)
    }

    /// 创建删除线内容
    ///
    /// # 参数
    /// - `content`: 要添加删除线的内容
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let deleted = Inline::strikethrough(vec![Inline::text("已删除")]);
    /// ```
    pub fn strikethrough(content: Vec<Inline>) -> Self {
        Self::Strikethrough(content)
    }

    /// 创建行内代码
    ///
    /// # 参数
    /// - `code`: 代码内容
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let code = Inline::code("fn main()");
    /// ```
    pub fn code(code: impl Into<String>) -> Self {
        Self::Code(code.into())
    }

    /// 创建链接
    ///
    /// # 参数
    /// - `text`: 显示文本
    /// - `target`: 链接目标
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::{Inline, LinkTarget};
    ///
    /// let link = Inline::link("点击这里", LinkTarget::external("https://example.com"));
    /// ```
    pub fn link(text: impl Into<String>, target: LinkTarget) -> Self {
        Self::Link {
            text: text.into(),
            target,
        }
    }

    /// 创建图片
    ///
    /// # 参数
    /// - `source`: 图片来源 URL 或路径
    /// - `alt`: 替代文本
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let image = Inline::image("image.png", "图片描述");
    /// ```
    pub fn image(source: impl Into<String>, alt: impl Into<String>) -> Self {
        Self::Image {
            source: source.into(),
            alt: alt.into(),
        }
    }

    /// 创建表情符号
    ///
    /// # 参数
    /// - `emoji`: 表情符号字符
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let emoji = Inline::emoji("😀");
    /// ```
    pub fn emoji(emoji: impl Into<String>) -> Self {
        Self::Emoji(emoji.into())
    }

    /// 创建换行
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let line_break = Inline::line_break();
    /// ```
    pub fn line_break() -> Self {
        Self::LineBreak
    }

    /// 创建软换行
    ///
    /// 软换行表示在渲染时可以选择换行或保留空格的位置，
    /// 通常用于 Markdown 中的单换行符。
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let soft_break = Inline::soft_break();
    /// ```
    pub fn soft_break() -> Self {
        Self::SoftBreak
    }

    /// 获取纯文本
    ///
    /// 将所有行内内容的文本拼接成一个字符串，忽略格式。
    ///
    /// # 返回值
    /// 拼接后的纯文本字符串
    ///
    /// # 示例
    /// ```
    /// use pajo_core::model::Inline;
    ///
    /// let content = vec![
    ///     Inline::text("Hello "),
    ///     Inline::strong(vec![Inline::text("World")]),
    /// ];
    /// assert_eq!(Inline::extract_plain_text(&content), "Hello World");
    /// ```
    pub fn as_plain_text(&self) -> String {
        match self {
            Self::Text { content, .. } => content.clone(),
            Self::Strong(inlines) => Self::extract_plain_text(inlines),
            Self::Emphasis(inlines) => Self::extract_plain_text(inlines),
            Self::Strikethrough(inlines) => Self::extract_plain_text(inlines),
            Self::Code(s) => s.clone(),
            Self::Link { text, .. } => text.clone(),
            Self::Image { alt, .. } => alt.clone(),
            Self::Emoji(s) => s.clone(),
            Self::LineBreak => "\n".to_string(),
            Self::SoftBreak => " ".to_string(),
        }
    }

    /// 从行内内容列表提取纯文本
    ///
    /// # 参数
    /// - `inlines`: 行内内容列表
    ///
    /// # 返回值
    /// 拼接后的纯文本字符串
    pub fn extract_plain_text(inlines: &[Inline]) -> String {
        inlines.iter().map(|i| i.as_plain_text()).collect()
    }

    /// 检查是否为纯文本
    pub fn is_text(&self) -> bool {
        matches!(self, Self::Text { .. })
    }

    /// 检查是否为加粗
    pub fn is_strong(&self) -> bool {
        matches!(self, Self::Strong(_))
    }

    /// 检查是否为强调/斜体
    pub fn is_emphasis(&self) -> bool {
        matches!(self, Self::Emphasis(_))
    }

    /// 检查是否为删除线
    pub fn is_strikethrough(&self) -> bool {
        matches!(self, Self::Strikethrough(_))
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

    /// 检查是否为表情符号
    pub fn is_emoji(&self) -> bool {
        matches!(self, Self::Emoji(_))
    }

    /// 检查是否为换行
    pub fn is_line_break(&self) -> bool {
        matches!(self, Self::LineBreak)
    }

    /// 检查是否为软换行
    pub fn is_soft_break(&self) -> bool {
        matches!(self, Self::SoftBreak)
    }

    /// 检查是否为空文本
    ///
    /// 对于 Text 和 Code 变体，检查内容是否为空字符串
    /// 对于其他变体，返回 false
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Text { content, .. } => content.is_empty(),
            Self::Code(s) => s.is_empty(),
            Self::Strong(inlines) => inlines.is_empty(),
            Self::Emphasis(inlines) => inlines.is_empty(),
            Self::Strikethrough(inlines) => inlines.is_empty(),
            _ => false,
        }
    }
}

impl Default for Inline {
    fn default() -> Self {
        Self::Text {
            content: String::new(),
            format: TextFormat::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_text() {
        let inline = Inline::text("Hello");
        assert!(inline.is_text());
        assert_eq!(inline.as_plain_text(), "Hello");
        assert!(!inline.is_empty());
    }

    #[test]
    fn test_inline_empty_text() {
        let inline = Inline::text("");
        assert!(inline.is_empty());
        assert_eq!(inline.as_plain_text(), "");
    }

    #[test]
    fn test_inline_strong() {
        let inline = Inline::strong(vec![Inline::text("Bold")]);
        assert!(inline.is_strong());
        assert_eq!(inline.as_plain_text(), "Bold");
        assert!(!inline.is_empty());
    }

    #[test]
    fn test_inline_emphasis() {
        let inline = Inline::emphasis(vec![Inline::text("Italic")]);
        assert!(inline.is_emphasis());
        assert_eq!(inline.as_plain_text(), "Italic");
    }

    #[test]
    fn test_inline_strikethrough() {
        let inline = Inline::strikethrough(vec![Inline::text("Deleted")]);
        assert!(inline.is_strikethrough());
        assert_eq!(inline.as_plain_text(), "Deleted");
        assert!(!inline.is_empty());
    }

    #[test]
    fn test_inline_code() {
        let inline = Inline::code("fn main()");
        assert!(inline.is_code());
        assert_eq!(inline.as_plain_text(), "fn main()");
        assert!(!inline.is_empty());
    }

    #[test]
    fn test_inline_link() {
        let inline = Inline::link("click here", LinkTarget::external("https://example.com"));
        assert!(inline.is_link());
        assert_eq!(inline.as_plain_text(), "click here");
    }

    #[test]
    fn test_inline_image() {
        let inline = Inline::image("image.png", "alt text");
        assert!(inline.is_image());
        assert_eq!(inline.as_plain_text(), "alt text");
    }

    #[test]
    fn test_inline_emoji() {
        let inline = Inline::emoji("😀");
        assert!(inline.is_emoji());
        assert_eq!(inline.as_plain_text(), "😀");
    }

    #[test]
    fn test_inline_line_break() {
        let inline = Inline::line_break();
        assert!(inline.is_line_break());
        assert_eq!(inline.as_plain_text(), "\n");
    }

    #[test]
    fn test_inline_soft_break() {
        let inline = Inline::soft_break();
        assert!(inline.is_soft_break());
        assert_eq!(inline.as_plain_text(), " ");
    }

    #[test]
    fn test_inline_nested() {
        let inline = Inline::strong(vec![
            Inline::text("Bold and "),
            Inline::emphasis(vec![Inline::text("italic")]),
        ]);
        assert_eq!(inline.as_plain_text(), "Bold and italic");
    }

    #[test]
    fn test_extract_plain_text() {
        let inlines = vec![
            Inline::text("Hello "),
            Inline::strong(vec![Inline::text("World")]),
            Inline::text("!"),
        ];
        assert_eq!(Inline::extract_plain_text(&inlines), "Hello World!");
    }

    #[test]
    fn test_inline_default() {
        let inline: Inline = Default::default();
        assert!(inline.is_text());
        assert!(inline.is_empty());
    }

    #[test]
    fn test_inline_type_checks() {
        assert!(Inline::text("text").is_text());
        assert!(Inline::strong(vec![]).is_strong());
        assert!(Inline::emphasis(vec![]).is_emphasis());
        assert!(Inline::strikethrough(vec![]).is_strikethrough());
        assert!(Inline::code("code").is_code());
        assert!(Inline::link("text", LinkTarget::external("url")).is_link());
        assert!(Inline::image("src", "alt").is_image());
        assert!(Inline::emoji("😀").is_emoji());
        assert!(Inline::line_break().is_line_break());
        assert!(Inline::soft_break().is_soft_break());
    }

    #[test]
    fn test_serialize_deserialize() {
        let inline = Inline::strong(vec![
            Inline::text("Hello "),
            Inline::emphasis(vec![Inline::text("World")]),
        ]);
        let json = serde_json::to_string(&inline).unwrap();
        let deserialized: Inline = serde_json::from_str(&json).unwrap();
        assert_eq!(inline, deserialized);
    }
}
