# 插件系统

本文档描述 Pajo 的插件接口设计。

---

## 插件接口概览

```mermaid
flowchart TB
    subgraph Interfaces["插件接口"]
        Parser["Parser<br/>文件解析"]
        BR["BlockRendererFactory<br/>块渲染器工厂"]
        RH["ResourceHandler<br/>资源处理"]
        EH["EventHandler<br/>事件处理"]
        PP["PanelProvider<br/>面板提供"]
    end
    
    subgraph Core["核心系统"]
        PR["解析器注册表"]
        RR["渲染器注册表"]
        RHR["资源处理器注册表"]
        ED["事件分发器"]
        PM["面板管理器"]
    end
    
    Parser --> PR
    BR --> RR
    RH --> RHR
    EH --> ED
    PP --> PM
```

---

## Parser / 解析器

解析文件内容为 Block 序列。

### 定义

```rust
/// 解析器 trait
pub trait Parser: Send + Sync {
    /// 解析器名称
    fn name(&self) -> &str;
    
    /// 支持的文件扩展名
    fn supported_extensions(&self) -> &[&str];
    
    /// 解析文件内容
    fn parse(&self, source: &str, path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError>;
}
```

---

## BlockRendererFactory / 块渲染器工厂

创建特定类型 Block 的 Renderer。

### 定义

```rust
/// 块渲染器工厂 trait
pub trait BlockRendererFactory: Send + Sync {
    /// 支持的块类型标识符
    fn block_type_id(&self) -> &'static str;
    
    /// 优先级（数值越大优先级越高）
    fn priority(&self) -> i32;
    
    /// 创建渲染器实例
    fn create(&self, block: &dyn Block) -> Box<dyn BlockRenderer>;
}
```

### 优先级机制

- 内置渲染器优先级为 0
- 插件可以使用更高优先级覆盖内置渲染器
- 高优先级工厂优先被选择

---

## ResourceHandler / 资源处理器

处理特定类型资源。

> **设计说明**：`load()` 返回 `Vec<u8>` 而非 GUI 框架特定的类型（如 `TextureHandle`），因为 **pajo-core 不能依赖任何 GUI 框架**。`Vec<u8>` 是 GUI 无关的字节数据抽象，由上层（如 pajo-egui）负责将字节数据转换为具体的纹理或图片对象。

### 定义

```rust
/// 资源处理器 trait
pub trait ResourceHandler: Send + Sync {
    /// 支持的 MIME 类型
    fn mime_types(&self) -> &[&str];
    
    /// 支持的文件扩展名
    fn extensions(&self) -> &[&str];
    
    /// 加载资源，返回原始字节数据
    fn load(&self, source: &ImageSource) -> Result<Vec<u8>, ResourceError>;
}
```

---

## EventHandler / 事件处理器

响应用户交互事件。

### 定义

```rust
/// 事件处理器 trait
pub trait EventHandler: Send + Sync {
    /// 处理事件
    fn handle(&mut self, event: &UserEvent, ctx: &EventContext);
    
    /// 感兴趣的事件类型
    fn interested_events(&self) -> Vec<EventType>;
}
```

---

## PanelProvider / 面板提供者

提供侧边栏或底部栏面板。

### 定义

```rust
/// 面板提供者 trait
pub trait PanelProvider: Send + Sync {
    /// 面板唯一标识
    fn id(&self) -> &str;
    
    /// 面板标题
    fn title(&self) -> &str;
    
    /// 渲染面板
    fn render(&mut self, ctx: &mut dyn RenderContext);
}
```

---

## Plugin Trait

插件的主接口。

### 定义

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
    
    /// 注册渲染器工厂
    pub fn register_renderer(&mut self, factory: Box<dyn BlockRendererFactory>);
    
    /// 注册资源处理器
    pub fn register_handler(&mut self, handler: Box<dyn ResourceHandler>);
    
    /// 订阅事件
    pub fn subscribe(&mut self, event_type: EventType, handler: Box<dyn EventHandler>);
}
```

---

## 内置插件

内置插件仅记录功能，不包含实现细节：

| 插件 | 功能 | 扩展点 |
|------|------|--------|
| Markdown Parser | 解析 .md 文件为 Block 序列 | Parser |
| 内置渲染器 | 渲染 heading/paragraph/code 等 | BlockRendererFactory |
| 批注插件 | 文本选择、批注创建、批注显示 | EventHandler, PanelProvider |
| 大纲面板 | 显示文档标题结构 | PanelProvider |
| 文件浏览 | 文件夹作为 Document 展示 | Parser, BlockRendererFactory |

---

## 相关文档

- [架构概览](overview.md)
- [数据模型](model.md)
- [渲染系统](render.md)
- [核心层设计](core.md)
