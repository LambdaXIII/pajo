# Pajo 架构设计文档

## 1. 设计哲学

### 1.1 核心原则

**核心极简，能力外延**

- 核心只提供基础设施：窗口管理、插件系统、主题系统、渲染基础设施、共享能力引擎
- 所有业务功能通过插件实现，包括 Markdown 解析、大纲、搜索、批注、翻页布局等
- 内置插件验证核心能力，用户可自由启用/禁用

**布局策略化**

- 核心只提供滚动布局策略
- 其他布局方式（翻页、双栏等）通过插件实现
- 布局策略可动态切换，插件可覆盖用户设置

### 1.2 架构目标

| 目标 | 说明 |
|------|------|
| 可扩展性 | 新功能通过插件添加，不修改核心 |
| 可维护性 | 清晰的接口边界，模块间松耦合 |
| 性能 | 虚拟化渲染、增量更新、多线程解析 |
| 稳定性 | 插件崩溃隔离，核心永不崩溃 |

---

## 2. 系统架构概览

```mermaid
flowchart TB
    subgraph App["应用层 Application Layer"]
        WM[窗口管理]
        IS[输入系统]
        ED[事件分发器]
        LM[布局管理器]
    end
    
    subgraph Core["核心层 Core Layer"]
        subgraph PS["插件系统"]
            PL[加载器]
            PR[注册表]
            PLC[生命周期]
        end
        
        subgraph TS["主题系统"]
            TM[主题管理器]
        end
        
        subgraph SC["共享能力引擎"]
            RD[资源发现]
            SE[搜索引擎]
            SS[设置存储]
        end
        
        subgraph RI["渲染基础设施"]
            CA[画布抽象]
            DS[装饰系统]
        end
        
        subgraph LS["布局策略系统"]
            SL[滚动布局]
            LSR[策略注册表]
        end
    end
    
    subgraph Plugin["插件层 Plugin Layer"]
        MP[Markdown插件]
        IP[图片插件]
        OP[大纲插件]
        SP[搜索插件]
        FP[文件夹插件]
        AP[批注插件]
        PGP[翻页布局插件]
    end
    
    App --> Core
    Core -->|Document Model| Plugin
    Plugin -->|LayoutStrategy| LS
```

---

## 3. 核心层（Core Layer）

### 3.1 应用框架

#### 3.1.1 窗口管理

```rust
pub struct WindowManager {
    native_window: NativeWindow,
    viewport: Viewport,
    scale_factor: f32,
}

impl WindowManager {
    pub fn new(config: WindowConfig) -> Result<Self, WindowError>;
    pub fn run_event_loop(&mut self, app: impl App) -> !;
    pub fn request_redraw(&self);
    pub fn viewport(&self) -> &Viewport;
}
```

**职责**：
- 创建和管理原生窗口
- 处理系统事件（窗口大小变化、焦点变化等）
- 管理 DPI 缩放
- 提供视口信息给布局策略

#### 3.1.2 输入系统

```rust
pub struct InputSystem {
    keyboard: KeyboardState,
    mouse: MouseState,
    shortcuts: ShortcutManager,
}

impl InputSystem {
    pub fn process_event(&mut self, event: WindowEvent) -> Vec<InputEvent>;
    pub fn register_shortcut(&mut self, shortcut: Shortcut, handler: CommandId);
}
```

**职责**：
- 将原生输入事件转换为应用事件
- 管理快捷键注册和分发
- 支持插件注册自定义快捷键

#### 3.1.3 事件分发器

```rust
pub struct EventDispatcher {
    subscribers: HashMap<EventType, Vec<SubscriberId>>,
    queue: VecDeque<Event>,
}

impl EventDispatcher {
    pub fn subscribe(&mut self, event_type: EventType, subscriber: SubscriberId);
    pub fn publish(&mut self, event: Event);
    pub fn dispatch(&mut self, plugin_system: &mut PluginSystem);
}
```

**职责**：
- 维护事件订阅关系
- 异步事件队列管理
- 将事件路由到对应插件

#### 3.1.4 布局管理器

```rust
pub struct LayoutManager {
    strategies: HashMap<StrategyId, Box<dyn LayoutStrategy>>,
    active_strategy: StrategyId,
    viewport: Viewport,
}

impl LayoutManager {
    /// 注册布局策略
    pub fn register_strategy(&mut self, id: StrategyId, strategy: Box<dyn LayoutStrategy>);
    
    /// 切换布局策略
    pub fn set_active_strategy(&mut self, id: StrategyId) -> Result<(), LayoutError>;
    
    /// 获取当前策略
    pub fn active_strategy(&self) -> &dyn LayoutStrategy;
    
    /// 渲染文档
    pub fn render(&self, doc: &Document, canvas: &mut Canvas) {
        self.active_strategy.render(doc, &self.viewport, canvas);
    }
    
    /// 处理导航
    pub fn navigate(&self, action: NavigationAction) -> ViewportChange {
        self.active_strategy.navigate(action, &self.context())
    }
}
```

**职责**：
- 管理所有布局策略
- 维护当前活动策略
- 将渲染和导航委托给策略

#### 3.1.5 应用控制

```rust
/// 应用生命周期控制
pub trait AppControl: Send + Sync {
    /// 正常退出应用
    fn exit(&self) -> !;
    
    /// 退出并输出内容到 stdout
    fn exit_with_output(&self, output: &str) -> !;
    
    /// 重启应用
    fn restart(&self) -> !;
}
```

**用途**：
- 插件控制应用生命周期
- 审阅模式输出 XML
- 优雅退出和重启

### 3.2 插件系统

#### 3.2.1 架构设计

采用 **WASM 优先** 策略，兼顾安全性和性能：

```rust
pub enum PluginType {
    /// WASM 插件 - 沙箱安全，第三方首选
    Wasm(WasmPlugin),
    /// 原生插件 - 高性能，内置插件使用
    Native(NativePlugin),
}

pub struct PluginSystem {
    wasm_runtime: WasmRuntime,
    native_loader: NativeLoader,
    registry: PluginRegistry,
    lifecycle: LifecycleManager,
}
```

**选择理由**：
- WASM 提供内存安全和沙箱隔离
- 内置插件使用原生代码获得最佳性能
- 未来可扩展 IPC 模式实现进程级隔离

#### 3.2.2 插件生命周期

```rust
pub trait Plugin: Send + Sync {
    /// 插件元数据
    fn metadata(&self) -> PluginMetadata;
    
    /// 初始化 - 注册能力、申请资源
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError>;
    
    /// 启用 - 开始处理事件
    fn activate(&mut self) -> Result<(), PluginError>;
    
    /// 禁用 - 停止处理，释放临时资源
    fn deactivate(&mut self);
    
    /// 卸载 - 清理所有资源
    fn shutdown(&mut self);
}

pub struct PluginMetadata {
    pub id: PluginId,
    pub name: String,
    pub version: Version,
    pub api_version: ApiVersion,
    pub description: String,
    pub author: String,
}
```

#### 3.2.3 能力注册与发现

```rust
pub struct PluginApi {
    capabilities: CapabilityRegistry,
    settings: SettingsAccess,
    events: EventAccess,
    render: RenderAccess,
    app_control: Box<dyn AppControl>,
    layout: LayoutControl,
}

impl PluginApi {
    /// 注册文件处理器
    pub fn register_file_handler(&mut self, handler: Box<dyn FileHandler>);
    
    /// 注册文档解析器
    pub fn register_parser(&mut self, parser: Box<dyn DocumentParser>);
    
    /// 注册资源渲染器
    pub fn register_renderer(&mut self, renderer: Box<dyn ResourceRenderer>);
    
    /// 注册面板提供者
    pub fn register_panel(&mut self, panel: Box<dyn PanelProvider>);
    
    /// 注册导航提供者
    pub fn register_navigation(&mut self, nav: Box<dyn NavigationProvider>);
    
    /// 注册链接处理器
    pub fn register_link_handler(&mut self, handler: Box<dyn LinkHandler>);
    
    /// 注册文件监视器
    pub fn register_file_watcher(&mut self, watcher: Box<dyn FileWatcher>);
    
    /// 注册 CLI 扩展
    pub fn register_cli_extension(&mut self, extension: Box<dyn CliExtension>);
    
    /// 注册布局策略
    pub fn register_layout_strategy(&mut self, id: StrategyId, strategy: Box<dyn LayoutStrategy>);
}
```

### 3.3 主题系统

#### 3.3.1 设计原则

- 主题内置，不提供自定义选项
- 3-5 个精心设计的完整主题
- 控制配色、字体、排版、间距等所有视觉元素

#### 3.3.2 数据结构

```rust
pub struct Theme {
    pub id: ThemeId,
    pub name: String,
    pub colors: ColorScheme,
    pub typography: Typography,
    pub spacing: Spacing,
    pub code_highlight: CodeHighlightTheme,
    pub mermaid: MermaidTheme,
    pub annotation: AnnotationTheme,
}

pub struct ColorScheme {
    pub background: Color,
    pub surface: Color,
    pub primary: Color,
    pub text: TextColors,
    pub code: CodeColors,
    pub annotation: AnnotationColors,
    pub link: LinkColors,
}

pub struct Typography {
    pub font_family: FontFamily,
    pub font_size: FontSizeScale,
    pub line_height: f32,
    pub heading_scale: HeadingScale,
    pub chinese_optimization: bool,  // 中文排版优化
}

pub struct Spacing {
    pub paragraph_gap: f32,
    pub heading_gap: f32,
    pub list_indent: f32,
    pub code_padding: f32,
    pub footnote_gap: f32,
}
```

#### 3.3.3 用户可见设置

```rust
pub struct UserPreferences {
    /// 主题选择
    pub theme: ThemeId,
    /// 字号档位
    pub font_size: FontSizeLevel,  // Small / Medium / Large
    /// 行宽档位
    pub line_width: LineWidthLevel, // Narrow / Medium / Wide
    /// 布局策略
    pub layout_strategy: StrategyId,  // "scroll" / "pagination" / etc.
}

pub enum FontSizeLevel {
    Small,   // 14px
    Medium,  // 16px (default)
    Large,   // 18px
}
```

### 3.4 共享能力引擎

#### 3.4.1 资源发现引擎

```rust
pub struct DiscoveryEngine {
    rules: Vec<DiscoveryRule>,
    cache: DiscoveryCache,
}

pub struct DiscoveryRule {
    pub name: String,
    pub pattern: GlobPattern,
    pub search_paths: Vec<PathBuf>,
    pub max_depth: u32,
    pub fuzzy_match: bool,
}

impl DiscoveryEngine {
    /// 根据源文件查找关联资源
    pub fn find_related(&self, source: &Path, resource_type: ResourceType) -> Vec<PathBuf>;
    
    /// 批量扫描目录
    pub fn scan_directory(&self, dir: &Path) -> DiscoveryResult;
    
    /// 更新缓存
    pub fn invalidate_cache(&mut self, path: &Path);
}
```

#### 3.4.2 搜索引擎

```rust
pub struct SearchEngine {
    index: SearchIndex,
    tokenizer: Tokenizer,
}

impl SearchEngine {
    /// 索引文档
    pub fn index_document(&mut self, doc: &Document);
    
    /// 增量更新
    pub fn update_document(&mut self, doc_id: DocumentId, changes: &[Change]);
    
    /// 执行搜索
    pub fn search(&self, query: &SearchQuery) -> SearchResult;
    
    /// 高亮计算
    pub fn calculate_highlights(&self, result: &SearchMatch) -> Vec<HighlightRange>;
}

pub struct SearchQuery {
    pub text: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
    pub scope: SearchScope, // All / Headings / Bold / Code / etc.
}
```

#### 3.4.3 设置存储引擎

```rust
pub struct SettingsStore {
    core_settings: CoreSettings,
    plugin_settings: HashMap<PluginId, PluginSettings>,
    storage: Box<dyn StorageBackend>,
}

impl SettingsStore {
    pub fn load_core(&self) -> Result<CoreSettings, SettingsError>;
    pub fn save_core(&mut self, settings: &CoreSettings) -> Result<(), SettingsError>;
    pub fn get_plugin_settings(&self, plugin_id: PluginId) -> Option<&PluginSettings>;
    pub fn set_plugin_settings(&mut self, plugin_id: PluginId, settings: PluginSettings);
    pub fn cleanup_orphan_settings(&mut self, active_plugins: &[PluginId]);
}
```

### 3.5 渲染基础设施

#### 3.5.1 画布抽象

```rust
pub struct Canvas {
    painter: Painter,
    clip_rect: Rect,
}

impl Canvas {
    pub fn draw_rect(&mut self, rect: Rect, fill: Fill, stroke: Stroke);
    pub fn draw_text(&mut self, pos: Pos2, text: &TextLayout, color: Color);
    pub fn draw_image(&mut self, rect: Rect, image: &ImageHandle);
    pub fn clip(&mut self, rect: Rect) -> Canvas;
    pub fn transform(&mut self, transform: Transform) -> Canvas;
}
```

#### 3.5.2 装饰系统

```rust
pub struct DecorationSystem {
    decorations: Vec<Decoration>,
}

pub struct Decoration {
    pub range: DocumentRange,
    pub style: DecorationStyle,
    pub priority: u8,
    pub plugin_id: PluginId,
}

impl DecorationSystem {
    pub fn add_decoration(&mut self, decoration: Decoration) -> DecorationId;
    pub fn remove_decoration(&mut self, id: DecorationId);
    pub fn decorations_in_range(&self, range: DocumentRange) -> Vec<&Decoration>;
}
```

### 3.6 布局策略系统

#### 3.6.1 布局策略接口

```rust
/// 布局策略接口
pub trait LayoutStrategy: Send + Sync {
    /// 策略唯一标识
    fn id(&self) -> &str;
    
    /// 策略名称
    fn name(&self) -> &str;
    
    /// 计算可见范围
    fn calculate_visible_range(&self, doc: &Document, viewport: &Viewport) -> Range<usize>;
    
    /// 位置映射（屏幕坐标 ↔ 文档位置）
    fn position_to_offset(&self, pos: Pos2, doc: &Document) -> Option<Position>;
    fn offset_to_position(&self, offset: Position, doc: &Document) -> Pos2;
    
    /// 导航处理
    fn navigate(&self, action: NavigationAction, ctx: &LayoutContext) -> ViewportChange;
    
    /// 渲染
    fn render(&self, doc: &Document, viewport: &Viewport, canvas: &mut Canvas, theme: &Theme);
    
    /// 视口变化通知
    fn on_viewport_change(&mut self, viewport: &Viewport);
}

pub struct LayoutContext<'a> {
    pub document: &'a Document,
    pub viewport: &'a Viewport,
    pub theme: &'a Theme,
}

pub enum NavigationAction {
    ScrollUp,
    ScrollDown,
    PageUp,
    PageDown,
    GoTo(Position),
    GoToOutline(&OutlineItem),
}

pub struct ViewportChange {
    pub new_offset: Option<Vec2>,
    pub highlight: Option<DocumentRange>,
}
```

#### 3.6.2 滚动布局（核心内置）

```rust
pub struct ScrollLayout {
    scroll_offset: f32,
    item_heights: Vec<f32>,
}

impl LayoutStrategy for ScrollLayout {
    fn id(&self) -> &str { "scroll" }
    fn name(&self) -> &str { "滚动布局" }
    
    fn calculate_visible_range(&self, doc: &Document, viewport: &Viewport) -> Range<usize> {
        // 虚拟滚动计算
        let start = self.find_item_at_y(self.scroll_offset);
        let end = self.find_item_at_y(self.scroll_offset + viewport.height);
        start..end
    }
    
    fn render(&self, doc: &Document, viewport: &Viewport, canvas: &mut Canvas, theme: &Theme) {
        // 只渲染可见区域
        let visible_range = self.calculate_visible_range(doc, viewport);
        for (idx, block) in doc.content[visible_range].iter().enumerate() {
            self.render_block(block, idx, canvas, theme);
        }
    }
    
    fn navigate(&self, action: NavigationAction, ctx: &LayoutContext) -> ViewportChange {
        match action {
            NavigationAction::ScrollUp => ViewportChange {
                new_offset: Some(Vec2::new(0.0, self.scroll_offset - 100.0)),
                highlight: None,
            },
            NavigationAction::PageDown => ViewportChange {
                new_offset: Some(Vec2::new(0.0, self.scroll_offset + ctx.viewport.height)),
                highlight: None,
            },
            NavigationAction::GoTo(pos) => ViewportChange {
                new_offset: Some(Vec2::new(0.0, self.offset_to_position(pos, ctx.document).y)),
                highlight: Some(DocumentRange::single(pos)),
            },
            _ => ViewportChange::default(),
        }
    }
}
```

---

## 4. 数据模型（Document Model）

### 4.1 核心结构

```rust
/// 文档是统一的内容抽象
pub struct Document {
    pub id: DocumentId,
    pub version: DocumentVersion,
    pub source: Source,
    pub metadata: Metadata,
    pub content: Arc<Vec<Block>>,
    pub navigation: Navigation,
    pub render_cache: RenderCache,
}

pub struct DocumentVersion {
    pub content_hash: String,
    pub modified_time: SystemTime,
    pub parser_version: String,
}

pub enum Source {
    Single(PathBuf),
    Composite(Vec<SubDocument>),
    Virtual { name: String, content_id: String },
}

pub struct SubDocument {
    pub id: SubDocumentId,
    pub path: PathBuf,
    pub range: Range<usize>,
    pub parser_plugin: PluginId,
}

pub struct Metadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub created: Option<DateTime>,
    pub modified: Option<DateTime>,
    pub tags: Vec<String>,
}

pub struct Navigation {
    pub outline: Vec<OutlineItem>,
    pub page_count: Option<usize>,
    pub word_count: usize,
}

pub struct OutlineItem {
    pub level: u8,
    pub title: String,
    pub position: Position,
    pub children: Vec<OutlineItem>,
}

pub struct RenderCache {
    pub text_layouts: HashMap<TextCacheKey, Galley>,
    pub image_textures: HashMap<ImageId, TextureHandle>,
    pub code_highlights: HashMap<CodeCacheKey, Vec<HighlightedLine>>,
}
```

### 4.2 内容块（Block）

#### 4.2.1 块级标识系统

每个块都有唯一标识符，用于：
- 批注绑定：批注需要精确定位到具体块
- 交互定位：点击事件需要知道点击了哪个块
- 状态管理：折叠/展开状态需要持久化

```rust
use uuid::Uuid;

/// 块级唯一标识符
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlockId(pub Uuid);

impl BlockId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for BlockId {
    fn default() -> Self {
        Self::new()
    }
}

/// 行内位置标识（用于精确文本选择）
#[derive(Clone, Debug)]
pub struct InlinePosition {
    /// 所在块 ID
    pub block_id: BlockId,
    /// Span 索引
    pub span_index: usize,
    /// 字符偏移
    pub char_offset: usize,
}

/// 文本选择范围
#[derive(Clone, Debug)]
pub struct TextSelection {
    pub start: InlinePosition,
    pub end: InlinePosition,
    pub selected_text: String,
}
```

#### 4.2.2 块元数据

```rust
use std::collections::HashMap;

/// 块元数据（可扩展）
#[derive(Clone, Debug, Default)]
pub struct BlockMeta {
    /// 来源插件 ID
    pub source_plugin: Option<PluginId>,
    /// 自定义属性（插件可存储任意数据）
    pub attributes: HashMap<String, String>,
    /// 是否可交互（影响点击事件处理）
    pub interactive: bool,
    /// 折叠状态（用于可折叠块）
    pub collapsed: bool,
    /// 附件引用（如果块关联附件）
    pub attachment_id: Option<String>,
}
```

#### 4.2.3 块内容定义

```rust
/// 块级元素
#[derive(Clone, Debug)]
pub struct Block {
    /// 唯一标识符
    pub id: BlockId,
    /// 块内容
    pub content: BlockContent,
    /// 元数据
    pub meta: BlockMeta,
}

/// 块内容类型
pub enum BlockContent {
    // === 基础块类型 ===
    
    /// 段落
    Paragraph { content: InlineContent },
    
    /// 标题
    Heading { level: u8, content: InlineContent },
    
    /// 代码块
    CodeBlock {
        language: Option<String>,
        code: String,
        /// 是否可折叠
        foldable: bool,
    },
    
    /// 引用块
    BlockQuote { content: Vec<Block> },
    
    /// 列表
    List {
        ordered: bool,
        start_number: Option<u32>,
        items: Vec<ListItem>,
    },
    
    /// 图片
    Image {
        alt: String,
        source: ImageSource,
        size_hint: Option<Size>,
    },
    
    /// 表格
    Table {
        headers: Vec<InlineContent>,
        rows: Vec<Vec<InlineContent>>,
    },
    
    /// 水平分隔线
    HorizontalRule,
    
    /// 脚注引用
    FootnoteReference { id: String, content: Vec<Block> },
    
    /// 原始 HTML
    RawHtml(String),
    
    // === 交互式块类型 ===
    
    /// 可折叠容器（用于 YAML 前置信息、长代码等）
    Collapsible {
        /// 折叠时显示的标题
        title: InlineContent,
        /// 折叠内容
        content: Vec<Block>,
        /// 默认是否展开
        default_open: bool,
    },
    
    /// 附件块（独立显示的附件）
    Attachment { attachment: Attachment },
    
    // === 插件扩展 ===
    
    /// 自定义块（插件定义）
    Custom(CustomBlock),
}

/// 列表项
pub struct ListItem {
    /// 列表项内容
    pub content: Vec<Block>,
    /// 任务列表的勾选状态
    pub checked: Option<bool>,
}

/// 图片来源
pub enum ImageSource {
    /// 本地文件路径
    Path(PathBuf),
    /// 网络链接
    Url(String),
    /// 内嵌数据
    Data(Vec<u8>),
}

/// 自定义块（插件扩展点）
pub struct CustomBlock {
    /// 插件 ID
    pub plugin_id: PluginId,
    /// 块类型标识
    pub block_type: String,
    /// 块数据（JSON 格式）
    pub data: serde_json::Value,
}
```

### 4.3 行内内容（InlineContent）

#### 4.3.1 行内内容结构

```rust
/// 行内内容
#[derive(Clone, Debug)]
pub struct InlineContent {
    /// 文本片段序列
    pub spans: Vec<Span>,
}

impl InlineContent {
    /// 创建空内容
    pub fn empty() -> Self {
        Self { spans: vec![] }
    }
    
    /// 从纯文本创建
    pub fn text(s: impl Into<String>) -> Self {
        Self { spans: vec![Span::Text(s.into())] }
    }
    
    /// 获取纯文本内容
    pub fn as_plain_text(&self) -> String {
        self.spans.iter().map(|s| s.as_str()).collect()
    }
}
```

#### 4.3.2 Span 类型

```rust
/// 文本片段
#[derive(Clone, Debug)]
pub enum Span {
    /// 纯文本
    Text(String),
    
    /// 强调（斜体）
    Emphasis(Box<Span>),
    
    /// 加粗
    Strong(Box<Span>),
    
    /// 删除线
    Strikethrough(Box<Span>),
    
    /// 行内代码
    Code(String),
    
    /// 超链接
    Hyperlink {
        /// 显示文本
        text: String,
        /// 目标 URL
        url: String,
        /// 标题（悬停提示）
        title: Option<String>,
    },
    
    /// 图片（行内）
    Image {
        /// 替代文本
        alt: String,
        /// 图片来源
        source: ImageSource,
    },
    
    /// 软换行
    SoftBreak,
    
    /// 硬换行
    HardBreak,
    
    /// 附件引用（行内显示）
    AttachmentRef {
        /// 显示文本
        text: String,
        /// 附件
        attachment: Attachment,
    },
    
    /// 自定义行内元素（插件扩展）
    Custom(CustomSpan),
}

impl Span {
    /// 获取纯文本内容
    pub fn as_str(&self) -> String {
        match self {
            Span::Text(s) => s.clone(),
            Span::Emphasis(inner) => inner.as_str(),
            Span::Strong(inner) => inner.as_str(),
            Span::Strikethrough(inner) => inner.as_str(),
            Span::Code(s) => s.clone(),
            Span::Hyperlink { text, .. } => text.clone(),
            Span::Image { alt, .. } => alt.clone(),
            Span::SoftBreak => " ".to_string(),
            Span::HardBreak => "\n".to_string(),
            Span::AttachmentRef { text, .. } => text.clone(),
            Span::Custom(custom) => format!("[{}]", custom.span_type),
        }
    }
}

/// 自定义行内元素（插件扩展点）
#[derive(Clone, Debug)]
pub struct CustomSpan {
    /// 插件 ID
    pub plugin_id: PluginId,
    /// 元素类型标识
    pub span_type: String,
    /// 元素数据（JSON 格式）
    pub data: serde_json::Value,
}
```

### 4.4 位置系统

```rust
pub struct Position {
    pub block_index: usize,
    pub char_offset: usize,
    pub sub_document: Option<SubDocumentId>,
}

pub struct DocumentRange {
    pub start: Position,
    pub end: Position,
}

pub struct PositionContext<'a> {
    pub document: &'a Document,
    pub sub_documents: HashMap<SubDocumentId, &'a SubDocument>,
}

impl<'a> PositionContext<'a> {
    pub fn to_local(&self, pos: &Position) -> Option<LocalPosition>;
    pub fn to_global(&self, sub_doc: SubDocumentId, local: LocalPosition) -> Position;
    pub fn text_at(&self, pos: &Position) -> Option<&str>;
}
```

### 4.5 并发设计

```rust
pub struct DocumentBuilder {
    sub_builders: Vec<SubDocumentBuilder>,
}

pub struct BuildResult {
    pub document: Document,
    pub errors: Vec<ParseError>,
    pub warnings: Vec<ParseWarning>,
}

impl DocumentBuilder {
    pub fn build_parallel(self, cancel_token: &CancellationToken) -> BuildResult {
        let results: Vec<_> = self.sub_builders
            .into_par_iter()
            .map(|builder| builder.build(cancel_token))
            .collect();
        self.merge(results)
    }
    
    pub fn update_document(&self, doc: &mut Document, changes: &[Change]) -> Result<(), UpdateError>;
}

pub type SharedDocument = Arc<Document>;
```

---

## 5. 插件接口

### 5.1 文件处理器（FileHandler）

```rust
pub trait FileHandler: Send + Sync {
    fn extensions(&self) -> &[&str];
    fn mime_types(&self) -> &[&str];
    fn can_open(&self, path: &Path) -> bool;
    fn priority(&self) -> i32 { 0 }
}
```

### 5.2 文档解析器（DocumentParser）

```rust
pub trait DocumentParser: Send + Sync {
    fn parse(&self, source: &Source, ctx: &ParseContext) -> Result<Document, ParseError>;
    fn supported_sources(&self) -> &[SourceType];
    fn supports_incremental(&self) -> bool { false }
    fn update(&self, doc: &mut Document, changes: &[Change]) -> Result<(), ParseError> {
        Err(ParseError::NotSupported)
    }
}

pub struct ParseContext<'a> {
    pub settings: &'a Settings,
    pub resource_resolver: &'a dyn ResourceResolver,
    pub progress_reporter: &'a dyn ProgressReporter,
    pub cancel_token: &'a CancellationToken,
}
```

### 5.3 资源渲染器（ResourceRenderer）

```rust
pub trait ResourceRenderer: Send + Sync {
    fn supported_types(&self) -> &[&str];
    fn render(&self, data: &[u8], ctx: &RenderContext) -> Result<RenderOutput, RenderError>;
    fn supports_async(&self) -> bool { false }
    fn render_async(&self, data: &[u8]) -> RenderFuture {
        // 默认实现转为同步
    }
}

pub struct RenderOutput {
    pub size: Size,
    pub texture: Option<TextureHandle>,
    pub vector: Option<VectorGraphic>,
}
```

### 5.4 面板提供者（PanelProvider）

```rust
pub trait PanelProvider: Send + Sync {
    fn panel_id(&self) -> &str;
    fn title(&self) -> &str;
    fn default_position(&self) -> PanelPosition;
    fn closable(&self) -> bool { true }
    fn render(&mut self, ui: &mut Ui, ctx: &PanelContext);
    fn on_resize(&mut self, size: Vec2) {}
    fn on_visibility_change(&mut self, visible: bool) {}
}

pub enum PanelPosition {
    Left,
    Right,
    Bottom,
    Floating,
}

pub struct PanelContext<'a> {
    pub document: Option<&'a Document>,
    pub selection: Option<&'a Selection>,
    pub theme: &'a Theme,
}
```

### 5.5 导航提供者（NavigationProvider）

```rust
pub trait NavigationProvider: Send + Sync {
    fn generate_outline(&self, doc: &Document) -> Vec<OutlineItem>;
    fn resolve_position(&self, doc: &Document, pos: &Position) -> Option<NavigationTarget>;
    fn calculate_scroll_offset(&self, doc: &Document, target: &NavigationTarget) -> f32;
}

pub struct NavigationTarget {
    pub position: Position,
    pub highlight: bool,
    pub smooth_scroll: bool,
}
```

### 5.6 事件处理器（EventHandler）

```rust
pub trait EventHandler: Send + Sync {
    fn interested_events(&self) -> &[EventType];
    fn handle_event(&mut self, event: &Event, ctx: &mut EventContext) -> EventResult;
}

pub struct EventContext<'a> {
    pub document: Option<&'a mut Document>,
    pub selection: Option<&'a mut Selection>,
    pub api: &'a mut PluginApi,
}

pub enum EventResult {
    Handled,
    Continue,
    Ignored,
}

pub enum EventType {
    DocumentOpened,
    DocumentClosed,
    DocumentChanged,
    SelectionChanged,
    ThemeChanged,
    SettingsChanged,
    LayoutStrategyChanged,
    Custom(String),
}

pub enum Event {
    DocumentOpened { path: PathBuf, doc_id: DocumentId },
    DocumentClosed { doc_id: DocumentId },
    DocumentChanged { doc_id: DocumentId, changes: Vec<Change> },
    SelectionChanged { doc_id: DocumentId, range: Option<DocumentRange> },
    ThemeChanged { theme_id: ThemeId },
    SettingsChanged { plugin_id: Option<PluginId> },
    LayoutStrategyChanged { strategy_id: StrategyId },
    Custom { name: String, data: serde_json::Value },
}
```

### 5.7 链接处理器（LinkHandler）

```rust
pub trait LinkHandler: Send + Sync {
    fn schemes(&self) -> &[&str];
    fn can_handle(&self, url: &str) -> bool;
    fn resolve(&self, url: &str, ctx: &LinkContext) -> LinkResolution;
    fn handle_click(&self, resolution: &LinkResolution, ctx: &mut LinkContext) -> LinkAction;
}

pub struct LinkContext<'a> {
    pub current_document: Option<&'a Document>,
    pub open_documents: &'a [DocumentId],
    pub app_control: &'a dyn AppControl,
}

pub enum LinkResolution {
    Internal { doc_id: DocumentId, position: Position },
    External { url: String },
    Attachment { path: PathBuf },
    Unresolved,
}

pub enum LinkAction {
    NavigateTo(Position),
    OpenNewWindow(PathBuf),
    OpenExternally(PathBuf),
    NoOp,
}
```

### 5.8 文件监视器（FileWatcher）

```rust
pub trait FileWatcher: Send + Sync {
    fn watch(&mut self, path: &Path) -> Result<WatchHandle, WatchError>;
    fn unwatch(&mut self, handle: WatchHandle);
    fn check_changes(&self) -> Vec<FileChange>;
}

pub struct WatchHandle(u64);

pub struct FileChange {
    pub path: PathBuf,
    pub change_type: ChangeType,
    pub timestamp: SystemTime,
}

pub enum ChangeType {
    Created,
    Modified,
    Deleted,
    Renamed(PathBuf),
}
```

### 5.9 CLI 扩展（CliExtension）

```rust
pub trait CliExtension: Send + Sync {
    fn register_args(&self, app: &mut Command) -> &mut Command;
    fn handle_args(&self, matches: &ArgMatches, ctx: &mut CliContext) -> CliResult;
}

pub struct CliContext<'a> {
    pub app_control: &'a dyn AppControl,
    pub plugin_api: &'a mut PluginApi,
}

pub enum CliResult {
    Continue,
    Exit { code: i32 },
    Handled,
}
```

### 5.10 布局策略（LayoutStrategy）

```rust
pub trait LayoutStrategy: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn calculate_visible_range(&self, doc: &Document, viewport: &Viewport) -> Range<usize>;
    fn position_to_offset(&self, pos: Pos2, doc: &Document) -> Option<Position>;
    fn offset_to_position(&self, offset: Position, doc: &Document) -> Pos2;
    fn navigate(&self, action: NavigationAction, ctx: &LayoutContext) -> ViewportChange;
    fn render(&self, doc: &Document, viewport: &Viewport, canvas: &mut Canvas, theme: &Theme);
    fn on_viewport_change(&mut self, viewport: &Viewport);
}
```

---

## 6. 内置插件

### 6.1 Markdown 插件

**实现接口**：`FileHandler`, `DocumentParser`, `NavigationProvider`

**功能**：
- 解析 `.md` 文件为文档模型
- 支持 CommonMark + GFM 扩展
- 代码语法高亮（通过 syntect）
- YAML Front Matter 解析
- 自动生成文档大纲
- 脚注/尾注渲染
- 中文排版优化

### 6.2 图片格式插件

**实现接口**：`ResourceRenderer`

**支持格式**：PNG, JPEG, GIF, WebP, SVG

### 6.3 大纲插件

**实现接口**：`PanelProvider`, `EventHandler`

**功能**：
- 显示文档结构树
- 点击跳转（适配当前布局策略）
- 当前位置高亮
- 折叠/展开

### 6.4 搜索插件

**实现接口**：`PanelProvider`, `EventHandler`

**功能**：
- 搜索界面
- 结果列表
- 高亮导航
- 格式过滤

### 6.5 文件夹浏览插件

**实现接口**：`FileHandler`, `DocumentParser`, `PanelProvider`, `FileWatcher`

**功能**：
- 文件树浏览
- 多选/排序
- 文件拼接
- 混合格式支持
- 文件变更监控

### 6.6 批注插件

**实现接口**：`PanelProvider`, `EventHandler`, `CliExtension`

**功能**：
- 文本/元素选择
- 批注创建/编辑/删除
- 批注栏显示
- 双向跳转
- 自动保存 `.pajo` 文件
- **审阅模式**：`--review` 参数支持

**审阅模式实现**：
```rust
impl CliExtension for AnnotationPlugin {
    fn register_args(&self, app: &mut Command) -> &mut Command {
        app.arg(Arg::new("review").long("review"))
    }
    
    fn handle_args(&self, matches: &ArgMatches, ctx: &mut CliContext) -> CliResult {
        if matches.get_flag("review") {
            self.enter_review_mode(ctx.app_control);
        }
        CliResult::Continue
    }
}

impl AnnotationPlugin {
    fn enter_review_mode(&self, app_control: &dyn AppControl) {
        // 显示审阅 UI
        // 用户点击"通过/反馈"后：
        let xml = self.build_review_xml(approved);
        app_control.exit_with_output(&xml);
    }
}
```

### 6.7 翻页布局插件

**实现接口**：`LayoutStrategy`, `EventHandler`

**功能**：
- 提供翻页布局策略
- 支持单栏/双栏自动切换
- 键盘左右键翻页
- 激活时覆盖用户布局设置

**实现**：
```rust
pub struct PaginationLayout {
    current_page: usize,
    pages: Vec<Page>,
    column_mode: ColumnMode,
}

impl LayoutStrategy for PaginationLayout {
    fn id(&self) -> &str { "pagination" }
    fn name(&self) -> &str { "翻页布局" }
    
    fn render(&self, doc: &Document, viewport: &Viewport, canvas: &mut Canvas, theme: &Theme) {
        // 计算页面分割
        self.calculate_pages(doc, viewport);
        
        // 根据窗口宽度决定单栏/双栏
        let columns = if viewport.width > 1200.0 {
            self.render_double_column(canvas)
        } else {
            self.render_single_column(canvas)
        };
    }
    
    fn navigate(&self, action: NavigationAction, ctx: &LayoutContext) -> ViewportChange {
        match action {
            NavigationAction::PageUp => {
                self.current_page = self.current_page.saturating_sub(1);
                ViewportChange { /* ... */ }
            }
            NavigationAction::PageDown => {
                self.current_page = (self.current_page + 1).min(self.pages.len() - 1);
                ViewportChange { /* ... */ }
            }
            _ => ViewportChange::default(),
        }
    }
}

impl Plugin for PaginationPlugin {
    fn activate(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        // 注册布局策略
        api.register_layout_strategy(
            "pagination".into(),
            Box::new(PaginationLayout::new())
        );
        
        // 切换到翻页布局
        api.layout.set_active_strategy("pagination");
        
        Ok(())
    }
    
    fn deactivate(&mut self) {
        // 恢复滚动布局
        api.layout.set_active_strategy("scroll");
    }
}
```

---

## 7. 数据流

### 7.1 文件打开流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心
    participant PluginSys as 插件系统
    participant MDPlugin as Markdown插件
    participant LayoutMgr as 布局管理器
    
    User->>Core: 选择文件
    Core->>PluginSys: 查询 FileHandler
    PluginSys->>MDPlugin: 匹配 .md 扩展名
    MDPlugin-->>PluginSys: 返回处理器
    PluginSys-->>Core: 返回解析器
    Core->>MDPlugin: 调用 parse()
    MDPlugin-->>Core: 返回 Document
    Core->>LayoutMgr: 获取当前布局策略
    LayoutMgr-->>Core: 返回策略
    Core->>LayoutMgr: render(doc)
    LayoutMgr-->>User: 显示界面
```

### 7.2 布局切换流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心
    participant LayoutMgr as 布局管理器
    participant PGPlugin as 翻页插件
    
    alt 用户启用翻页插件
        User->>Core: 启用翻页插件
        Core->>PGPlugin: activate()
        PGPlugin->>Core: register_layout_strategy()
        PGPlugin->>Core: set_active_strategy("pagination")
        Core->>LayoutMgr: 切换策略
        LayoutMgr-->>User: 界面变为翻页模式
    else 用户禁用翻页插件
        User->>Core: 禁用翻页插件
        Core->>PGPlugin: deactivate()
        PGPlugin->>Core: set_active_strategy("scroll")
        Core->>LayoutMgr: 切换策略
        LayoutMgr-->>User: 界面恢复滚动模式
    end
```

### 7.3 翻页布局渲染流程

```mermaid
flowchart TD
    A[开始渲染] --> B{窗口宽度 >= 1200?}
    B -->|是| C[双栏布局]
    B -->|否| D[单栏布局]
    C --> E[计算左右两栏内容]
    D --> F[计算单栏内容]
    E --> G[渲染页面]
    F --> G
    G --> H[显示页面]
```

### 7.4 批注流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心
    participant EventDisp as 事件分发器
    participant AnnPlugin as 批注插件
    participant DecorSys as 装饰系统
    participant Discovery as 资源发现
    
    User->>Core: 选择文本
    Core->>EventDisp: 发布 SelectionChanged
    EventDisp->>AnnPlugin: 路由事件
    AnnPlugin->>AnnPlugin: 创建批注
    AnnPlugin->>DecorSys: 申请高亮装饰
    DecorSys-->>Core: 渲染高亮
    
    User->>AnnPlugin: 保存批注
    AnnPlugin->>Discovery: 定位存储路径
    Discovery-->>AnnPlugin: 返回 .pajo 路径
    AnnPlugin->>AnnPlugin: 写入文件
```

### 7.5 审阅模式流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant CLI as 命令行
    participant Core as 核心
    participant AnnPlugin as 批注插件
    participant UI as 界面
    
    User->>CLI: pajo doc.md --review
    CLI->>Core: 解析参数
    Core->>AnnPlugin: 调用 handle_args
    AnnPlugin-->>Core: 激活审阅模式
    Core->>UI: 显示审阅界面
    
    User->>UI: 添加批注
    User->>UI: 点击"通过"
    
    UI->>AnnPlugin: 提交审阅
    AnnPlugin->>AnnPlugin: 构建 XML
    AnnPlugin->>Core: 调用 exit_with_output
    Core-->>CLI: 输出 XML
    CLI-->>User: 显示结果
```

---

## 8. 插件间通信

### 8.1 事件系统

```rust
// 插件 A 发布事件
api.events.publish(Event::DocumentOpened {
    path: path.clone(),
    doc_id: doc.id,
});

// 插件 B 订阅事件
api.events.subscribe(EventType::DocumentOpened, |event| {
    if let Event::DocumentOpened { path, doc_id } = event {
        // 处理文档打开事件
    }
});
```

### 8.2 能力查询

```rust
// 查询所有导航提供者
let nav_providers = api.capabilities.query::<dyn NavigationProvider>();

// 查询特定文件处理器
let handler = api.capabilities.find_file_handler(".md");
```

### 8.3 布局控制

```rust
// 插件控制布局
pub struct LayoutControl {
    /// 设置活动布局策略
    pub fn set_active_strategy(&self, id: &str) -> Result<(), LayoutError>;
    
    /// 获取当前策略
    pub fn current_strategy(&self) -> StrategyId;
    
    /// 监听布局变化
    pub fn on_strategy_changed(&self, callback: impl Fn(StrategyId)) -> Subscription;
}
```

---

## 9. 错误处理与稳定性

### 9.1 插件隔离

```rust
pub struct PluginSandbox {
    plugin: Box<dyn Plugin>,
    panic_recovery: PanicRecovery,
}

impl PluginSandbox {
    pub fn safe_call<F, R>(&mut self, f: F) -> Result<R, PluginError>
    where
        F: FnOnce(&mut dyn Plugin) -> R,
    {
        match catch_unwind(AssertUnwindSafe(|| f(&mut *self.plugin))) {
            Ok(result) => Ok(result),
            Err(_) => {
                self.handle_panic();
                Err(PluginError::Panic)
            }
        }
    }
    
    fn handle_panic(&mut self) {
        log::error!("Plugin panicked: {}", self.plugin.metadata().id);
        self.panic_recovery.disable_plugin();
    }
}
```

### 9.2 降级策略

| 故障场景 | 降级策略 |
|---------|---------|
| 插件崩溃 | 禁用插件，提示用户，核心继续运行 |
| 布局策略崩溃 | 回退到滚动布局 |
| 解析失败 | 显示原始文本，记录错误 |
| 渲染失败 | 跳过该元素，继续渲染 |
| 搜索索引损坏 | 重建索引 |
| 设置损坏 | 恢复默认值 |

---

## 10. 性能策略

### 10.1 渲染优化

| 策略 | 实现 |
|------|------|
| 虚拟滚动 | 只渲染可见区域 |
| 增量布局 | 缓存未变化部分 |
| 纹理缓存 | GPU 纹理缓存 |
| 延迟重绘 | 控制重绘频率 |
| 文本布局缓存 | Galley 缓存 |

### 10.2 解析优化

| 策略 | 实现 |
|------|------|
| 并行解析 | rayon 并行处理 |
| 增量更新 | 只重新解析变化部分 |
| 取消支持 | CancellationToken |
| 进度报告 | ProgressReporter |

### 10.3 内存优化

| 策略 | 实现 |
|------|------|
| 写时复制 | Arc 共享 |
| 资源释放 | 关闭文档时释放 |
| 纹理管理 | LRU 缓存 |

---

## 11. 技术栈

| 类别 | 技术 | 用途 |
|------|------|------|
| 语言 | Rust 1.75+ | 主开发语言 |
| UI 框架 | egui/eframe | 即时模式 GUI |
| 插件运行时 | wasmtime | WASM 插件执行 |
| Markdown 解析 | pulldown-cmark | CommonMark + GFM |
| 语法高亮 | syntect | 代码块着色 |
| 序列化 | serde + serde_json | 配置和数据持久化 |
| 并发 | rayon | 并行迭代 |
| 错误处理 | thiserror | 自定义错误类型 |
| 日志 | tracing | 结构化日志 |
| 文件监视 | notify | 文件系统变更检测 |
| 命令行 | clap | CLI 参数解析 |

---

## 12. 演进路线

### 阶段一：核心与内置插件（MVP）
- 实现核心层所有基础设施
- 完成 7 个内置插件
- 支持 Markdown 阅读、大纲、搜索、批注、审阅模式

### 阶段二：插件生态
- 开放插件接口给第三方
- 提供插件开发 SDK
- 插件市场（可选）

### 阶段三：格式扩展
- PDF 插件
- DOCX 插件
- 更多图片格式

### 阶段四：高级功能
- 同步插件
- 导出插件
- 协作功能（可选）

---

*文档版本：1.0*  
*创建日期：2026-04-17*  
*架构状态：设计中*

---

## 13. 渲染系统

### 13.1 设计理念

**内置渲染器不可覆盖**：标题、段落、代码块等内置块类型的渲染器是固定的，插件不能覆盖。这保证了核心行为的稳定性。

**插件自定义块**：插件可以定义自己的块类型（BlockKind::Custom），并注册对应的渲染器。插件完全控制自定义块的渲染逻辑。

### 13.2 渲染器接口

```rust
use egui::Ui;

/// 块渲染器 trait
/// 
/// 插件实现此接口来渲染自定义块。
/// 注意：内置块类型（Heading、Paragraph 等）使用内置渲染器，不可覆盖。
pub trait BlockRenderer: Send + Sync {
    /// 渲染块
    fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult;
    
    /// 是否支持渲染指定块
    fn supports(&self, block: &Block) -> bool;
    
    /// 渲染器优先级（数值越大优先级越高）
    fn priority(&self) -> i32 {
        0
    }
}

/// 渲染结果
#[derive(Debug)]
pub enum RenderResult {
    /// 渲染成功完成
    Ok,
    /// 渲染成功，继续处理子元素
    Continue,
    /// 使用默认渲染器
    UseDefault,
    /// 渲染失败
    Error(String),
}
```

### 13.3 渲染上下文

```rust
/// 渲染上下文
pub struct RenderContext<'a> {
    /// egui UI 上下文
    pub ui: &'a mut Ui,
    /// 当前主题
    pub theme: &'a Theme,
    /// 文档引用
    pub document: &'a Document,
    /// 当前块 ID
    pub current_block_id: BlockId,
    /// 事件分发器
    pub events: &'a mut EventDispatcher,
    /// 渲染器注册表
    pub renderers: &'a RendererRegistry,
}

impl<'a> RenderContext<'a> {
    /// 发送用户事件
    pub fn emit(&mut self, event: UserEvent) {
        self.events.dispatch(event);
    }
}
```

### 13.4 渲染器注册表

```rust
use std::collections::HashMap;

/// 渲染器注册表
pub struct RendererRegistry {
    /// 自定义块渲染器：block_type -> 渲染器列表
    custom_renderers: HashMap<String, Vec<Box<dyn BlockRenderer>>>,
    /// 内置渲染器
    builtin: BuiltinRenderers,
}

impl RendererRegistry {
    /// 注册自定义块渲染器（只允许自定义类型）
    pub fn register(&mut self, block_type: &str, renderer: Box<dyn BlockRenderer>) -> Result<(), RegisterError> {
        // 检查是否为内置类型
        if BUILTIN_BLOCK_TYPES.contains(&block_type) {
            return Err(RegisterError::CannotOverrideBuiltin(block_type.to_string()));
        }
        
        let renderers = self.custom_renderers
            .entry(block_type.to_string())
            .or_insert_with(Vec::new);
        renderers.push(renderer);
        renderers.sort_by(|a, b| b.priority().cmp(&a.priority()));
        Ok(())
    }
    
    /// 渲染块
    pub fn render(&self, block: &Block, ctx: &mut RenderContext) -> RenderResult {
        match &block.kind {
            BlockKind::Custom(custom) => {
                // 查找自定义渲染器
                if let Some(renderers) = self.custom_renderers.get(&custom.block_type) {
                    for renderer in renderers {
                        if renderer.supports(block) {
                            let result = renderer.render(block, ctx);
                            if !matches!(result, RenderResult::UseDefault) {
                                return result;
                            }
                        }
                    }
                }
                // 使用默认占位渲染器
                RenderResult::Ok
            }
            _ => {
                // 使用内置渲染器
                self.builtin.render(block, ctx)
            }
        }
    }
}

/// 内置块类型列表
const BUILTIN_BLOCK_TYPES: &[&str] = &[
    "heading", "paragraph", "code", "quote", "list_item",
    "image", "table", "divider", "collapsible", "attachment"
];
```

---

## 14. 事件系统

### 14.1 用户交互事件

```rust
/// 用户交互事件
#[derive(Clone, Debug)]
pub enum UserEvent {
    /// 块被点击
    BlockClick { block_id: BlockId },
    /// 文本被选择
    TextSelect { selection: TextSelection },
    /// 折叠状态变化
    CollapseToggle { block_id: BlockId, is_open: bool },
    /// 链接被点击
    LinkClick { url: String },
    /// 附件被触发
    AttachmentTrigger { attachment: Attachment },
    /// 导航到指定位置
    NavigateTo { position: Position },
}

/// 文本选择范围
#[derive(Clone, Debug)]
pub struct TextSelection {
    pub start: InlinePosition,
    pub end: InlinePosition,
    pub selected_text: String,
}

/// 行内位置
#[derive(Clone, Debug)]
pub struct InlinePosition {
    pub block_id: BlockId,
    pub span_index: usize,
    pub char_offset: usize,
}
```

### 14.2 事件处理器

```rust
/// 事件处理器 trait
pub trait EventHandler: Send + Sync {
    /// 处理事件
    fn handle(&mut self, event: &UserEvent, ctx: &EventContext);
    
    /// 感兴趣的事件类型
    fn interested_events(&self) -> Vec<EventType> {
        vec![EventType::All]
    }
}

/// 事件类型
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EventType {
    All,
    BlockClick,
    TextSelect,
    CollapseToggle,
    LinkClick,
    AttachmentTrigger,
    Navigate,
}

/// 事件上下文
pub struct EventContext<'a> {
    pub document: &'a Document,
    pub theme: &'a Theme,
    pub app_control: &'a dyn AppControl,
}
```

### 14.3 事件分发器

```rust
use std::collections::HashMap;

/// 事件分发器
pub struct EventDispatcher {
    handlers: HashMap<EventType, Vec<(PluginId, Box<dyn EventHandler>)>>,
    queue: Vec<UserEvent>,
    dispatching: bool,
}

impl EventDispatcher {
    /// 订阅事件
    pub fn subscribe(&mut self, event_type: EventType, plugin_id: PluginId, handler: Box<dyn EventHandler>) {
        let handlers = self.handlers.entry(event_type).or_insert_with(Vec::new);
        handlers.push((plugin_id, handler));
    }
    
    /// 取消订阅
    pub fn unsubscribe(&mut self, plugin_id: &PluginId) {
        for handlers in self.handlers.values_mut() {
            handlers.retain(|(id, _)| id != plugin_id);
        }
    }
    
    /// 分发事件
    pub fn dispatch(&mut self, event: UserEvent) {
        if self.dispatching {
            self.queue.push(event);
            return;
        }
        
        self.dispatching = true;
        self.dispatch_internal(&event);
        self.dispatching = false;
        
        while let Some(queued) = self.queue.pop() {
            self.dispatch_internal(&queued);
        }
    }
    
    fn dispatch_internal(&mut self, event: &UserEvent) {
        let event_type = event.event_type();
        
        if let Some(handlers) = self.handlers.get(&event_type) {
            for (_, handler) in handlers {
                // handler.handle(event, ctx);
            }
        }
        
        if let Some(handlers) = self.handlers.get(&EventType::All) {
            for (_, handler) in handlers {
                // handler.handle(event, ctx);
            }
        }
    }
}
```

---

## 15. 资源处理系统

### 15.1 资源处理器接口

```rust
/// 资源处理器 trait
/// 
/// 插件实现此接口来处理特定类型的资源（如图片格式）。
pub trait ResourceHandler: Send + Sync {
    /// 支持的 MIME 类型
    fn mime_types(&self) -> &[&str];
    
    /// 支持的文件扩展名
    fn extensions(&self) -> &[&str];
    
    /// 加载资源
    fn load(&self, source: &ImageSource) -> Result<TextureHandle, ResourceError>;
    
    /// 是否支持异步加载
    fn supports_async(&self) -> bool { false }
}
```

### 15.2 资源处理器注册表

```rust
/// 资源处理器注册表
pub struct ResourceHandlerRegistry {
    /// MIME 类型 -> 处理器
    by_mime: HashMap<String, Box<dyn ResourceHandler>>,
    /// 扩展名 -> 处理器
    by_ext: HashMap<String, Box<dyn ResourceHandler>>,
}

impl ResourceHandlerRegistry {
    /// 注册资源处理器
    pub fn register(&mut self, handler: Box<dyn ResourceHandler>) {
        for mime in handler.mime_types() {
            self.by_mime.insert(mime.to_string(), handler.clone());
        }
        for ext in handler.extensions() {
            self.by_ext.insert(ext.to_string(), handler.clone());
        }
    }
    
    /// 根据路径查找处理器
    pub fn find_by_path(&self, path: &Path) -> Option<&dyn ResourceHandler> {
        path.extension()
            .and_then(|e| self.by_ext.get(&e.to_string_lossy().to_lowercase()))
            .map(|h| h.as_ref())
    }
    
    /// 加载资源
    pub fn load(&self, source: &ImageSource) -> Result<TextureHandle, ResourceError> {
        let handler = match source {
            ImageSource::Path(path) => self.find_by_path(path),
            ImageSource::Url(_) => None, // TODO: URL 处理
            ImageSource::Data(_) => None, // TODO: 数据处理
        };
        
        handler.ok_or(ResourceError::NoHandler)?.load(source)
    }
}
```

---

## 16. 插件协作机制

### 16.1 核心协调角色

核心系统是唯一的协调者，所有插件只与核心交互：

```mermaid
flowchart LR
    subgraph Core["核心系统"]
        PS["插件系统"]
        PR["解析器注册表"]
        RR["渲染器注册表"]
        RH["资源处理器注册表"]
        ED["事件分发器"]
    end
    
    subgraph Plugins["插件"]
        P1["插件A"]
        P2["插件B"]
        P3["插件C"]
    end
    
    P1 <-->|"只与核心交互"| Core
    P2 <-->|"只与核心交互"| Core
    P3 <-->|"只与核心交互"| Core
    
    P1 -.-x|"不能直接调用"| P2
```

### 16.2 多文件拼接场景

文件夹浏览插件将文件夹包装为 Document，通过核心调用其他插件解析子文件：

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心系统
    participant FB as 文件夹浏览插件
    participant MD as Markdown插件
    
    User->>Core: 打开文件夹 notes/
    Core->>FB: parse(notes/)
    
    FB->>Core: 请求解析 intro.md
    Core->>MD: parse(intro.md)
    MD-->>Core: Vec<Block> + SourceInfo
    Core-->>FB: Vec<Block> + SourceInfo
    
    FB->>Core: 请求解析 main.md
    Core->>MD: parse(main.md)
    MD-->>Core: Vec<Block> + SourceInfo
    Core-->>FB: Vec<Block> + SourceInfo
    
    FB-->>Core: Document { source: Composite, blocks }
    Core->>Core: 设置当前 Document
```

### 16.3 来源追踪

每个 Block 都携带来源信息，支持批注追踪：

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

---

## 17. 依赖清单

```toml
[dependencies]
# UUID 生成
uuid = { version = "1.0", features = ["v4", "serde"] }

# JSON 序列化
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# 时间处理
chrono = { version = "0.4", features = ["serde"] }

# 打开文件/URL
open = "5.0"

# 并行处理
rayon = "1.8"

# GUI 框架
eframe = "0.27"
egui = "0.27"
```

---

*文档版本：2.0*  
*更新日期：2026-04-18*  
*架构状态：设计中*
