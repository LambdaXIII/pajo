//! 渲染模块
//!
//! 本模块提供文档渲染相关的抽象和实现。
//!
//! # 设计说明
//! 渲染模块负责将数据模型转换为可视化的 UI 元素。
//!
//! # 内置渲染器
//! - [`builtin`]: 内置渲染器模块，包含所有内置块类型的渲染器
//!
//! # 核心类型
//! - [`Canvas`]: 渲染画布抽象，封装 egui UI
//! - [`RenderContext`]: 渲染上下文
//! - [`EguiRenderContext`]: egui 渲染上下文扩展

pub mod builtin;
pub mod canvas;
pub mod context;

pub use canvas::Canvas;
pub use context::{EguiRenderContext, RenderContext, RenderResult};
