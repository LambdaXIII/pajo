//! 文档模型定义
//!
//! 文档是 Pajo 的核心数据单元，包含块序列和来源信息。
//! 本模块定义了 [`Document`]、[`Source`] 和 [`SubDocument`] 等核心类型。
//!
//! # 设计架构
//! ```text
//! Document（文档）
//!   ├── id: DocumentId（文档唯一标识）
//!   ├── source: Source（文档来源）
//!   │     ├── Single: PathBuf（单文件来源）
//!   │     └── Composite: Vec<SubDocument>（多文件组合来源）
//!   ├── blocks: Vec<Block>（块序列）
//!   └── metadata: HashMap<String, String>（元数据）
//! ```
//!
//! # 内存管理
//! 使用 `Arc<Vec<Block>>` 共享内容数据：
//! - 避免文档复制时的深拷贝
//! - 支持多个视图共享同一文档
//! - 适合未来实现文档缓存和版本管理

use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::block::{Block, HeadingBlock};
use super::inline::Inline;
use super::TextContent;
use crate::core::{DocumentId, PluginId};

/// 文档
///
/// 表示一个完整的文档，是阅读区域显示的唯一内容实体。
///
/// # 字段说明
/// - `id`: 文档唯一标识
/// - `source`: 文档来源
/// - `blocks`: 块序列（使用 Box<dyn Block> 存储 trait 对象）
/// - `metadata`: 元数据
///
/// # 设计原理
/// - Document 是阅读区域显示的唯一内容实体
/// - Source 区分单文件和多文件组合
/// - 多文件场景下，SubDocument 记录各部分的来源信息
/// - 使用 Box<dyn Block> 支持不同类型的块（包括插件定义的块）
pub struct Document {
    /// 文档唯一标识
    pub id: DocumentId,
    /// 文档来源
    pub source: Source,
    /// 块序列
    pub blocks: Vec<Box<dyn Block>>,
    /// 元数据
    pub metadata: HashMap<String, String>,
}

impl Document {
    /// 创建新文档
    ///
    /// # 参数
    /// - `source`: 文档来源
    /// - `blocks`: 块序列
    ///
    /// # 返回值
    /// 返回带有新生成 ID 的文档
    pub fn new(source: Source, blocks: Vec<Box<dyn Block>>) -> Self {
        Self {
            id: DocumentId::new(),
            source,
            blocks,
            metadata: HashMap::new(),
        }
    }

    /// 创建带指定 ID 的文档
    ///
    /// # 参数
    /// - `id`: 文档 ID
    /// - `source`: 文档来源
    /// - `blocks`: 块序列
    pub fn with_id(id: DocumentId, source: Source, blocks: Vec<Box<dyn Block>>) -> Self {
        Self {
            id,
            source,
            blocks,
            metadata: HashMap::new(),
        }
    }

    /// 设置元数据
    ///
    /// # 参数
    /// - `metadata`: 元数据
    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }

    /// 添加元数据项
    ///
    /// # 参数
    /// - `key`: 元数据键
    /// - `value`: 元数据值
    pub fn with_meta(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// 创建单文件文档
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `blocks`: 块序列
    pub fn from_file(path: impl Into<PathBuf>, blocks: Vec<Box<dyn Block>>) -> Self {
        Self::new(Source::single(path), blocks)
    }

    /// 创建空文档
    ///
    /// # 参数
    /// - `source`: 文档来源
    pub fn empty(source: Source) -> Self {
        Self::new(source, vec![])
    }

    /// 获取块数量
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// 检查是否为空文档
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// 获取块
    ///
    /// # 参数
    /// - `index`: 块索引
    pub fn get_block(&self, index: usize) -> Option<&dyn Block> {
        self.blocks.get(index).map(|b| b.as_ref())
    }

    /// 获取块迭代器
    pub fn iter_blocks(&self) -> impl Iterator<Item = &dyn Block> {
        self.blocks.iter().map(|b| b.as_ref())
    }

    /// 根据 ID 查找块
    ///
    /// # 参数
    /// - `block_id`: 块 ID
    ///
    /// # 返回值
    /// 返回块的引用，如果未找到则返回 None。
    pub fn find_block(&self, block_id: &crate::core::BlockId) -> Option<&dyn Block> {
        self.blocks
            .iter()
            .find(|block| block.id() == *block_id)
            .map(|b| b.as_ref())
    }

    /// 获取块序列
    ///
    /// # 返回值
    /// 返回块序列的引用。
    pub fn blocks(&self) -> &[Box<dyn Block>] {
        &self.blocks
    }

    /// 获取元数据
    ///
    /// # 参数
    /// - `key`: 元数据键
    pub fn get_meta(&self, key: &str) -> Option<&String> {
        self.metadata.get(key)
    }

    /// 检查是否有元数据
    pub fn has_meta(&self, key: &str) -> bool {
        self.metadata.contains_key(key)
    }

    /// 获取文档标题
    ///
    /// 从元数据中获取标题，如果没有则尝试从第一个标题块获取。
    pub fn title(&self) -> Option<String> {
        // 首先尝试从元数据获取
        if let Some(title) = self.get_meta("title") {
            return Some(title.clone());
        }

        // 尝试从第一个标题块获取
        for block in self.blocks.iter() {
            if block.heading_level().is_some() {
                // 如果是标题块，尝试从 as_any 中获取内容
                if let Some(heading) = block.as_any().downcast_ref::<HeadingBlock>() {
                    let text = Inline::extract_plain_text(heading.inlines());
                    if !text.is_empty() {
                        return Some(text);
                    }
                }
            }
        }

        None
    }

    /// 检查是否为单文件来源
    pub fn is_single_source(&self) -> bool {
        matches!(self.source, Source::Single { .. })
    }

    /// 检查是否为多文件组合来源
    pub fn is_composite_source(&self) -> bool {
        matches!(self.source, Source::Composite { .. })
    }

    /// 创建欢迎页面文档
    ///
    /// 这是应用程序启动时显示的默认文档，用于：
    /// 1. 展示 Pajo 的基本功能
    /// 2. 演示所有支持的渲染能力
    /// 3. 提供快速入门指南
    ///
    /// # 返回值
    /// 返回预配置的欢迎文档实例
    ///
    /// # 注意
    /// 由于 Block 现在是 trait，需要具体的块类型实现。
    /// 此方法暂时返回空文档，实际内容应由插件提供。
    pub fn welcome() -> Self {
        // TODO: 当具体的块类型实现（如 HeadingBlock, ParagraphBlock 等）完成后，
        // 需要重写此方法以创建实际的欢迎页面内容。
        Self::empty(Source::single("welcome.md"))
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::empty(Source::single("untitled"))
    }
}

/// 文档来源
///
/// 表示文档的来源位置，区分单文件和多文件组合。
///
/// # 变体说明
/// - `Single`: 单文件来源
/// - `Composite`: 多文件组合来源
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    /// 单文件来源
    Single {
        /// 文件路径
        path: PathBuf,
    },
    /// 多文件组合来源
    Composite {
        /// 子文档列表
        parts: Vec<SubDocument>,
    },
}

impl Source {
    /// 创建单文件来源
    ///
    /// # 参数
    /// - `path`: 文件路径
    pub fn single(path: impl Into<PathBuf>) -> Self {
        Self::Single { path: path.into() }
    }

    /// 创建多文件组合来源
    ///
    /// # 参数
    /// - `parts`: 子文档列表
    pub fn composite(parts: Vec<SubDocument>) -> Self {
        Self::Composite { parts }
    }

    /// 从多个文件路径创建组合来源
    ///
    /// # 参数
    /// - `paths`: 文件路径列表
    /// - `parser`: 解析器插件 ID
    pub fn from_paths(paths: Vec<PathBuf>, parser: PluginId) -> Self {
        let parts = paths
            .into_iter()
            .map(|path| {
                // 初始时每个子文档的块范围都是空的，解析后更新
                SubDocument {
                    path,
                    block_range: 0..0,
                    parser: parser.clone(),
                }
            })
            .collect();
        Self::Composite { parts }
    }

    /// 获取主文件路径（单文件或组合的第一个文件）
    pub fn primary_path(&self) -> Option<&PathBuf> {
        match self {
            Self::Single { path } => Some(path),
            Self::Composite { parts } => parts.first().map(|p| &p.path),
        }
    }

    /// 获取所有文件路径
    pub fn all_paths(&self) -> Vec<&PathBuf> {
        match self {
            Self::Single { path } => vec![path],
            Self::Composite { parts } => parts.iter().map(|p| &p.path).collect(),
        }
    }

    /// 检查是否为单文件
    pub fn is_single(&self) -> bool {
        matches!(self, Self::Single { .. })
    }

    /// 检查是否为组合文件
    pub fn is_composite(&self) -> bool {
        matches!(self, Self::Composite { .. })
    }

    /// 获取文件数量
    pub fn file_count(&self) -> usize {
        match self {
            Self::Single { .. } => 1,
            Self::Composite { parts } => parts.len(),
        }
    }
}

/// 子文档
///
/// 多文件组合场景下，记录各部分的来源信息。
///
/// # 字段说明
/// - `path`: 文件路径
/// - `block_range`: 块索引范围
/// - `parser`: 解析者插件
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubDocument {
    /// 文件路径
    pub path: PathBuf,
    /// 块索引范围
    pub block_range: Range<usize>,
    /// 解析者插件
    pub parser: PluginId,
}

impl SubDocument {
    /// 创建新的子文档
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `block_range`: 块索引范围
    /// - `parser`: 解析者插件
    pub fn new(path: impl Into<PathBuf>, block_range: Range<usize>, parser: PluginId) -> Self {
        Self {
            path: path.into(),
            block_range,
            parser,
        }
    }

    /// 创建空的子文档（块范围待定）
    ///
    /// # 参数
    /// - `path`: 文件路径
    /// - `parser`: 解析者插件
    pub fn pending(path: impl Into<PathBuf>, parser: PluginId) -> Self {
        Self {
            path: path.into(),
            block_range: 0..0,
            parser,
        }
    }

    /// 设置块范围
    ///
    /// # 参数
    /// - `start`: 起始索引
    /// - `end`: 结束索引
    pub fn with_block_range(mut self, start: usize, end: usize) -> Self {
        self.block_range = start..end;
        self
    }

    /// 获取块数量
    pub fn block_count(&self) -> usize {
        self.block_range.end - self.block_range.start
    }

    /// 检查块范围是否有效
    pub fn has_valid_range(&self) -> bool {
        self.block_range.start < self.block_range.end
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BlockId;
    use crate::model::block::{Block, SourceInfo};
    use std::any::Any;

    /// 测试用的简单块实现
    struct TestBlock {
        id: BlockId,
        source: SourceInfo,
    }

    impl TestBlock {
        fn new(source: SourceInfo) -> Self {
            Self {
                id: BlockId::new(),
                source,
            }
        }
    }

    impl Block for TestBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            "test.block"
        }

        fn as_any(&self) -> &dyn Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(TestBlock {
                id: self.id.clone(),
                source: self.source.clone(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("TestBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .finish()
        }
    }

    fn create_test_block() -> Box<dyn Block> {
        let source = SourceInfo::core("test.md", 1..5);
        Box::new(TestBlock::new(source))
    }

    #[test]
    fn test_document_new() {
        let source = Source::single("test.md");
        let blocks: Vec<Box<dyn Block>> = vec![create_test_block()];
        let doc = Document::new(source.clone(), blocks);

        assert!(!doc.id.as_uuid().is_nil());
        assert!(doc.is_single_source());
        assert_eq!(doc.block_count(), 1);
    }

    #[test]
    fn test_document_with_metadata() {
        let source = Source::single("test.md");
        let doc = Document::empty(source)
            .with_meta("title", "Test Document")
            .with_meta("author", "Test Author");

        assert_eq!(doc.get_meta("title"), Some(&"Test Document".to_string()));
        assert_eq!(doc.get_meta("author"), Some(&"Test Author".to_string()));
        assert!(doc.has_meta("title"));
        assert!(!doc.has_meta("date"));
    }

    #[test]
    fn test_document_title_from_metadata() {
        let source = Source::single("test.md");
        let doc = Document::empty(source).with_meta("title", "Metadata Title");

        assert_eq!(doc.title(), Some("Metadata Title".to_string()));
    }

    #[test]
    fn test_document_title_from_heading() {
        use crate::model::{HeadingBlock, Inline};
        let source = Source::single("test.md");
        let block_source = SourceInfo::core("test.md", 1..2);
        let heading = HeadingBlock {
            id: BlockId::new(),
            source: block_source,
            level: 1,
            inlines: vec![Inline::text("Document Title")],
        };
        let blocks: Vec<Box<dyn Block>> = vec![Box::new(heading)];
        let doc = Document::new(source, blocks);

        assert_eq!(doc.title(), Some("Document Title".to_string()));
    }

    #[test]
    fn test_document_empty() {
        let source = Source::single("empty.md");
        let doc = Document::empty(source);

        assert!(doc.is_empty());
        assert_eq!(doc.block_count(), 0);
    }

    #[test]
    fn test_document_get_block() {
        let source = Source::single("test.md");
        let blocks: Vec<Box<dyn Block>> = vec![create_test_block(), create_test_block()];
        let doc = Document::new(source, blocks);

        assert!(doc.get_block(0).is_some());
        assert!(doc.get_block(1).is_some());
        assert!(doc.get_block(2).is_none());
    }

    #[test]
    fn test_document_iter_blocks() {
        let source = Source::single("test.md");
        let blocks: Vec<Box<dyn Block>> = vec![create_test_block(), create_test_block()];
        let doc = Document::new(source, blocks);

        let count = doc.iter_blocks().count();
        assert_eq!(count, 2);
    }

    #[test]
    fn test_document_find_block() {
        let source = Source::single("test.md");
        let block = create_test_block();
        let block_id = block.id();
        let blocks: Vec<Box<dyn Block>> = vec![block];
        let doc = Document::new(source, blocks);

        assert!(doc.find_block(&block_id).is_some());
        assert!(doc.find_block(&BlockId::new()).is_none());
    }

    #[test]
    fn test_source_single() {
        let source = Source::single("test.md");

        assert!(source.is_single());
        assert!(!source.is_composite());
        assert_eq!(source.file_count(), 1);
        assert_eq!(source.primary_path(), Some(&PathBuf::from("test.md")));
    }

    #[test]
    fn test_source_composite() {
        let parts = vec![
            SubDocument::pending("part1.md", PluginId::core()),
            SubDocument::pending("part2.md", PluginId::core()),
        ];
        let source = Source::composite(parts);

        assert!(!source.is_single());
        assert!(source.is_composite());
        assert_eq!(source.file_count(), 2);
        assert_eq!(source.primary_path(), Some(&PathBuf::from("part1.md")));
    }

    #[test]
    fn test_source_all_paths() {
        let source = Source::single("test.md");
        let paths = source.all_paths();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], &PathBuf::from("test.md"));

        let parts = vec![
            SubDocument::pending("a.md", PluginId::core()),
            SubDocument::pending("b.md", PluginId::core()),
        ];
        let source = Source::composite(parts);
        let paths = source.all_paths();
        assert_eq!(paths.len(), 2);
    }

    #[test]
    fn test_sub_document() {
        let sub = SubDocument::new("test.md", 0..10, PluginId::core());

        assert_eq!(sub.path, PathBuf::from("test.md"));
        assert_eq!(sub.block_count(), 10);
        assert!(sub.has_valid_range());
    }

    #[test]
    fn test_sub_document_pending() {
        let sub = SubDocument::pending("test.md", PluginId::core());

        assert!(!sub.has_valid_range());
        assert_eq!(sub.block_count(), 0);

        let sub = sub.with_block_range(5, 15);
        assert!(sub.has_valid_range());
        assert_eq!(sub.block_count(), 10);
    }

    #[test]
    fn test_document_default() {
        let doc = Document::default();

        assert!(doc.is_empty());
        assert!(doc.is_single_source());
    }

    #[test]
    fn test_document_welcome() {
        let doc = Document::welcome();

        // welcome() 现在返回空文档
        assert!(doc.is_empty());
        assert!(doc.is_single_source());
    }
}
