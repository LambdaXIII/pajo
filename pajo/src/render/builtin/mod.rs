//! 内置渲染器模块
//!
//! 本模块提供所有内置块类型的渲染器实现。
//!
//! # 设计原则
//! - 内置渲染器不可覆盖，保证核心行为的稳定性
//! - 每个块类型有对应的渲染器
//! - 渲染器使用 egui 进行 UI 渲染
//!
//! # 支持的渲染器
//! - [`HeadingRenderer`]: 标题渲染器
//! - [`ParagraphRenderer`]: 段落渲染器
//! - [`CodeRenderer`]: 代码块渲染器
//! - [`QuoteRenderer`]: 引用块渲染器
//! - [`ListRenderer`]: 列表渲染器
//! - [`ImageRenderer`]: 图片渲染器
//! - [`TableRenderer`]: 表格渲染器
//! - [`DividerRenderer`]: 分隔线渲染器
//! - [`CollapsibleRenderer`]: 可折叠容器渲染器
//! - [`AttachmentRenderer`]: 附件渲染器

pub mod attachment;
pub mod builtin_renderers;
pub mod code;
pub mod collapsible;
pub mod divider;
pub mod heading;
pub mod image;
pub mod list;
pub mod paragraph;
pub mod quote;
pub mod table;

// 公开导出所有渲染器
pub use attachment::AttachmentRenderer;
pub use builtin_renderers::BuiltinRenderers;
pub use code::CodeRenderer;
pub use collapsible::CollapsibleRenderer;
pub use divider::DividerRenderer;
pub use heading::HeadingRenderer;
pub use image::ImageRenderer;
pub use list::ListRenderer;
pub use paragraph::ParagraphRenderer;
pub use quote::QuoteRenderer;
pub use table::TableRenderer;
