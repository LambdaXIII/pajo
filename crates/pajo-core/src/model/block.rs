//! 块级元素定义
//!
//! 块级元素是文档的主要结构单元，每个块占据独立的垂直空间。
//! 本模块定义了 [`Block`]、[`BlockKind`]、[`BlockMeta`] 和 [`SourceInfo`] 等核心类型。
//!
//! # 支持的块类型
//! - **Heading**: 标题，支持 1-6 级
//! - **Paragraph**: 段落，包含行内内容
//! - **Code**: 代码块，支持语言标签
//! - **Quote**: 引用块，包含嵌套块
//! - **ListItem**: 列表项，支持任务列表
//! - **Image**: 图片块
//! - **Table**: 表格
//! - **Divider**: 分隔线
//! - **Collapsible**: 可折叠容器
//! - **Attachment**: 附件块
//! - **Custom**: 自定义块（插件扩展）

use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::auxiliary::{Attachment, ImageSource};
use super::inline::Inline;
use crate::core::{BlockId, PluginId};

/// 块
///
/// 文档内容的基本单元，每个块有唯一的 BlockId。
///
/// # 字段说明
/// - `id`: 唯一标识符
/// - `kind`: 块类型
/// - `meta`: 元数据
/// - `source`: 来源信息
///
/// # 设计原理
/// - BlockId 使用 UUID，保证全局唯一
/// - BlockKind 枚举定义所有块类型
/// - Custom 变体用于插件扩展
/// - BlockMeta 存储可扩展的元数据
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Block {
    /// 唯一标识符
    pub id: BlockId,
    /// 块类型
    pub kind: BlockKind,
    /// 元数据
    #[serde(default)]
    pub meta: BlockMeta,
    /// 来源信息
    pub source: SourceInfo,
}

impl Block {
    /// 创建新块
    ///
    /// # 参数
    /// - `kind`: 块类型
    /// - `source`: 来源信息
    ///
    /// # 返回值
    /// 返回带有新生成 ID 的块
    pub fn new(kind: BlockKind, source: SourceInfo) -> Self {
        Self {
            id: BlockId::new(),
            kind,
            meta: BlockMeta::default(),
            source,
        }
    }

    /// 创建带指定 ID 的块
    ///
    /// # 参数
    /// - `id`: 块 ID
    /// - `kind`: 块类型
    /// - `source`: 来源信息
    pub fn with_id(id: BlockId, kind: BlockKind, source: SourceInfo) -> Self {
        Self {
            id,
            kind,
            meta: BlockMeta::default(),
            source,
        }
    }

    /// 设置元数据
    ///
    /// # 参数
    /// - `meta`: 元数据
    pub fn with_meta(mut self, meta: BlockMeta) -> Self {
        self.meta = meta;
        self
    }

    /// 设置属性
    ///
    /// # 参数
    /// - `key`: 属性名
    /// - `value`: 属性值
    pub fn with_attribute(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.meta.attributes.insert(key.into(), value.into());
        self
    }

    /// 设置交互状态
    ///
    /// # 参数
    /// - `interactive`: 是否可交互
    pub fn with_interactive(mut self, interactive: bool) -> Self {
        self.meta.interactive = interactive;
        self
    }

    /// 设置折叠状态
    ///
    /// # 参数
    /// - `collapsed`: 是否折叠
    pub fn with_collapsed(mut self, collapsed: bool) -> Self {
        self.meta.collapsed = collapsed;
        self
    }
}

/// 块类型
///
/// 定义所有支持的块类型。
///
/// # 变体分类
/// - 文本块：Heading、Paragraph、Code、Quote、ListItem
/// - 媒体块：Image
/// - 结构块：Table、Divider、Collapsible
/// - 交互块：Attachment
/// - 扩展块：Custom
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum BlockKind {
    // === 文本块 ===
    /// 标题
    Heading {
        /// 标题级别 (1-6)
        level: u8,
        /// 标题内容
        content: Inline,
    },

    /// 段落
    Paragraph {
        /// 段落内容
        content: Inline,
    },

    /// 代码块
    Code {
        /// 语言标签
        language: Option<String>,
        /// 代码源码
        source: String,
    },

    /// 引用块
    Quote {
        /// 引用内容（嵌套块）
        content: Vec<Block>,
    },

    /// 列表项
    ListItem {
        /// 列表项内容（嵌套块）
        content: Vec<Block>,
        /// 任务列表的勾选状态（None 表示普通列表项）
        checked: Option<bool>,
    },

    // === 媒体块 ===
    /// 图片
    Image {
        /// 图片来源
        source: ImageSource,
        /// 替代文本
        alt: String,
    },

    // === 结构块 ===
    /// 表格
    Table {
        /// 表头
        headers: Vec<Inline>,
        /// 数据行
        rows: Vec<Vec<Inline>>,
    },

    /// 分隔线
    Divider,

    /// 可折叠容器
    Collapsible {
        /// 标题
        title: Inline,
        /// 内容（嵌套块）
        content: Vec<Block>,
        /// 展开状态
        open: bool,
    },

    // === 交互块 ===
    /// 附件
    Attachment {
        /// 附件
        attachment: Attachment,
    },

    // === 扩展块 ===
    /// 自定义块（插件定义）
    Custom {
        /// 块类型标识
        block_type: String,
        /// 自定义数据
        data: serde_json::Value,
    },
}

impl BlockKind {
    /// 创建标题
    ///
    /// # 参数
    /// - `level`: 标题级别 (1-6)
    /// - `content`: 标题内容
    pub fn heading(level: u8, content: Inline) -> Self {
        Self::Heading { level, content }
    }

    /// 创建一级标题
    pub fn h1(content: Inline) -> Self {
        Self::heading(1, content)
    }

    /// 创建二级标题
    pub fn h2(content: Inline) -> Self {
        Self::heading(2, content)
    }

    /// 创建三级标题
    pub fn h3(content: Inline) -> Self {
        Self::heading(3, content)
    }

    /// 创建四级标题
    pub fn h4(content: Inline) -> Self {
        Self::heading(4, content)
    }

    /// 创建五级标题
    pub fn h5(content: Inline) -> Self {
        Self::heading(5, content)
    }

    /// 创建六级标题
    pub fn h6(content: Inline) -> Self {
        Self::heading(6, content)
    }

    /// 创建段落
    ///
    /// # 参数
    /// - `content`: 段落内容
    pub fn paragraph(content: Inline) -> Self {
        Self::Paragraph { content }
    }

    /// 创建代码块
    ///
    /// # 参数
    /// - `language`: 语言标签（可选）
    /// - `source`: 代码源码
    pub fn code(language: Option<String>, source: impl Into<String>) -> Self {
        Self::Code {
            language,
            source: source.into(),
        }
    }

    /// 创建引用块
    ///
    /// # 参数
    /// - `content`: 引用内容
    pub fn quote(content: Vec<Block>) -> Self {
        Self::Quote { content }
    }

    /// 创建列表项
    ///
    /// # 参数
    /// - `content`: 列表项内容
    pub fn list_item(content: Vec<Block>) -> Self {
        Self::ListItem {
            content,
            checked: None,
        }
    }

    /// 创建任务列表项
    ///
    /// # 参数
    /// - `content`: 列表项内容
    /// - `checked`: 勾选状态
    pub fn task_item(content: Vec<Block>, checked: bool) -> Self {
        Self::ListItem {
            content,
            checked: Some(checked),
        }
    }

    /// 创建图片块
    ///
    /// # 参数
    /// - `source`: 图片来源
    /// - `alt`: 替代文本
    pub fn image(source: ImageSource, alt: impl Into<String>) -> Self {
        Self::Image {
            source,
            alt: alt.into(),
        }
    }

    /// 创建表格
    ///
    /// # 参数
    /// - `headers`: 表头
    /// - `rows`: 数据行
    pub fn table(headers: Vec<Inline>, rows: Vec<Vec<Inline>>) -> Self {
        Self::Table { headers, rows }
    }

    /// 创建分隔线
    pub fn divider() -> Self {
        Self::Divider
    }

    /// 创建可折叠容器
    ///
    /// # 参数
    /// - `title`: 标题
    /// - `content`: 内容
    /// - `open`: 展开状态
    pub fn collapsible(title: Inline, content: Vec<Block>, open: bool) -> Self {
        Self::Collapsible {
            title,
            content,
            open,
        }
    }

    /// 创建附件块
    ///
    /// # 参数
    /// - `attachment`: 附件
    pub fn attachment(attachment: Attachment) -> Self {
        Self::Attachment { attachment }
    }

    /// 创建自定义块
    ///
    /// # 参数
    /// - `block_type`: 块类型标识
    /// - `data`: 自定义数据
    pub fn custom(block_type: impl Into<String>, data: serde_json::Value) -> Self {
        Self::Custom {
            block_type: block_type.into(),
            data,
        }
    }

    /// 检查是否为标题
    pub fn is_heading(&self) -> bool {
        matches!(self, Self::Heading { .. })
    }

    /// 检查是否为段落
    pub fn is_paragraph(&self) -> bool {
        matches!(self, Self::Paragraph { .. })
    }

    /// 检查是否为代码块
    pub fn is_code(&self) -> bool {
        matches!(self, Self::Code { .. })
    }

    /// 检查是否为引用块
    pub fn is_quote(&self) -> bool {
        matches!(self, Self::Quote { .. })
    }

    /// 检查是否为列表项
    pub fn is_list_item(&self) -> bool {
        matches!(self, Self::ListItem { .. })
    }

    /// 检查是否为任务列表项
    pub fn is_task_item(&self) -> bool {
        matches!(
            self,
            Self::ListItem {
                checked: Some(_),
                ..
            }
        )
    }

    /// 检查是否为图片
    pub fn is_image(&self) -> bool {
        matches!(self, Self::Image { .. })
    }

    /// 检查是否为表格
    pub fn is_table(&self) -> bool {
        matches!(self, Self::Table { .. })
    }

    /// 检查是否为分隔线
    pub fn is_divider(&self) -> bool {
        matches!(self, Self::Divider)
    }

    /// 检查是否为可折叠容器
    pub fn is_collapsible(&self) -> bool {
        matches!(self, Self::Collapsible { .. })
    }

    /// 检查是否为附件
    pub fn is_attachment(&self) -> bool {
        matches!(self, Self::Attachment { .. })
    }

    /// 检查是否为自定义块
    pub fn is_custom(&self) -> bool {
        matches!(self, Self::Custom { .. })
    }
}

/// 块元数据
///
/// 存储块的可扩展元数据信息。
///
/// # 字段说明
/// - `attributes`: 自定义属性键值对
/// - `interactive`: 是否可交互
/// - `collapsed`: 折叠状态
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockMeta {
    /// 自定义属性
    #[serde(default)]
    pub attributes: HashMap<String, String>,
    /// 是否可交互
    #[serde(default)]
    pub interactive: bool,
    /// 折叠状态
    #[serde(default)]
    pub collapsed: bool,
}

impl BlockMeta {
    /// 创建新的元数据
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加属性
    ///
    /// # 参数
    /// - `key`: 属性名
    /// - `value`: 属性值
    pub fn with_attribute(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.attributes.insert(key.into(), value.into());
        self
    }

    /// 设置交互状态
    pub fn with_interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// 设置折叠状态
    pub fn with_collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// 获取属性
    ///
    /// # 参数
    /// - `key`: 属性名
    pub fn get_attribute(&self, key: &str) -> Option<&String> {
        self.attributes.get(key)
    }

    /// 检查是否有属性
    pub fn has_attribute(&self, key: &str) -> bool {
        self.attributes.contains_key(key)
    }
}

/// 来源信息
///
/// 记录 Block 的原始来源，支持批注追踪和多文件拼接。
///
/// # 字段说明
/// - `file`: 原始文件路径
/// - `line_range`: 原始行号范围
/// - `provider`: 提供者插件（如文件夹浏览插件）
/// - `parser`: 解析者插件（如 Markdown 插件）
///
/// # 设计原理
/// - 记录 Block 的原始来源
/// - 支持批注追踪：批注可以定位到原始文件的具体行
/// - 支持多文件拼接：区分提供者和解析者
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceInfo {
    /// 原始文件路径
    pub file: PathBuf,
    /// 原始行号范围
    pub line_range: Range<usize>,
    /// 提供者插件（如文件夹浏览插件）
    pub provider: PluginId,
    /// 解析者插件（如 Markdown 插件）
    pub parser: PluginId,
}

impl SourceInfo {
    /// 创建新的来源信息
    ///
    /// # 参数
    /// - `file`: 原始文件路径
    /// - `line_range`: 原始行号范围
    /// - `provider`: 提供者插件
    /// - `parser`: 解析者插件
    pub fn new(
        file: impl Into<PathBuf>,
        line_range: Range<usize>,
        provider: PluginId,
        parser: PluginId,
    ) -> Self {
        Self {
            file: file.into(),
            line_range,
            provider,
            parser,
        }
    }

    /// 创建核心系统来源
    ///
    /// 用于核心系统生成的块。
    ///
    /// # 参数
    /// - `file`: 文件路径
    /// - `line_range`: 行号范围
    pub fn core(file: impl Into<PathBuf>, line_range: Range<usize>) -> Self {
        Self {
            file: file.into(),
            line_range,
            provider: PluginId::core(),
            parser: PluginId::core(),
        }
    }

    /// 创建单行来源
    ///
    /// # 参数
    /// - `file`: 文件路径
    /// - `line`: 行号
    /// - `provider`: 提供者插件
    /// - `parser`: 解析者插件
    pub fn single_line(
        file: impl Into<PathBuf>,
        line: usize,
        provider: PluginId,
        parser: PluginId,
    ) -> Self {
        Self {
            file: file.into(),
            line_range: line..line + 1,
            provider,
            parser,
        }
    }

    /// 获取起始行号
    pub fn start_line(&self) -> usize {
        self.line_range.start
    }

    /// 获取结束行号
    pub fn end_line(&self) -> usize {
        self.line_range.end
    }

    /// 获取行数
    pub fn line_count(&self) -> usize {
        self.line_range.end - self.line_range.start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_new() {
        let source = SourceInfo::core("test.md", 1..5);
        let block = Block::new(BlockKind::divider(), source.clone());

        assert!(!block.id.as_uuid().is_nil());
        assert!(block.kind.is_divider());
        assert_eq!(block.source.file, PathBuf::from("test.md"));
    }

    #[test]
    fn test_block_with_meta() {
        let source = SourceInfo::core("test.md", 1..5);
        let meta = BlockMeta::new()
            .with_attribute("class", "highlight")
            .with_interactive(true);
        let block = Block::new(BlockKind::divider(), source).with_meta(meta);

        assert_eq!(
            block.meta.get_attribute("class"),
            Some(&"highlight".to_string())
        );
        assert!(block.meta.interactive);
    }

    #[test]
    fn test_block_kind_heading() {
        let heading = BlockKind::h1(Inline::text("Title"));
        assert!(heading.is_heading());
        assert!(!heading.is_paragraph());

        let h2 = BlockKind::h2(Inline::text("Subtitle"));
        assert!(h2.is_heading());
    }

    #[test]
    fn test_block_kind_paragraph() {
        let para = BlockKind::paragraph(Inline::text("Content"));
        assert!(para.is_paragraph());
        assert!(!para.is_heading());
    }

    #[test]
    fn test_block_kind_code() {
        let code = BlockKind::code(Some("rust".to_string()), "fn main() {}");
        assert!(code.is_code());

        let code_no_lang = BlockKind::code(None, "some code");
        assert!(code_no_lang.is_code());
    }

    #[test]
    fn test_block_kind_list_item() {
        let item = BlockKind::list_item(vec![]);
        assert!(item.is_list_item());
        assert!(!item.is_task_item());

        let task = BlockKind::task_item(vec![], true);
        assert!(task.is_list_item());
        assert!(task.is_task_item());
    }

    #[test]
    fn test_block_kind_table() {
        let table = BlockKind::table(
            vec![Inline::text("Header")],
            vec![vec![Inline::text("Cell")]],
        );
        assert!(table.is_table());
    }

    #[test]
    fn test_block_kind_collapsible() {
        let collapsible = BlockKind::collapsible(Inline::text("Title"), vec![], false);
        assert!(collapsible.is_collapsible());
    }

    #[test]
    fn test_block_kind_custom() {
        let custom = BlockKind::custom("custom_type", serde_json::json!({"key": "value"}));
        assert!(custom.is_custom());
    }

    #[test]
    fn test_block_meta() {
        let meta = BlockMeta::new()
            .with_attribute("id", "test-block")
            .with_interactive(true)
            .with_collapsed(false);

        assert_eq!(meta.get_attribute("id"), Some(&"test-block".to_string()));
        assert!(meta.has_attribute("id"));
        assert!(!meta.has_attribute("class"));
        assert!(meta.interactive);
        assert!(!meta.collapsed);
    }

    #[test]
    fn test_source_info() {
        let source = SourceInfo::new(
            "test.md",
            10..20,
            PluginId::core(),
            PluginId::new("markdown"),
        );

        assert_eq!(source.start_line(), 10);
        assert_eq!(source.end_line(), 20);
        assert_eq!(source.line_count(), 10);
    }

    #[test]
    fn test_source_info_single_line() {
        let source = SourceInfo::single_line("test.md", 5, PluginId::core(), PluginId::core());

        assert_eq!(source.start_line(), 5);
        assert_eq!(source.line_count(), 1);
    }
}
