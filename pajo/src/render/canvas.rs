//! 渲染画布抽象
//!
//! 本模块定义了 [`Canvas`] 结构体，提供对 egui UI 的封装。
//!
//! # 设计意图
//! Canvas 是一个轻量级的 UI 抽象层，用于：
//! 1. 封装 egui 的 `Ui` 类型，提供更语义化的 API
//! 2. 为未来的渲染扩展预留接口
//! 3. 支持自定义渲染逻辑
//!
//! # 当前状态
//! 当前实现较为简单，主要提供对底层 `Ui` 的访问。
//! 未来可以扩展：
//! - 批注绘制
//! - 高亮绘制
//! - 选区绘制
//! - 自定义图形

use egui::Ui;

use pajo_core::model::{Document, Inline};
use crate::render::{RenderContext, builtin::BuiltinRenderers};
use crate::theme::Theme;

/// 渲染画布
///
/// 封装 egui 的 `Ui`，提供文档渲染的抽象层。
///
/// # 生命周期
/// Canvas 的生命周期通常与单次渲染调用相同：
/// 1. 创建 Canvas 实例
/// 2. 执行渲染操作
/// 3. Canvas 被丢弃
///
/// # 设计说明
/// - 使用生命周期 `'a` 确保引用安全
/// - 不持有任何所有权，只是 `Ui` 的包装
/// - 可以在未来扩展更多渲染方法而不改变 API
pub struct Canvas<'a> {
    /// 底层 egui UI 引用
    ui: &'a mut Ui,
}

impl<'a> Canvas<'a> {
    /// 创建新的画布实例
    ///
    /// # 参数
    /// - `ui`: egui UI 引用
    pub fn new(ui: &'a mut Ui) -> Self {
        Self { ui }
    }

    /// 获取底层 UI 引用
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }

    /// 渲染文档
    ///
    /// 使用内置渲染器将文档内容渲染到 UI。
    ///
    /// # 参数
    /// - `document`: 要渲染的文档
    /// - `theme`: 当前主题
    pub fn render_document(&mut self, document: &Document, theme: &Theme) {
        let builtin = BuiltinRenderers::new();

        egui::ScrollArea::vertical().show(self.ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add_space(48.0);

            for block in document.blocks() {
                let mut ctx = RenderContext::new(
                    ui,
                    block.id(),
                    document,
                    theme,
                );
                builtin.render(block.as_ref(), &mut ctx);
            }

            ui.add_space(48.0);
        });
    }

    /// 渲染行内内容列表
    ///
    /// # 参数
    /// - `inlines`: 行内内容列表
    /// - `_theme`: 当前主题
    pub fn render_inlines(&mut self, inlines: &[Inline], _theme: &Theme) {
        for inline in inlines {
            self.render_inline(inline, _theme);
        }
    }

    /// 渲染单个行内内容
    ///
    /// # 参数
    /// - `inline`: 行内内容
    /// - `_theme`: 当前主题
    fn render_inline(&mut self, inline: &Inline, _theme: &Theme) {
        match inline {
            Inline::Text { content, .. } => {
                self.ui.label(content);
            }
            Inline::Strong(inlines) => {
                // 粗体文本
                let text = Inline::extract_plain_text(inlines);
                self.ui.label(egui::RichText::new(text).strong());
            }
            Inline::Emphasis(inlines) => {
                // 斜体文本
                let text = Inline::extract_plain_text(inlines);
                self.ui.label(egui::RichText::new(text).italics());
            }
            Inline::Code(code) => {
                self.ui.code(code);
            }
            Inline::Link { text, target } => {
                if self.ui.link(text).clicked() {
                    // 处理链接点击
                    let _ = target;
                }
            }
            Inline::Image { alt, source } => {
                self.ui.label(format!("![{alt}]({source})"));
            }
            Inline::Emoji(emoji) => {
                self.ui.label(emoji);
            }
            Inline::LineBreak => {
                self.ui.label("");
            }
            Inline::Strikethrough(inlines) => {
                let text = Inline::extract_plain_text(inlines);
                self.ui.label(egui::RichText::new(text).strikethrough());
            }
            Inline::SoftBreak => {
                // 软换行，添加空格
                self.ui.label(" ");
            }
        }
    }
}
