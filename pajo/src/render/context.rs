//! 渲染上下文
//!
//! 本模块定义了 [`RenderContext`] 结构体，提供渲染时需要的上下文信息。

use egui::Ui;

use pajo_core::{BlockId, Document};
use pajo_core::plugin::{Rect, RenderContext as RenderContextTrait, Theme as ThemeTrait};

use crate::theme::Theme;

/// 渲染结果
pub use pajo_core::plugin::RenderResult;

// ============================================================================
// Egui 扩展 trait
// ============================================================================

/// egui 渲染上下文扩展
///
/// 提供对 egui UI 和具体 Theme 类型的访问。
/// 内置渲染器使用此 trait 来访问 egui 特定的功能。
///
/// # 设计说明
/// 这个 trait 扩展了 `RenderContext` trait，提供：
/// - 对 egui `Ui` 的直接访问
/// - 对具体 `Theme` 结构体的访问（而非 trait object）
///
/// 只有 `RenderContext` 结构体实现了此 trait。
pub trait EguiRenderContext: RenderContextTrait {
    /// 获取 egui UI 引用
    fn egui_ui(&mut self) -> &mut Ui;

    /// 获取具体的 Theme 结构体引用
    fn concrete_theme(&self) -> &Theme;
}

/// 渲染上下文
///
/// 提供块渲染器访问渲染环境的能力。
///
/// # 字段说明
/// - `ui`: egui UI 上下文
/// - `theme`: 当前主题
/// - `document`: 当前文档
/// - `current_block_id`: 当前渲染的块 ID
pub struct RenderContext<'a> {
    /// egui UI 上下文
    pub ui: &'a mut Ui,
    /// 当前主题
    pub theme: &'a Theme,
    /// 当前文档
    pub document: &'a Document,
    /// 当前块 ID
    pub current_block_id: BlockId,
}

impl<'a> RenderContext<'a> {
    /// 创建新的渲染上下文
    ///
    /// # 参数
    /// - `ui`: egui UI 上下文
    /// - `current_block_id`: 当前块 ID
    /// - `document`: 当前文档
    /// - `theme`: 当前主题
    pub fn new(
        ui: &'a mut Ui,
        current_block_id: BlockId,
        document: &'a Document,
        theme: &'a Theme,
    ) -> Self {
        Self {
            ui,
            theme,
            document,
            current_block_id,
        }
    }
}

// ============================================================================
// pajo_core::plugin::RenderContext trait 实现
// ============================================================================

impl RenderContextTrait for RenderContext<'_> {
    fn theme(&self) -> &dyn ThemeTrait {
        self.theme
    }

    fn document(&self) -> &Document {
        self.document
    }

    fn current_block_id(&self) -> &BlockId {
        &self.current_block_id
    }

    fn add_space(&mut self, amount: f32) {
        self.ui.add_space(amount);
    }

    fn label(&mut self, text: &str) {
        self.ui.label(text);
    }

    fn available_width(&self) -> f32 {
        self.ui.available_width()
    }

    fn available_rect(&self) -> Rect {
        let rect = self.ui.available_rect_before_wrap();
        Rect::new(
            rect.min.x,
            rect.min.y,
            rect.max.x,
            rect.max.y,
        )
    }
}

// ============================================================================
// EguiRenderContext trait 实现
// ============================================================================

impl EguiRenderContext for RenderContext<'_> {
    fn egui_ui(&mut self) -> &mut Ui {
        self.ui
    }

    fn concrete_theme(&self) -> &Theme {
        self.theme
    }
}
