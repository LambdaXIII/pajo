//! 文档模型定义
//!
//! 文档是 Pajo 的核心数据单元，包含标题和内容块集合。
//! 本模块定义了 [`Document`] 结构体及其相关方法。
//!
//! # 设计架构
//! ```text
//! Document
//!   ├── title: String（文档标题）
//!   └── content: Arc<Vec<Block>>（内容块集合）
//!         └── Block（块级元素）
//!               └── InlineContent（行内内容）
//!                     └── Span（文本片段）
//! ```
//!
//! # 内存管理
//! 使用 `Arc<Vec<Block>>` 共享内容数据：
//! - 避免文档复制时的深拷贝
//! - 支持多个视图共享同一文档
//! - 适合未来实现文档缓存和版本管理

use std::sync::Arc;

use egui::Ui;

use super::block::Block;
use super::inline::InlineContent;
use crate::theme::Theme;

/// 文档模型
///
/// 表示一个完整的文档，包含标题和内容块集合。
///
/// # 字段说明
/// - `title`: 文档标题，用于显示和标识
/// - `content`: 内容块集合，使用 `Arc` 共享以避免复制
///
/// # 设计说明
/// - `content` 使用 `Arc` 包装，支持：
///   - 多个视图共享同一文档
///   - 文档缓存和复用
///   - 高效的克隆操作
///
/// # 示例
/// ```
/// use pajo::model::{Document, Block, InlineContent};
///
/// // 创建文档
/// let doc = Document::new("我的文档", vec![
///     Block::heading(1, InlineContent::new("标题")),
///     Block::paragraph(InlineContent::new("段落内容")),
/// ]);
///
/// // 克隆文档（浅拷贝，共享内容）
/// let doc2 = doc.clone();
/// ```
#[derive(Clone, Debug)]
pub struct Document {
    /// 文档标题
    pub title: String,
    /// 内容块集合（使用 Arc 共享）
    pub content: Arc<Vec<Block>>,
}

impl Document {
    /// 创建新文档
    ///
    /// # 参数
    /// - `title`: 文档标题
    /// - `content`: 内容块集合
    ///
    /// # 示例
    /// ```
    /// use pajo::model::{Document, Block, InlineContent};
    ///
    /// let doc = Document::new("示例", vec![
    ///     Block::paragraph(InlineContent::new("Hello")),
    /// ]);
    /// ```
    pub fn new(title: impl Into<String>, content: Vec<Block>) -> Self {
        Self {
            title: title.into(),
            content: Arc::new(content),
        }
    }

    /// 创建欢迎页面文档
    ///
    /// 这是应用程序启动时显示的默认文档，用于：
    /// 1. 展示 Pajo 的基本功能
    /// 2. 演示所有支持的渲染能力
    /// 3. 提供快速入门指南
    ///
    /// # 内容结构
    /// - 应用标题和简介
    /// - 版本信息
    /// - 核心设计理念
    /// - 渲染能力展示（富文本、引用、代码块等）
    /// - 快捷操作指南
    /// - 技术栈信息
    ///
    /// # 返回值
    /// 返回预配置的欢迎文档实例
    pub fn welcome() -> Self {
        // 构建欢迎页面内容
        // 使用 Block 和 InlineContent 创建结构化文档
        let content = vec![
            // 主标题
            Block::heading(1, InlineContent::new("Pajo（一页书）")),
            // 副标题/简介
            Block::paragraph(InlineContent::new("一款专注于快速阅读与批注的文档阅读器")),

            // 分隔线
            Block::horizontal_rule(),

            // 版本信息
            Block::heading(2, InlineContent::new("版本")),
            Block::paragraph(InlineContent::new("v0.1.0")),

            // 设计理念
            Block::heading(2, InlineContent::new("简介")),
            Block::paragraph(InlineContent::new("Pajo 的核心设计理念是：")),
            Block::list(vec![
                InlineContent::new("极简专注：去除一切干扰，提供纯粹的阅读体验"),
                InlineContent::new("极速响应：无论文件大小，瞬间打开即刻阅读"),
                InlineContent::new("灵活扩展：几乎所有功能通过插件实现，核心保持极简"),
                InlineContent::new("批注绑定：批注与原文深度绑定，支持灵活管理"),
            ]),

            // 分隔线
            Block::horizontal_rule(),

            // 渲染能力展示
            Block::heading(2, InlineContent::new("渲染能力展示")),

            // 富文本格式展示
            Block::heading(3, InlineContent::new("富文本格式")),
            // 使用 from_spans 创建混合格式的段落
            Block::paragraph(InlineContent::from_spans(vec![
                InlineContent::plain("支持 "),
                InlineContent::strong("粗体"),
                InlineContent::plain("、"),
                InlineContent::emphasis("斜体"),
                InlineContent::plain("、"),
                InlineContent::inline_code("行内代码"),
                InlineContent::plain(" 以及 "),
                InlineContent::hyperlink("链接", "https://github.com"),
                InlineContent::plain(" 等格式。"),
            ])),

            // 引用块展示
            Block::heading(3, InlineContent::new("引用块")),
            Block::block_quote(InlineContent::new("这是一段引用文字，用于突出显示重要内容或引述他人观点。")),

            // 代码块展示
            Block::heading(3, InlineContent::new("代码块")),
            Block::code_block_with_lang("rust", r#"fn main() {
    println!("Hello, Pajo!");
}"#),

            // 多级标题展示
            Block::heading(3, InlineContent::new("多级标题")),
            Block::heading(4, InlineContent::new("四级标题")),
            Block::paragraph(InlineContent::new("这是四级标题下的内容。")),
            Block::heading(5, InlineContent::new("五级标题")),
            Block::paragraph(InlineContent::new("这是五级标题下的内容。")),
            Block::heading(6, InlineContent::new("六级标题")),
            Block::paragraph(InlineContent::new("这是六级标题下的内容。")),

            // 分隔线
            Block::horizontal_rule(),

            // 快捷操作
            Block::heading(2, InlineContent::new("快捷操作")),
            Block::list(vec![
                InlineContent::new("点击右上角按钮切换主题"),
                InlineContent::new("使用鼠标滚轮滚动内容"),
                InlineContent::new("调整窗口大小以适应阅读"),
            ]),

            // 技术栈
            Block::heading(2, InlineContent::new("技术栈")),
            Block::code_block_with_lang("toml", r#"[dependencies]
eframe = "0.29"
egui = "0.29"
serde = { version = "1.0", features = ["derive"] }"#),
        ];

        Self::new("欢迎", content)
    }

    /// 渲染文档到 UI
    ///
    /// # 参数
    /// - `ui`: egui UI 上下文
    /// - `theme`: 当前主题
    ///
    /// # 渲染流程
    /// 1. 创建垂直滚动区域
    /// 2. 设置最小宽度
    /// 3. 添加页边距
    /// 4. 依次渲染所有内容块
    ///
    /// # 布局说明
    /// - 使用 `ScrollArea::vertical()` 支持长文档滚动
    /// - 页边距设置为 48px，提供舒适的阅读体验
    /// - 内容宽度自适应窗口大小
    pub fn render(&self, ui: &mut Ui, theme: &Theme) {
        // 创建垂直滚动区域
        egui::ScrollArea::vertical().show(ui, |ui| {
            // 设置最小宽度，确保内容不会被过度压缩
            ui.set_min_width(ui.available_width());

            // 页边距（上下）
            let margin = 48.0;
            ui.add_space(margin);

            // 遍历渲染所有内容块
            for block in self.content.iter() {
                block.render(ui, theme);
            }

            // 底部边距
            ui.add_space(margin);
        });
    }
}
