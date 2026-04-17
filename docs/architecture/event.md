# 事件系统

本文档详细描述 Pajo 的事件系统设计。

---

## 事件分类

Pajo 区分两类事件：

| 类型 | 名称 | 说明 |
|------|------|------|
| AppEvent | 应用事件 | 应用级别的事件，如文档打开/关闭、主题变化 |
| UserEvent | 用户交互事件 | 用户交互产生的事件，如点击、选择、折叠 |

---

## AppEvent / 应用事件

```rust
/// 应用事件
pub enum AppEvent {
    /// 文档已打开
    DocumentOpened { path: PathBuf },
    /// 文档已关闭
    DocumentClosed { path: PathBuf },
    /// 主题已切换
    ThemeChanged { theme: String },
    /// 插件已加载
    PluginLoaded { plugin_id: PluginId },
    /// 插件已卸载
    PluginUnloaded { plugin_id: PluginId },
}
```

---

## UserEvent / 用户交互事件

```rust
/// 用户交互事件
pub enum UserEvent {
    // === 块级事件 ===
    /// 块被点击
    BlockClick { block_id: BlockId },
    /// 折叠状态变化
    CollapseToggle { block_id: BlockId, is_open: bool },
    
    // === 文本选择事件 ===
    /// 文本被选择
    TextSelect { selection: TextSelection },
    /// 选择被清除
    TextDeselect,
    
    // === 链接事件 ===
    /// 链接被点击
    LinkClick { url: String },
    
    // === 附件事件 ===
    /// 附件被触发
    AttachmentTrigger { attachment: Attachment },
    
    // === 导航事件 ===
    /// 导航到指定位置
    NavigateTo { block_id: BlockId },
}

/// 文本选择范围
pub struct TextSelection {
    /// 起始位置
    pub start: InlinePosition,
    /// 结束位置
    pub end: InlinePosition,
    /// 选中的文本
    pub selected_text: String,
}

/// 行内位置
pub struct InlinePosition {
    /// 所在块 ID
    pub block_id: BlockId,
    /// Span 索引
    pub span_index: usize,
    /// 字符偏移
    pub char_offset: usize,
}
```

---

## EventDispatcher / 事件分发器

```mermaid
flowchart TB
    subgraph Source["事件源"]
        UI["用户界面"]
        Plugin["插件"]
        Core["核心系统"]
    end
    
    subgraph Dispatcher["事件分发器"]
        Queue["事件队列"]
        Handlers["处理器映射"]
    end
    
    subgraph Handlers2["事件处理器"]
        H1["批注插件"]
        H2["系统处理器"]
        H3["其他插件"]
    end
    
    Source -->|"发送事件"| Queue
    Queue -->|"分发"| Handlers
    Handlers --> H1
    Handlers --> H2
    Handlers --> H3
```

```rust
/// 事件分发器
pub struct EventDispatcher {
    /// 事件处理器映射
    handlers: HashMap<EventType, Vec<(PluginId, Box<dyn EventHandler>)>>,
    /// 事件队列
    queue: Vec<UserEvent>,
    /// 是否正在分发
    dispatching: bool,
}

impl EventDispatcher {
    /// 订阅事件
    pub fn subscribe(&mut self, event_type: EventType, plugin_id: PluginId, handler: Box<dyn EventHandler>) {
        let handlers = self.handlers.entry(event_type).or_default();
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
        
        // 处理队列中的事件
        while let Some(queued) = self.queue.pop() {
            self.dispatch_internal(&queued);
        }
    }
    
    fn dispatch_internal(&mut self, event: &UserEvent) {
        let event_type = event.event_type();
        
        // 分发给特定类型处理器
        if let Some(handlers) = self.handlers.get(&event_type) {
            for (_, handler) in handlers {
                // handler.handle(event, ctx);
            }
        }
        
        // 分发给通用处理器
        if let Some(handlers) = self.handlers.get(&EventType::All) {
            for (_, handler) in handlers {
                // handler.handle(event, ctx);
            }
        }
    }
}
```

---

## EventHandler / 事件处理器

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
}
```

---

## 系统默认处理器

```rust
/// 系统默认事件处理器
pub struct SystemEventHandler;

impl EventHandler for SystemEventHandler {
    fn handle(&mut self, event: &UserEvent, _ctx: &EventContext) {
        match event {
            UserEvent::LinkClick { url } => {
                if let Err(e) = open::that(url) {
                    eprintln!("无法打开链接 {}: {}", url, e);
                }
            }
            UserEvent::AttachmentTrigger { attachment } => {
                match &attachment.kind {
                    AttachmentKind::File { path } => {
                        if let Err(e) = open::that(path) {
                            eprintln!("无法打开文件 {}: {}", path.display(), e);
                        }
                    }
                    AttachmentKind::Url { url } => {
                        if let Err(e) = open::that(url) {
                            eprintln!("无法打开链接 {}: {}", url, e);
                        }
                    }
                    AttachmentKind::Embedded { .. } => {
                        // TODO: 内嵌附件处理
                    }
                }
            }
            _ => {}
        }
    }
    
    fn interested_events(&self) -> Vec<EventType> {
        vec![EventType::LinkClick, EventType::AttachmentTrigger]
    }
}
```

---

## 事件流程示例

### 批注创建流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as 界面
    participant ED as 事件分发器
    participant AN as 批注插件
    participant Core as 核心系统
    
    User->>UI: 选中文本
    UI->>ED: TextSelect 事件
    ED->>AN: 通知订阅者
    AN->>Core: 获取 Block 信息
    Core-->>AN: Block + SourceInfo
    AN->>AN: 显示批注对话框
    User->>AN: 输入批注内容
    AN->>AN: 保存批注
```

### 链接点击流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant UI as 界面
    participant ED as 事件分发器
    participant SEH as 系统处理器
    
    User->>UI: 点击链接
    UI->>ED: LinkClick 事件
    ED->>SEH: 通知订阅者
    SEH->>SEH: 调用系统打开链接
```

---

## 相关文档

- [架构概览](overview.md)
- [插件系统](plugin.md)
- [渲染系统](render.md)
