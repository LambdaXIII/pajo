//! 数据模型模块
//!
//! 本模块定义了文档的数据结构，采用分层设计：
//!
//! ```text
//! Document（文档）
//!   └── Vec<Block>（块级元素集合）
//!         ├── HeadingBlock（标题）
//!         ├── ParagraphBlock（段落）
//!         ├── CodeBlock（代码块）
//!         ├── QuoteBlock（引用块）
//!         ├── ListBlock（列表）
//!         ├── ListItemBlock（列表项）
//!         ├── ImageBlock（图片）
//!         ├── TableBlock（表格）
//!         └── ThematicBreakBlock（分隔线）
//!               └── Vec<Inline>（行内内容集合）
//!                     ├── Text（普通文本）
//!                     ├── Strong（粗体）
//!                     ├── Emphasis（斜体）
//!                     ├── Strikethrough（删除线）
//!                     ├── Code（行内代码）
//!                     ├── Link（链接）
//!                     ├── Image（图片）
//!                     ├── Emoji（表情符号）
//!                     ├── LineBreak（硬换行）
//!                     └── SoftBreak（软换行）
//! ```
//!
//! # 设计原则
//! 1. **只读抽象**: Block 是源文件的只读抽象，不保存运行时状态
//! 2. **类型安全**: 使用枚举区分不同类型的块和行内元素
//! 3. **渲染分离**: 数据模型与渲染逻辑分离，便于扩展
//! 4. **来源追踪**: 每个块携带 SourceInfo，支持多文件拼接时的来源追踪

pub mod auxiliary;
pub mod block;
pub mod document;
pub mod inline;

// 重新导出主要类型
pub use auxiliary::{ColumnAlignment, ImageSource, LinkTarget, ListItemMarker, TableCell};
pub use block::{
    Block, CodeBlock, ContainerContent, ErrorBlock, HeadingBlock, ImageBlock, ListBlock,
    ListItemBlock, ParagraphBlock, QuoteBlock, RawContent, SourceInfo, TableBlock, TextContent,
    ThematicBreakBlock,
};
pub use document::{Document, Source, SubDocument};
pub use inline::{Inline, TextFormat};
