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
/// # 使用示例
/// ```ignore
/// fn render_document(ui: &mut Ui) {
///     let mut canvas = Canvas::new(ui);
///
///     // 使用 canvas 进行渲染
///     canvas.ui().label("Hello World");
/// }
/// ```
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
    ///
    /// # 返回值
    /// 包装后的 Canvas 实例
    ///
    /// # 示例
    /// ```ignore
    /// let canvas = Canvas::new(ui);
    /// ```
    pub fn new(ui: &'a mut Ui) -> Self {
        Self { ui }
    }

    /// 获取底层 UI 引用
    ///
    /// # 返回值
    /// 可变的 egui UI 引用
    ///
    /// # 使用场景
    /// 当需要直接使用 egui API 时，可以通过此方法访问底层 UI。
    ///
    /// # 示例
    /// ```ignore
    /// let mut canvas = Canvas::new(ui);
    /// canvas.ui().label("Hello");
    /// ```
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }
}
