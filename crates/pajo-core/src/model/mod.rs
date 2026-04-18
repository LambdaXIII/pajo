//! 数据模型模块
//!
//! 本模块定义了文档的数据结构，采用分层设计：
//!
//! ```text
//! Document（文档）
//!   └── Vec<Block>（块级元素集合）
//!         ├── Heading（标题）
//!         ├── Paragraph（段落）
//!         ├── ListItem（列表项）
//!         ├── Code（代码块）
//!         ├── Quote（引用块）
//!         ├── Image（图片）
//!         ├── Table（表格）
//!         ├── Divider（分隔线）
//!         ├── Collapsible（可折叠容器）
//!         ├── Attachment（附件）
//!         └── Custom（自定义块）
//!               └── Inline（行内内容）
//!                     └── Vec<Span>（文本片段集合）
//!                           ├── Text（普通文本）
//!                           ├── Strong（粗体）
//!                           ├── Emphasis（斜体）
//!                           ├── Code（行内代码）
//!                           ├── Link（链接）
//!                           ├── Image（图片）
//!                           └── AttachmentRef（附件引用）
//! ```
//!
//! # 设计原则
//! 1. **不可变数据**: 使用 `Arc` 共享数据，避免不必要的复制
//! 2. **类型安全**: 使用枚举区分不同类型的块和行内元素
//! 3. **渲染分离**: 数据模型与渲染逻辑分离，便于扩展
//! 4. **来源追踪**: 每个块携带 SourceInfo，支持多文件拼接时的来源追踪

pub mod auxiliary;
pub mod block;
pub mod document;
pub mod inline;

// 重新导出主要类型
pub use auxiliary::{Attachment, AttachmentKind, ImageSource, LinkTarget};
pub use block::{Block, BlockKind, BlockMeta, SourceInfo};
pub use document::{Document, Source, SubDocument};
pub use inline::{Inline, InlinePosition, Span, TextSelection};
