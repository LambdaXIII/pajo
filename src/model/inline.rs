//! 行内内容定义
//!
//! 行内内容是文档中最小的文本单元，支持富文本格式。
//! 本模块定义了 [`InlineContent`] 和 [`Span`] 两个核心类型。
//!
//! # 设计架构
//! ```text
//! InlineContent（行内内容）
//!   └── Vec<Span>（文本片段集合）
//!         ├── Plain("普通文本")
//!         ├── Strong("粗体文本")
//!         ├── Emphasis("斜体文本")
//!         ├── InlineCode("行内代码")
//!         └── Hyperlink { text: "链接文本", url: "https://..." }
//! ```
//!
//! # 使用示例
//! ```
//! use pajo::model::InlineContent;
//!
//! // 简单文本
//! let simple = InlineContent::new("Hello World");
//!
//! // 富文本（多个格式混合）
//! let rich = InlineContent::from_spans(vec![
//!     InlineContent::plain("这是"),
//!     InlineContent::strong("粗体"),
//!     InlineContent::plain("和"),
//!     InlineContent::emphasis("斜体"),
//!     InlineContent::plain("的混合。"),
//! ]);
//! ```

use egui::{RichText, Ui};

use crate::theme::Theme;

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
/// - 如果需要共享大型行内内容，可以在上层使用 `Arc<InlineContent>`
#[derive(Clone, Debug)]
pub struct InlineContent {
    /// 文本片段集合
    spans: Vec<Span>,
}

impl InlineContent {
    /// 创建简单的行内内容（纯文本）
    ///
    /// # 参数
    /// - `content`: 文本内容
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let text = InlineContent::new("Hello World");
    /// ```
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            spans: vec![Span::Plain(content.into())],
        }
    }

    /// 从多个文本片段创建行内内容
    ///
    /// # 参数
    /// - `spans`: 文本片段集合
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let content = InlineContent::from_spans(vec![
    ///     InlineContent::plain("Hello "),
    ///     InlineContent::strong("World"),
    /// ]);
    /// ```
    pub fn from_spans(spans: Vec<Span>) -> Self {
        Self { spans }
    }

    /// 创建普通文本片段
    ///
    /// # 参数
    /// - `content`: 文本内容
    ///
    /// # 返回值
    /// 返回 `Span::Plain` 变体
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let span = InlineContent::plain("普通文本");
    /// ```
    pub fn plain(content: impl Into<String>) -> Span {
        Span::Plain(content.into())
    }

    /// 创建粗体文本片段
    ///
    /// # 参数
    /// - `content`: 文本内容
    ///
    /// # 返回值
    /// 返回 `Span::Strong` 变体
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let span = InlineContent::strong("粗体文本");
    /// ```
    pub fn strong(content: impl Into<String>) -> Span {
        Span::Strong(content.into())
    }

    /// 创建斜体文本片段
    ///
    /// # 参数
    /// - `content`: 文本内容
    ///
    /// # 返回值
    /// 返回 `Span::Emphasis` 变体
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let span = InlineContent::emphasis("斜体文本");
    /// ```
    pub fn emphasis(content: impl Into<String>) -> Span {
        Span::Emphasis(content.into())
    }

    /// 创建行内代码片段
    ///
    /// # 参数
    /// - `content`: 代码内容
    ///
    /// # 返回值
    /// 返回 `Span::InlineCode` 变体
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let span = InlineContent::inline_code("println!(\"Hello\")");
    /// ```
    pub fn inline_code(content: impl Into<String>) -> Span {
        Span::InlineCode(content.into())
    }

    /// 创建超链接片段
    ///
    /// # 参数
    /// - `text`: 显示文本
    /// - `url`: 链接地址
    ///
    /// # 返回值
    /// 返回 `Span::Hyperlink` 变体
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let span = InlineContent::hyperlink("GitHub", "https://github.com");
    /// ```
    pub fn hyperlink(text: impl Into<String>, url: impl Into<String>) -> Span {
        Span::Hyperlink {
            text: text.into(),
            url: url.into(),
        }
    }

    /// 获取纯文本内容
    ///
    /// 将所有片段的文本拼接成一个字符串，忽略格式。
    ///
    /// # 返回值
    /// 拼接后的纯文本字符串
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let content = InlineContent::from_spans(vec![
    ///     InlineContent::plain("Hello "),
    ///     InlineContent::strong("World"),
    /// ]);
    /// assert_eq!(content.as_str(), "Hello World");
    /// ```
    pub fn as_str(&self) -> String {
        self.spans.iter().map(|s| s.text()).collect::<Vec<_>>().join("")
    }

    /// 渲染行内内容到 UI
    ///
    /// # 参数
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    ///
    /// # 渲染流程
    /// 1. 创建水平布局（支持自动换行）
    /// 2. 依次渲染每个文本片段
    pub fn render(&self, ui: &mut Ui, theme: &Theme) {
        // 使用 horizontal_wrapped 支持自动换行
        ui.horizontal_wrapped(|ui| {
            for span in &self.spans {
                span.render(ui, theme);
            }
        });
    }
}

/// 文本片段枚举
///
/// 表示单个文本片段及其格式。每个片段有特定的渲染样式。
///
/// # 变体说明
/// - `Plain`: 普通文本，使用基础样式
/// - `Strong`: 粗体文本，加粗显示
/// - `Emphasis`: 斜体文本，倾斜显示
/// - `InlineCode`: 行内代码，使用等宽字体和背景色
/// - `Hyperlink`: 超链接，可点击跳转
#[derive(Clone, Debug)]
pub enum Span {
    /// 普通文本
    Plain(String),
    /// 粗体文本
    Strong(String),
    /// 斜体文本
    Emphasis(String),
    /// 行内代码
    InlineCode(String),
    /// 超链接
    Hyperlink {
        /// 显示文本
        text: String,
        /// 链接地址
        url: String,
    },
}

impl Span {
    /// 获取文本内容
    ///
    /// # 返回值
    /// 文本内容的引用（不包括格式信息）
    ///
    /// # 示例
    /// ```
    /// use pajo::model::InlineContent;
    ///
    /// let span = InlineContent::strong("Hello");
    /// assert_eq!(span.text(), "Hello");
    /// ```
    pub fn text(&self) -> &str {
        match self {
            Span::Plain(s) => s,
            Span::Strong(s) => s,
            Span::Emphasis(s) => s,
            Span::InlineCode(s) => s,
            Span::Hyperlink { text, .. } => text,
        }
    }

    /// 渲染文本片段到 UI
    ///
    /// # 参数
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    ///
    /// # 渲染规则
    /// 根据片段类型应用不同的样式：
    /// - Plain: 基础字体大小和颜色
    /// - Strong: 加粗显示
    /// - Emphasis: 斜体显示
    /// - InlineCode: 等宽字体 + 背景色 + 圆角
    /// - Hyperlink: 链接颜色 + 可点击
    pub fn render(&self, ui: &mut Ui, theme: &Theme) {
        match self {
            // 渲染普通文本
            Span::Plain(s) => {
                ui.label(RichText::new(s)
                    .size(theme.typography.base_size)
                    .color(theme.colors.text_primary));
            }

            // 渲染粗体文本
            Span::Strong(s) => {
                ui.label(RichText::new(s)
                    .size(theme.typography.base_size)
                    .color(theme.colors.text_primary)
                    .strong());
            }

            // 渲染斜体文本
            Span::Emphasis(s) => {
                ui.label(RichText::new(s)
                    .size(theme.typography.base_size)
                    .color(theme.colors.text_primary)
                    .italics());
            }

            // 渲染行内代码
            Span::InlineCode(s) => {
                // 使用 Frame 创建带背景色的容器
                egui::Frame::none()
                    .fill(theme.colors.code_background)
                    .inner_margin(egui::Vec2::new(4.0, 2.0))
                    .rounding(2.0)
                    .show(ui, |ui| {
                        ui.label(RichText::new(s)
                            .font(egui::FontId::monospace(theme.typography.base_size * 0.9))
                            .color(theme.colors.code_text));
                    });
            }

            // 渲染超链接
            Span::Hyperlink { text, url } => {
                ui.hyperlink_to(
                    RichText::new(text)
                        .size(theme.typography.base_size)
                        .color(theme.colors.link),
                    url,
                );
            }
        }
    }
}
