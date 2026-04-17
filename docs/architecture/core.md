# 核心层设计

本文档详细描述 Pajo 核心层的设计。

---

## 核心层职责

核心层是 Pajo 的中心协调者，负责：

1. 插件生命周期管理
2. 注册表管理（解析器、渲染器、资源处理器）
3. 文档模型管理
4. 事件分发

---

## 插件系统

### 插件生命周期

```mermaid
flowchart LR
    A[加载] --> B[初始化]
    B --> C[运行]
    C --> D[卸载]
```

### 插件接口

```rust
/// 插件 trait
pub trait Plugin: Send + Sync {
    /// 插件唯一标识
    fn id(&self) -> &PluginId;
    
    /// 插件名称
    fn name(&self) -> &str;
    
    /// 插件版本
    fn version(&self) -> &str;
    
    /// 初始化
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError>;
    
    /// 卸载
    fn shutdown(&mut self) -> Result<(), PluginError>;
}
```

### 插件 API

```rust
/// 插件 API（核心提供给插件的能力）
pub struct PluginApi {
    /// 解析器注册表
    parsers: &mut ParserRegistry,
    /// 渲染器注册表
    renderers: &mut RendererRegistry,
    /// 资源处理器注册表
    handlers: &mut ResourceHandlerRegistry,
    /// 事件分发器
    events: &mut EventDispatcher,
}

impl PluginApi {
    /// 注册解析器
    pub fn register_parser(&mut self, parser: Box<dyn Parser>);
    
    /// 注册渲染器（只允许自定义类型）
    pub fn register_renderer(&mut self, block_type: &str, renderer: Box<dyn BlockRenderer>) -> Result<(), RegisterError>;
    
    /// 注册资源处理器
    pub fn register_handler(&mut self, handler: Box<dyn ResourceHandler>);
    
    /// 订阅事件
    pub fn subscribe(&mut self, event_type: EventType, handler: Box<dyn EventHandler>);
}
```

---

## 注册表机制

### 解析器注册表

```rust
/// 解析器注册表
pub struct ParserRegistry {
    /// 扩展名 -> 解析器
    by_extension: HashMap<String, Box<dyn Parser>>,
}

impl ParserRegistry {
    /// 注册解析器
    pub fn register(&mut self, parser: Box<dyn Parser>) {
        for ext in parser.extensions() {
            self.by_extension.insert(ext.to_string(), parser.clone());
        }
    }
    
    /// 根据扩展名查找解析器
    pub fn find(&self, extension: &str) -> Option<&dyn Parser> {
        self.by_extension.get(extension).map(|p| p.as_ref())
    }
    
    /// 解析文件
    pub fn parse(&self, path: &Path, ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
        let ext = path.extension()?.to_string_lossy();
        let parser = self.find(&ext)?;
        parser.parse(path, ctx)
    }
}
```

### 渲染器注册表

```rust
/// 渲染器注册表
pub struct RendererRegistry {
    /// 自定义块渲染器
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
        
        let renderers = self.custom_renderers.entry(block_type.to_string()).or_default();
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
                // 默认占位渲染
                RenderResult::Ok
            }
            _ => self.builtin.render(block, ctx),
        }
    }
}

/// 内置块类型列表
const BUILTIN_BLOCK_TYPES: &[&str] = &[
    "heading", "paragraph", "code", "quote", "list_item",
    "image", "table", "divider", "collapsible", "attachment"
];
```

### 资源处理器注册表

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
}
```

---

## 主题系统

### Theme 结构

```rust
/// 主题
pub struct Theme {
    /// 主题名称
    pub name: String,
    /// 颜色配置
    pub colors: ColorScheme,
    /// 字体配置
    pub fonts: FontScheme,
    /// 间距配置
    pub spacing: SpacingScheme,
}

/// 颜色配置
pub struct ColorScheme {
    pub background: Color32,
    pub foreground: Color32,
    pub accent: Color32,
    pub link: Color32,
    pub code_background: Color32,
    pub code_text: Color32,
    // ...
}
```

### ThemeManager

```rust
/// 主题管理器
pub struct ThemeManager {
    /// 当前主题
    current: Theme,
    /// 可用主题列表
    themes: HashMap<String, Theme>,
}

impl ThemeManager {
    /// 切换主题
    pub fn switch(&mut self, name: &str) -> Result<(), ThemeError>;
    
    /// 获取当前主题
    pub fn current(&self) -> &Theme;
    
    /// 注册主题
    pub fn register(&mut self, theme: Theme);
}
```

---

## 相关文档

- [架构概览](overview.md)
- [数据模型](model.md)
- [插件系统](plugin.md)
