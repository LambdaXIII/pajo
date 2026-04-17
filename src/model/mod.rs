//! 数据模型模块
//!
//! 本模块定义了文档的数据结构，采用分层设计：
//!
//! ```text
//! Document（文档）
//!   └── Vec<Block>（块级元素集合）
//!         ├── Heading（标题）
//!         ├── Paragraph（段落）
//!         ├── List（列表）
//!         ├── CodeBlock（代码块）
//!         ├── BlockQuote（引用块）
//!         └── HorizontalRule（分隔线）
//!               └── InlineContent（行内内容）
//!                     └── Vec<Span>（文本片段集合）
//!                           ├── Plain（普通文本）
//!                           ├── Strong（粗体）
//!                           ├── Emphasis（斜体）
//!                           ├── InlineCode（行内代码）
//!                           └── Hyperlink（链接）
//! ```
//!
//! # 设计原则
//! 1. **不可变数据**: 使用 `Arc` 共享数据，避免不必要的复制
//! 2. **类型安全**: 使用枚举区分不同类型的块和行内元素
//! 3. **渲染分离**: 数据模型与渲染逻辑分离，便于扩展

pub mod block;
pub mod document;
pub mod inline;

pub use block::Block;
pub use document::Document;
pub use inline::{InlineContent, Span};
