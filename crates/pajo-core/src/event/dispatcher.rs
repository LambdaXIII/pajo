//! 事件分发器实现
//!
//! 本模块实现了事件系统的核心组件 EventDispatcher。
//!
//! # 设计说明
//! EventDispatcher 负责管理事件处理器、分发事件、维护事件队列。
//! 采用队列机制避免分发过程中的重入问题。

use std::collections::HashMap;

use crate::core::PluginId;

use super::context::EventContext;
use super::handler::EventHandler;
use super::types::EventType;
use super::user_event::UserEvent;

/// 事件分发器
///
/// 负责管理事件处理器、分发事件、维护事件队列。
///
/// # 设计说明
/// - 使用 HashMap 存储事件处理器映射
/// - 使用队列机制避免分发过程中的重入问题
/// - 支持订阅特定事件类型或所有事件
///
/// # 线程安全
/// EventDispatcher 本身不是线程安全的，需要在单线程中使用或通过外部同步机制保护。
///
/// # 示例
/// ```no_run
/// use pajo_core::event::{EventDispatcher, EventHandler, EventType, FnHandler};
/// use pajo_core::core::PluginId;
///
/// let mut dispatcher = EventDispatcher::new();
///
/// // 订阅事件
/// let handler = FnHandler::new(|event, ctx| {
///     println!("Event: {}", event);
/// }, vec![EventType::BlockClick]);
///
/// dispatcher.subscribe(EventType::BlockClick, PluginId::new("my-plugin"), Box::new(handler));
///
/// // 分发事件
/// // dispatcher.dispatch(&event, &ctx);
/// ```
pub struct EventDispatcher {
    /// 事件处理器映射
    ///
    /// 键为事件类型，值为处理器列表（包含插件 ID 和处理器）
    handlers: HashMap<EventType, Vec<(PluginId, Box<dyn EventHandler>)>>,

    /// 事件队列
    ///
    /// 用于存储在分发过程中产生的新事件，避免重入问题
    queue: Vec<UserEvent>,

    /// 是否正在分发
    ///
    /// 用于检测重入，如果正在分发，新事件将被加入队列
    dispatching: bool,
}

impl EventDispatcher {
    /// 创建新的事件分发器
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::EventDispatcher;
    ///
    /// let dispatcher = EventDispatcher::new();
    /// ```
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            queue: Vec::new(),
            dispatching: false,
        }
    }

    /// 订阅事件
    ///
    /// # 参数
    /// - `event_type`: 要订阅的事件类型
    /// - `plugin_id`: 订阅者的插件 ID
    /// - `handler`: 事件处理器
    ///
    /// # 设计说明
    /// 同一插件可以订阅多个事件类型，每个事件类型可以有多个订阅者。
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::event::{EventDispatcher, EventType, FnHandler};
    /// use pajo_core::core::PluginId;
    ///
    /// let mut dispatcher = EventDispatcher::new();
    /// let handler = FnHandler::new(|event, ctx| {}, vec![EventType::BlockClick]);
    /// dispatcher.subscribe(EventType::BlockClick, PluginId::new("my-plugin"), Box::new(handler));
    /// ```
    pub fn subscribe(
        &mut self,
        event_type: EventType,
        plugin_id: PluginId,
        handler: Box<dyn EventHandler>,
    ) {
        let handlers = self.handlers.entry(event_type).or_default();
        handlers.push((plugin_id, handler));
    }

    /// 取消订阅
    ///
    /// # 参数
    /// - `plugin_id`: 要取消订阅的插件 ID
    ///
    /// # 设计说明
    /// 移除指定插件的所有事件处理器，用于插件卸载时清理资源。
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::EventDispatcher;
    /// use pajo_core::core::PluginId;
    ///
    /// let mut dispatcher = EventDispatcher::new();
    /// let plugin_id = PluginId::new("my-plugin");
    /// dispatcher.unsubscribe(&plugin_id);
    /// ```
    pub fn unsubscribe(&mut self, plugin_id: &PluginId) {
        for handlers in self.handlers.values_mut() {
            handlers.retain(|(id, _)| id != plugin_id);
        }
    }

    /// 分发事件
    ///
    /// # 参数
    /// - `event`: 要分发的用户交互事件
    /// - `ctx`: 事件上下文
    ///
    /// # 设计说明
    /// 1. 如果正在分发，将事件加入队列
    /// 2. 否则，开始分发流程
    /// 3. 分发完成后，处理队列中的事件
    ///
    /// # 分发顺序
    /// 1. 分发给特定事件类型的处理器
    /// 2. 分发给订阅所有事件的处理器（EventType::All）
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::event::{EventDispatcher, UserEvent};
    /// use pajo_core::core::BlockId;
    /// use pajo_core::model::Document;
    ///
    /// let mut dispatcher = EventDispatcher::new();
    /// let doc = Document::welcome();
    /// let ctx = pajo_core::event::EventContext::new(&doc);
    ///
    /// let event = UserEvent::BlockClick {
    ///     block_id: BlockId::new(),
    /// };
    ///
    /// dispatcher.dispatch(&event, &ctx);
    /// ```
    pub fn dispatch(&mut self, event: &UserEvent, ctx: &EventContext) {
        // 如果正在分发，将事件加入队列
        if self.dispatching {
            self.queue.push(event.clone());
            return;
        }

        // 标记为正在分发
        self.dispatching = true;

        // 执行分发
        self.dispatch_internal(event, ctx);

        // 标记为分发完成
        self.dispatching = false;

        // 处理队列中的事件
        while let Some(queued) = self.queue.pop() {
            self.dispatching = true;
            self.dispatch_internal(&queued, ctx);
            self.dispatching = false;
        }
    }

    /// 内部分发逻辑
    ///
    /// # 参数
    /// - `event`: 要分发的事件
    /// - `ctx`: 事件上下文
    ///
    /// # 设计说明
    /// 此方法是实际执行分发的内部方法，不处理队列逻辑。
    fn dispatch_internal(&mut self, event: &UserEvent, ctx: &EventContext) {
        let event_type = event.event_type();

        // 分发给特定类型处理器
        if let Some(handlers) = self.handlers.get_mut(&event_type) {
            for (_, handler) in handlers {
                handler.handle(event, ctx);
            }
        }

        // 分发给通用处理器
        if let Some(handlers) = self.handlers.get_mut(&EventType::All) {
            for (_, handler) in handlers {
                handler.handle(event, ctx);
            }
        }
    }

    /// 获取指定事件类型的处理器数量
    ///
    /// # 参数
    /// - `event_type`: 事件类型
    ///
    /// # 返回值
    /// 返回订阅该事件类型的处理器数量
    pub fn handler_count(&self, event_type: &EventType) -> usize {
        self.handlers.get(event_type).map(|h| h.len()).unwrap_or(0)
    }

    /// 获取所有处理器总数
    ///
    /// # 返回值
    /// 返回所有事件类型的处理器总数
    pub fn total_handler_count(&self) -> usize {
        self.handlers.values().map(|h| h.len()).sum()
    }

    /// 清空所有处理器
    ///
    /// # 设计说明
    /// 用于应用程序关闭时清理资源。
    pub fn clear(&mut self) {
        self.handlers.clear();
        self.queue.clear();
    }
}

impl Default for EventDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BlockId;
    use crate::event::handler::FnHandler;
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

    /// 创建测试文档
    fn create_test_document() -> crate::model::Document {
        let source = crate::model::document::Source::single("test.md");
        let block_source = SourceInfo::core("test.md", 1..2);
        let blocks: Vec<Box<dyn Block>> = vec![Box::new(TestBlock::new(block_source))];
        crate::model::Document::new(source, blocks)
    }

    #[test]
    fn test_dispatcher_new() {
        let dispatcher = EventDispatcher::new();
        assert_eq!(dispatcher.total_handler_count(), 0);
    }

    #[test]
    fn test_dispatcher_subscribe() {
        let mut dispatcher = EventDispatcher::new();
        let handler = FnHandler::new(|_event, _ctx| {}, vec![EventType::BlockClick]);

        dispatcher.subscribe(
            EventType::BlockClick,
            PluginId::new("test-plugin"),
            Box::new(handler),
        );

        assert_eq!(dispatcher.handler_count(&EventType::BlockClick), 1);
        assert_eq!(dispatcher.total_handler_count(), 1);
    }

    #[test]
    fn test_dispatcher_unsubscribe() {
        let mut dispatcher = EventDispatcher::new();
        let plugin_id = PluginId::new("test-plugin");
        let handler = FnHandler::new(|_event, _ctx| {}, vec![EventType::BlockClick]);

        dispatcher.subscribe(EventType::BlockClick, plugin_id.clone(), Box::new(handler));
        assert_eq!(dispatcher.handler_count(&EventType::BlockClick), 1);

        dispatcher.unsubscribe(&plugin_id);
        assert_eq!(dispatcher.handler_count(&EventType::BlockClick), 0);
    }

    #[test]
    fn test_dispatcher_dispatch() {
        use std::sync::{Arc, Mutex};

        let mut dispatcher = EventDispatcher::new();
        let call_count = Arc::new(Mutex::new(0));
        let call_count_clone = call_count.clone();

        let handler = FnHandler::new(
            move |_event, _ctx| {
                let mut count = call_count_clone.lock().unwrap();
                *count += 1;
            },
            vec![EventType::BlockClick],
        );

        dispatcher.subscribe(
            EventType::BlockClick,
            PluginId::new("test-plugin"),
            Box::new(handler),
        );

        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let event = UserEvent::BlockClick {
            block_id: BlockId::new(),
        };

        dispatcher.dispatch(&event, &ctx);

        let count = call_count.lock().unwrap();
        assert_eq!(*count, 1);
    }

    #[test]
    fn test_dispatcher_dispatch_all() {
        use std::sync::{Arc, Mutex};

        let mut dispatcher = EventDispatcher::new();
        let call_count = Arc::new(Mutex::new(0));
        let call_count_clone = call_count.clone();

        let handler = FnHandler::new(
            move |_event, _ctx| {
                let mut count = call_count_clone.lock().unwrap();
                *count += 1;
            },
            vec![EventType::All],
        );

        dispatcher.subscribe(
            EventType::All,
            PluginId::new("test-plugin"),
            Box::new(handler),
        );

        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let event = UserEvent::BlockClick {
            block_id: BlockId::new(),
        };

        dispatcher.dispatch(&event, &ctx);

        let count = call_count.lock().unwrap();
        assert_eq!(*count, 1);
    }

    #[test]
    fn test_dispatcher_clear() {
        let mut dispatcher = EventDispatcher::new();
        let handler = FnHandler::new(|_event, _ctx| {}, vec![EventType::BlockClick]);

        dispatcher.subscribe(
            EventType::BlockClick,
            PluginId::new("test-plugin"),
            Box::new(handler),
        );

        assert_eq!(dispatcher.total_handler_count(), 1);

        dispatcher.clear();
        assert_eq!(dispatcher.total_handler_count(), 0);
    }

    #[test]
    fn test_dispatcher_default() {
        let dispatcher = EventDispatcher::default();
        assert_eq!(dispatcher.total_handler_count(), 0);
    }
}
