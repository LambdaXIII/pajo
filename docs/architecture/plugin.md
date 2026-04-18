# 插件系统

本文档详细描述 Pajo 的插件接口设计。

---

## 插件接口概览

```mermaid
flowchart TB
    subgraph Interfaces["插件接口"]
        P["Parser<br/>文件解析"]
        BR["BlockRenderer<br/>块渲染"]
        RH["ResourceHandler<br/>资源处理"]
        EH["EventHandler<br/>事件处理"]
    end
    
    subgraph Core["核心系统"]
        PR["解析器注册表"]
        RR["渲染器注册表"]
        RHR["资源处理器注册表"]
        ED["事件分发器"]
    end
    
    P --> PR
    BR --> RR
    RH --> RHR
    EH --> ED
```

---

## Parser / 解析器

### 接口定义

```rust
/// 解析器 trait
/// 
/// 插件实现此接口来解析特定格式的文件。
pub trait Parser: Send + Sync {
    /// 支持的文件扩展名
    fn extensions(&self) -> &[&str];
    
    /// 解析文件
    /// 
    /// # 参数
    /// - `path`: 文件路径
    /// - `ctx`: 解析上下文
    /// 
    /// # 返回
    /// 解析后的 Block 序列
    fn parse(&self, path: &Path, ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError>;
}
```

### ParseContext

```rust
/// 解析上下文
pub struct ParseContext<'a> {
    /// 当前文件路径
    pub current_file: &'a Path,
    /// 基础目录
    pub base_dir: &'a Path,
    /// 解析子文件的回调
    resolve_sub_file: &'a mut dyn FnMut(&Path) -> Result<Vec<Block>, ParseError>,
}

impl<'a> ParseContext<'a> {
    /// 解析子文件
    pub fn resolve_sub_file(&mut self, path: &Path) -> Result<Vec<Block>, ParseError> {
        (self.resolve_sub_file)(path)
    }
}
```

### 示例：Markdown 解析器

```rust
struct MarkdownParser;

impl Parser for MarkdownParser {
    fn extensions(&self) -> &[&str] {
        &["md", "markdown"]
    }
    
    fn parse(&self, path: &Path, ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
        let content = std::fs::read_to_string(path)?;
        let mut blocks = Vec::new();
        
        for line in content.lines() {
            // 解析逻辑...
            if line.starts_with("#") {
                let level = line.chars().take_while(|&c| c == '#').count() as u8;
                let text = line[level as usize..].trim();
                blocks.push(Block {
                    id: BlockId::new(),
                    kind: BlockKind::Heading {
                        level,
                        content: Inline::text(text),
                    },
                    meta: BlockMeta::default(),
                    source: SourceInfo {
                        file: path.to_path_buf(),
                        line_range: 0..1, // 实际行号
                        provider: PluginId::core(),
                        parser: PluginId::new("markdown"),
                    },
                });
            }
            // ... 其他块类型
        }
        
        Ok(blocks)
    }
}
```

---

## BlockRenderer / 块渲染器

### 接口定义

```rust
/// 块渲染器 trait
/// 
/// 插件实现此接口来渲染自定义块。
/// 
/// **重要约束**：内置块类型（Heading、Paragraph 等）使用内置渲染器，不可覆盖。
/// 插件只能为 BlockKind::Custom 注册渲染器。
pub trait BlockRenderer: Send + Sync {
    /// 渲染块
    /// 
    /// # 参数
    /// - `block`: 要渲染的块
    /// - `ctx`: 渲染上下文（必须实现 RenderContext trait）
    /// 
    /// # 返回值
    /// 返回渲染结果。
    fn render<Ctx>(&self, block: &Block, ctx: &mut Ctx) -> RenderResult
    where
        Ctx: RenderContext;
    
    /// 是否支持渲染指定块
    fn supports(&self, block: &Block) -> bool;
    
    /// 渲染器优先级（数值越大优先级越高）
    fn priority(&self) -> i32 {
        0
    }
}

/// 渲染结果
pub enum RenderResult {
    /// 渲染成功
    Ok,
    /// 渲染成功，继续处理子元素
    Continue,
    /// 使用默认渲染器
    UseDefault,
    /// 渲染失败
    Error(String),
}
```

### RenderContext trait

```rust
/// 渲染上下文 trait
/// 
/// 提供渲染块所需的所有信息和操作。
/// 
/// # 设计说明
/// 这是一个抽象接口，将渲染逻辑与具体的 GUI 框架解耦。
/// 具体的实现由 pajo crate 提供，封装 egui 等框架的具体操作。
pub trait RenderContext {
    /// 获取当前主题
    fn theme(&self) -> &dyn Theme;
    
    /// 获取当前文档
    fn document(&self) -> &Document;
    
    /// 获取当前块 ID
    fn current_block_id(&self) -> &BlockId;
    
    /// 添加垂直间距
    fn add_space(&mut self, amount: f32);
    
    /// 渲染文本标签
    fn label(&mut self, text: &str);
    
    /// 获取可用宽度
    fn available_width(&self) -> f32;
    
    /// 获取可用矩形区域
    fn available_rect(&self) -> Rect;
}
```

### 注册约束

```rust
impl RendererRegistry {
    /// 注册自定义块渲染器
    pub fn register(&mut self, block_type: &str, renderer: Box<dyn BlockRenderer>) -> Result<(), RegisterError> {
        // 检查是否为内置类型
        if BUILTIN_BLOCK_TYPES.contains(&block_type) {
            return Err(RegisterError::CannotOverrideBuiltin(block_type.to_string()));
        }
        
        // 注册自定义渲染器
        self.custom_renderers
            .entry(block_type.to_string())
            .or_default()
            .push(renderer);
        Ok(())
    }
}

/// 内置块类型
const BUILTIN_BLOCK_TYPES: &[&str] = &[
    "heading", "paragraph", "code", "quote", "list_item",
    "image", "table", "divider", "collapsible", "attachment"
];
```

### 示例：YAML Front Matter 渲染器

```rust
struct YamlFrontMatterRenderer;

impl BlockRenderer for YamlFrontMatterRenderer {
    fn render<Ctx>(&self, block: &Block, ctx: &mut Ctx) -> RenderResult
    where
        Ctx: RenderContext,
    {
        if let BlockKind::Custom(custom) = &block.kind {
            if custom.block_type == "yaml_front_matter" {
                // 解析 YAML 数据
                let yaml = &custom.data;
                
                // 渲染标题
                ctx.add_space(10.0);
                ctx.label("📋 YAML Front Matter");
                ctx.add_space(5.0);
                
                // 渲染 YAML 内容
                if let Some(obj) = yaml.as_object() {
                    for (key, value) in obj {
                        ctx.label(&format!("{}: {}", key, value));
                    }
                }
                
                return RenderResult::Ok;
            }
        }
        RenderResult::UseDefault
    }
    
    fn supports(&self, block: &Block) -> bool {
        matches!(
            &block.kind,
            BlockKind::Custom(c) if c.block_type == "yaml_front_matter"
        )
    }
}
```

---

## ResourceHandler / 资源处理器

### 接口定义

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
    fn supports_async(&self) -> bool {
        false
    }
}
```

### 示例：SVG 处理器

```rust
struct SvgHandler;

impl ResourceHandler for SvgHandler {
    fn mime_types(&self) -> &[&str] {
        &["image/svg+xml"]
    }
    
    fn extensions(&self) -> &[&str] {
        &["svg"]
    }
    
    fn load(&self, source: &ImageSource) -> Result<TextureHandle, ResourceError> {
        let path = match source {
            ImageSource::Path(p) => p,
            _ => return Err(ResourceError::UnsupportedSource),
        };
        
        let svg_content = std::fs::read_to_string(path)?;
        // 解析 SVG 并渲染为纹理
        let texture = render_svg_to_texture(&svg_content)?;
        Ok(texture)
    }
}
```

---

## EventHandler / 事件处理器

### 接口定义

```rust
/// 事件处理器 trait
/// 
/// 插件实现此接口来响应用户交互事件。
pub trait EventHandler: Send + Sync {
    /// 处理事件
    fn handle(&mut self, event: &UserEvent, ctx: &EventContext);
    
    /// 感兴趣的事件类型
    fn interested_events(&self) -> Vec<EventType> {
        vec![EventType::All]
    }
}

/// 事件上下文
pub struct EventContext<'a> {
    pub document: &'a Document,
    pub theme: &'a Theme,
}
```

### 示例：批注插件

```rust
struct AnnotationPlugin {
    annotations: HashMap<BlockId, Vec<Annotation>>,
}

impl EventHandler for AnnotationPlugin {
    fn handle(&mut self, event: &UserEvent, ctx: &EventContext) {
        match event {
            UserEvent::TextSelect { selection } => {
                // 显示批注创建对话框
                self.show_annotation_dialog(selection, ctx);
            }
            UserEvent::BlockClick { block_id } => {
                // 显示该块的批注
                self.show_block_annotations(block_id, ctx);
            }
            _ => {}
        }
    }
    
    fn interested_events(&self) -> Vec<EventType> {
        vec![EventType::TextSelect, EventType::BlockClick]
    }
}
```

---

## 插件生命周期

```mermaid
flowchart LR
    A[加载插件] --> B[调用 initialize]
    B --> C{成功?}
    C -->|是| D[插件运行]
    C -->|否| E[卸载插件]
    D --> F[调用 shutdown]
    F --> E
```

```rust
impl PluginSystem {
    /// 加载插件
    pub fn load(&mut self, plugin: Box<dyn Plugin>) -> Result<(), PluginError> {
        let mut api = PluginApi::new(&mut self.registries);
        plugin.initialize(&mut api)?;
        self.plugins.push(plugin);
        Ok(())
    }
    
    /// 卸载插件
    pub fn unload(&mut self, plugin_id: &PluginId) -> Result<(), PluginError> {
        if let Some(plugin) = self.plugins.iter_mut().find(|p| p.id() == plugin_id) {
            plugin.shutdown()?;
        }
        self.plugins.retain(|p| p.id() != plugin_id);
        Ok(())
    }
}
```

---

## 相关文档

- [架构概览](overview.md)
- [核心层设计](core.md)
- [渲染系统](render.md)
- [事件系统](event.md)
- [资源处理](resource.md)
