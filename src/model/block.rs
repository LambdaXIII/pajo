//! 块级元素定义
//!
//! 块级元素是文档的主要结构单元，每个块占据独立的垂直空间。
//! 本模块定义了 [`Block`] 枚举，支持多种常见的文档块类型。
//!
//! # 支持的块类型
//! - **Heading**: 标题，支持 1-6 级
//! - **Paragraph**: 段落，包含行内内容
//! - **List**: 无序列表，包含多个列表项
//! - **CodeBlock**: 代码块，支持语言标签
//! - **BlockQuote**: 引用块，用于突出显示引用内容
//! - **HorizontalRule**: 水平分隔线

use egui::{RichText, Ui};

use super::inline::InlineContent;
use crate::theme::Theme;

/// 块级元素枚举
///
/// 表示文档中的一个独立块，每个块在渲染时占据独立的垂直空间。
///
/// # 设计说明
/// - 使用枚举而非 trait 对象，获得更好的性能（静态分发）
/// - 每个变体都是 `Clone` 的，便于文档复制和缓存
/// - `Debug` trait 用于调试输出
///
/// # 渲染约定
/// 每种块类型在渲染时都会：
/// 1. 添加适当的垂直间距
/// 2. 应用主题样式
/// 3. 渲染内容
#[derive(Clone, Debug)]
pub enum Block {
    /// 标题块
    ///
    /// # 字段
    /// - `level`: 标题级别，1-6（1 最大，6 最小）
    /// - `content`: 标题文本内容
    ///
    /// # 渲染规则
    /// - 字体大小根据级别缩放
    /// - 使用主题的标题颜色
    /// - 自动加粗显示
    Heading {
        /// 标题级别 (1-6)
        level: u8,
        /// 标题内容
        content: InlineContent,
    },

    /// 段落块
    ///
    /// # 字段
    /// - `content`: 段落内容，支持富文本格式
    ///
    /// # 渲染规则
    /// - 使用基础字体大小
    /// - 段落前后添加间距
    Paragraph {
        /// 段落内容
        content: InlineContent,
    },

    /// 无序列表块
    ///
    /// # 字段
    /// - `items`: 列表项集合，每项是一个行内内容
    ///
    /// # 渲染规则
    /// - 每项前显示圆点符号
    /// - 列表项左缩进
    /// - 项之间有适当间距
    List {
        /// 列表项集合
        items: Vec<InlineContent>,
    },

    /// 代码块
    ///
    /// # 字段
    /// - `language`: 可选的语言标签（如 "rust", "python"）
    /// - `code`: 代码文本
    ///
    /// # 渲染规则
    /// - 使用等宽字体
    /// - 背景色区分于普通文本
    /// - 语言标签以斜体小字显示
    CodeBlock {
        /// 语言标签（可选）
        language: Option<String>,
        /// 代码内容
        code: String,
    },

    /// 引用块
    ///
    /// # 字段
    /// - `content`: 引用内容
    ///
    /// # 渲染规则
    /// - 左侧显示彩色竖线
    /// - 背景色区分于普通文本
    /// - 适当内边距
    BlockQuote {
        /// 引用内容
        content: InlineContent,
    },

    /// 水平分隔线
    ///
    /// # 渲染规则
    /// - 显示一条水平线
    /// - 上下添加间距
    HorizontalRule,
}

impl Block {
    /// 创建标题块
    ///
    /// # 参数
    /// - `level`: 标题级别 (1-6)
    /// - `content`: 标题内容
    ///
    /// # 示例
    /// ```
    /// use pajo::model::{Block, InlineContent};
    ///
    /// let h1 = Block::heading(1, InlineContent::new("一级标题"));
    /// let h2 = Block::heading(2, InlineContent::new("二级标题"));
    /// ```
    pub fn heading(level: u8, content: InlineContent) -> Self {
        Self::Heading { level, content }
    }

    /// 创建段落块
    ///
    /// # 参数
    /// - `content`: 段落内容
    ///
    /// # 示例
    /// ```
    /// use pajo::model::{Block, InlineContent};
    ///
    /// let p = Block::paragraph(InlineContent::new("这是一段文字。"));
    /// ```
    pub fn paragraph(content: InlineContent) -> Self {
        Self::Paragraph { content }
    }

    /// 创建无序列表块
    ///
    /// # 参数
    /// - `items`: 列表项集合
    ///
    /// # 示例
    /// ```
    /// use pajo::model::{Block, InlineContent};
    ///
    /// let list = Block::list(vec![
    ///     InlineContent::new("第一项"),
    ///     InlineContent::new("第二项"),
    /// ]);
    /// ```
    pub fn list(items: Vec<InlineContent>) -> Self {
        Self::List { items }
    }

    /// 创建代码块（无语言标签）
    ///
    /// # 参数
    /// - `code`: 代码内容
    ///
    /// # 示例
    /// ```
    /// use pajo::model::Block;
    ///
    /// let code = Block::code_block("fn main() { println!(\"Hello\"); }");
    /// ```
    pub fn code_block(code: impl Into<String>) -> Self {
        Self::CodeBlock {
            language: None,
            code: code.into(),
        }
    }

    /// 创建代码块（带语言标签）
    ///
    /// # 参数
    /// - `language`: 语言名称
    /// - `code`: 代码内容
    ///
    /// # 示例
    /// ```
    /// use pajo::model::Block;
    ///
    /// let code = Block::code_block_with_lang("rust", "fn main() {}");
    /// ```
    pub fn code_block_with_lang(language: impl Into<String>, code: impl Into<String>) -> Self {
        Self::CodeBlock {
            language: Some(language.into()),
            code: code.into(),
        }
    }

    /// 创建引用块
    ///
    /// # 参数
    /// - `content`: 引用内容
    ///
    /// # 示例
    /// ```
    /// use pajo::model::{Block, InlineContent};
    ///
    /// let quote = Block::block_quote(InlineContent::new("这是一段引用。"));
    /// ```
    pub fn block_quote(content: InlineContent) -> Self {
        Self::BlockQuote { content }
    }

    /// 创建水平分隔线
    ///
    /// # 示例
    /// ```
    /// use pajo::model::Block;
    ///
    /// let hr = Block::horizontal_rule();
    /// ```
    pub fn horizontal_rule() -> Self {
        Self::HorizontalRule
    }

    /// 渲染块到 UI
    ///
    /// # 参数
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    ///
    /// # 渲染流程
    /// 根据块类型调用相应的渲染逻辑，应用主题样式。
    pub fn render(&self, ui: &mut Ui, theme: &Theme) {
        match self {
            // 渲染标题
            Self::Heading { level, content } => {
                // 计算标题字体大小
                // 使用主题中定义的缩放比例
                // heading_scale 数组索引 0 对应 h1，索引 5 对应 h6
                let size = theme.typography.base_size
                    * theme.typography.heading_scale.get((*level as usize).saturating_sub(1)).unwrap_or(&1.0);

                // 标题前添加间距
                ui.add_space(theme.spacing.heading_gap);

                // 创建标题文本样式
                let text = RichText::new(content.as_str())
                    .size(size)
                    .color(theme.colors.heading)
                    .strong();

                // 渲染标题
                ui.label(text);

                // 标题后添加较小间距
                ui.add_space(theme.spacing.heading_gap / 2.0);
            }

            // 渲染段落
            Self::Paragraph { content } => {
                // 段落前添加间距
                ui.add_space(theme.spacing.paragraph_gap);
                // 渲染段落内容（可能包含富文本）
                content.render(ui, theme);
            }

            // 渲染列表
            Self::List { items } => {
                // 列表前添加较小间距
                ui.add_space(theme.spacing.paragraph_gap / 2.0);

                // 遍历渲染每个列表项
                for item in items {
                    ui.horizontal(|ui| {
                        // 列表项缩进
                        ui.add_space(theme.spacing.list_indent);
                        // 渲染圆点符号
                        ui.label(RichText::new("•").color(theme.colors.list_bullet));
                        // 圆点与文本间距
                        ui.add_space(8.0);
                        // 渲染列表项内容
                        item.render(ui, theme);
                    });
                }

                // 列表后添加较小间距
                ui.add_space(theme.spacing.paragraph_gap / 2.0);
            }

            // 渲染代码块
            Self::CodeBlock { language, code } => {
                // 代码块前添加间距
                ui.add_space(theme.spacing.paragraph_gap);

                // 使用 Frame 创建带背景色的容器
                egui::Frame::none()
                    .fill(theme.colors.code_background)
                    .inner_margin(theme.spacing.code_padding)
                    .rounding(4.0)
                    .show(ui, |ui| {
                        // 如果有语言标签，显示在代码上方
                        if let Some(lang) = language {
                            ui.label(RichText::new(lang)
                                .size(theme.typography.base_size * 0.8)
                                .color(theme.colors.text_secondary)
                                .italics());
                            ui.add_space(4.0);
                        }

                        // 逐行渲染代码
                        // 使用等宽字体确保对齐
                        for line in code.lines() {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(line)
                                    .font(egui::FontId::monospace(theme.typography.base_size))
                                    .color(theme.colors.code_text));
                            });
                        }
                    });

                // 代码块后添加间距
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染引用块
            Self::BlockQuote { content } => {
                // 引用块前添加间距
                ui.add_space(theme.spacing.paragraph_gap);

                // 使用 Frame 创建带背景色的容器
                egui::Frame::none()
                    .fill(theme.colors.surface)
                    .inner_margin(egui::Vec2::new(16.0, 8.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // 获取可用区域用于绘制左侧竖线
                            let rect = ui.available_rect_before_wrap();
                            let painter = ui.painter();

                            // 绘制左侧彩色竖线
                            // 使用主题的主色调
                            painter.line_segment(
                                [rect.left_top(), rect.left_bottom()],
                                egui::Stroke::new(3.0, theme.colors.primary),
                            );

                            // 竖线与内容间距
                            ui.add_space(8.0);
                            // 渲染引用内容
                            content.render(ui, theme);
                        });
                    });

                // 引用块后添加间距
                ui.add_space(theme.spacing.paragraph_gap);
            }

            // 渲染水平分隔线
            Self::HorizontalRule => {
                // 分隔线上方间距
                ui.add_space(theme.spacing.paragraph_gap);
                // 使用 egui 的 Separator 组件
                ui.add(egui::Separator::default().horizontal());
                // 分隔线下方间距
                ui.add_space(theme.spacing.paragraph_gap);
            }
        }
    }
}
