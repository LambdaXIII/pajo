# 数据模型

本文档详细描述 Pajo 的数据模型设计。

---

## 核心结构

### Document

```mermaid
classDiagram
    class Document {
        +DocumentId id
        +Source source
        +Block[] blocks
        +Metadata metadata
    }
    
    class Source {
        <<enum>>
        Single: PathBuf
        Composite: SubDocument[]
    }
    
    class SubDocument {
        +PathBuf path
        +Range block_range
        +PluginId parser
    }
    
    Document --> Source
    Source --> SubDocument
```

```rust
/// 文档
pub struct Document {
    /// 文档唯一标识
    pub id: DocumentId,
    /// 文档来源
    pub source: Source,
    /// 块序列
    pub blocks: Vec<Block>,
    /// 元数据
    pub metadata: HashMap<String, String>,
}

/// 文档来源
pub enum Source {
    /// 单文件来源
    Single { path: PathBuf },
    /// 多文件组合来源
    Composite { parts: Vec<SubDocument> },
}

/// 子文档
pub struct SubDocument {
    /// 文件路径
    pub path: PathBuf,
    /// 块索引范围
    pub block_range: Range<usize>,
    /// 解析者插件
    pub parser: PluginId,
}
```

**设计原理**：
- Document 是阅读区域显示的唯一内容实体
- Source 区分单文件和多文件组合
- 多文件场景下，SubDocument 记录各部分的来源信息

---

## Block 结构

```mermaid
classDiagram
    class Block {
        +BlockId id
        +BlockKind kind
        +BlockMeta meta
        +SourceInfo source
    }
    
    class BlockId {
        +Uuid value
    }
    
    class BlockKind {
        <<enum>>
        Heading
        Paragraph
        Code
        Quote
        ListItem
        Image
        Table
        Divider
        Collapsible
        Attachment
        Custom
    }
    
    class BlockMeta {
        +HashMap attributes
        +bool interactive
        +bool collapsed
    }
    
    class SourceInfo {
        +PathBuf file
        +Range line_range
        +PluginId provider
        +PluginId parser
    }
    
    Block --> BlockId
    Block --> BlockKind
    Block --> BlockMeta
    Block --> SourceInfo
```

```rust
/// 块
pub struct Block {
    /// 唯一标识符
    pub id: BlockId,
    /// 块类型
    pub kind: BlockKind,
    /// 元数据
    pub meta: BlockMeta,
    /// 来源信息
    pub source: SourceInfo,
}

/// 块标识符
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(pub Uuid);

/// 块类型
pub enum BlockKind {
    // === 文本块 ===
    /// 标题
    Heading { level: u8, content: Inline },
    /// 段落
    Paragraph { content: Inline },
    /// 代码块
    Code { language: Option<String>, source: String },
    /// 引用块
    Quote { content: Vec<Block> },
    /// 列表项
    ListItem { content: Vec<Block>, checked: Option<bool> },
    
    // === 媒体块 ===
    /// 图片
    Image { source: ImageSource, alt: String },
    
    // === 结构块 ===
    /// 表格
    Table { headers: Vec<Inline>, rows: Vec<Vec<Inline>> },
    /// 分隔线
    Divider,
    /// 可折叠容器
    Collapsible { title: Inline, content: Vec<Block>, open: bool },
    
    // === 交互块 ===
    /// 附件
    Attachment { attachment: Attachment },
    
    // === 扩展块 ===
    /// 自定义块（插件定义）
    Custom { block_type: String, data: Value },
}

/// 块元数据
#[derive(Clone, Debug, Default)]
pub struct BlockMeta {
    /// 自定义属性
    pub attributes: HashMap<String, String>,
    /// 是否可交互
    pub interactive: bool,
    /// 折叠状态
    pub collapsed: bool,
}
```

**设计原理**：
- BlockId 使用 UUID，保证全局唯一
- BlockKind 枚举定义所有块类型
- Custom 变体用于插件扩展
- BlockMeta 存储可扩展的元数据

---

## 来源追踪

### SourceInfo

```rust
/// 来源信息
#[derive(Clone, Debug)]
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
```

**设计原理**：
- 记录 Block 的原始来源
- 支持批注追踪：批注可以定位到原始文件的具体行
- 支持多文件拼接：区分提供者和解析者

### 来源追踪流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant AN as 批注插件
    participant Core as 核心系统
    participant Doc as Document
    
    User->>AN: 选中文字，创建批注
    AN->>Core: 获取选中 Block
    Core->>Doc: 查找 Block
    Doc-->>Core: Block { source, ... }
    Core-->>AN: Block + SourceInfo
    
    Note over AN: 从 SourceInfo 获取<br/>原始文件路径和行号
    
    AN->>AN: 保存批注<br/>文件: main.md<br/>行号: 42-45
```

---

## 行内内容

### Inline

```rust
/// 行内内容
#[derive(Clone, Debug, Default)]
pub struct Inline {
    /// 行内片段序列
    pub spans: Vec<Span>,
}

impl Inline {
    /// 创建空内容
    pub fn empty() -> Self {
        Self { spans: vec![] }
    }
    
    /// 从纯文本创建
    pub fn text(s: impl Into<String>) -> Self {
        Self { spans: vec![Span::Text(s.into())] }
    }
    
    /// 获取纯文本
    pub fn as_plain_text(&self) -> String {
        self.spans.iter().map(|s| s.as_str()).collect()
    }
}
```

### Span

```rust
/// 行内片段
pub enum Span {
    /// 纯文本
    Text(String),
    /// 强调（斜体）
    Emphasis(Inline),
    /// 加粗
    Strong(Inline),
    /// 行内代码
    Code(String),
    /// 链接
    Link { text: String, target: LinkTarget },
    /// 图片（行内）
    Image { source: ImageSource, alt: String },
    /// 附件引用
    AttachmentRef { text: String, attachment: Attachment },
}

impl Span {
    /// 获取纯文本
    pub fn as_str(&self) -> String {
        match self {
            Span::Text(s) => s.clone(),
            Span::Emphasis(inner) => inner.as_plain_text(),
            Span::Strong(inner) => inner.as_plain_text(),
            Span::Code(s) => s.clone(),
            Span::Link { text, .. } => text.clone(),
            Span::Image { alt, .. } => alt.clone(),
            Span::AttachmentRef { text, .. } => text.clone(),
        }
    }
}
```

---

## 辅助类型

### ImageSource

```rust
/// 图片来源
pub enum ImageSource {
    /// 本地文件路径
    Path(PathBuf),
    /// 网络链接
    Url(String),
    /// 内嵌数据
    Data(Vec<u8>),
}
```

### LinkTarget

```rust
/// 链接目标
pub enum LinkTarget {
    /// 内部文档位置
    Internal(BlockId),
    /// 外部链接
    External(String),
    /// 文件路径
    File(PathBuf),
}
```

### Attachment

```rust
/// 附件
pub struct Attachment {
    /// 附件标识
    pub id: String,
    /// 显示名称
    pub name: String,
    /// 附件类型
    pub kind: AttachmentKind,
}

/// 附件类型
pub enum AttachmentKind {
    /// 文件
    File { path: PathBuf },
    /// URL
    Url { url: String },
    /// 内嵌数据
    Embedded { data: Vec<u8> },
}
```

---

## 相关文档

- [架构概览](overview.md)
- [插件系统](plugin.md)
- [插件协作](collaboration.md)
