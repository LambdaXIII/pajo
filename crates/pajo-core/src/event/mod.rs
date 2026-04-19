//! 事件系统模块
//!
//! 本模块提供了完整的事件系统实现，包括事件定义、分发器、处理器等。
//!
//! # 设计理念
//! Pajo 区分两类事件：
//! - **AppEvent（应用事件）**: 应用级别的事件，如文档打开/关闭、主题变化
//! - **UserEvent（用户交互事件）**: 用户交互产生的事件，如点击、选择、折叠
//!
//! # 核心组件
//! - [`EventType`]: 事件类型枚举，用于标识不同类型的事件
//! - [`AppEvent`]: 应用事件枚举
//! - [`UserEvent`]: 用户交互事件枚举
//! - [`EventContext`]: 事件上下文，提供访问当前文档的能力
//! - [`EventHandler`]: 事件处理器 trait
//! - [`EventDispatcher`]: 事件分发器，负责管理和分发事件
//! - [`SystemEventHandler`]: 系统默认事件处理器
//!
//! # 使用示例
//!
//! ## 创建事件分发器
//! ```no_run
//! use pajo_core::event::EventDispatcher;
//!
//! let mut dispatcher = EventDispatcher::new();
//! ```
//!
//! ## 订阅事件
//! ```no_run
//! use pajo_core::event::{EventDispatcher, EventHandler, EventType, FnHandler};
//! use pajo_core::core::PluginId;
//!
//! let mut dispatcher = EventDispatcher::new();
//!
//! let handler = FnHandler::new(
//!     |event, ctx| {
//!         println!("Event: {}", event);
//!     },
//!     vec![EventType::BlockClick],
//! );
//!
//! dispatcher.subscribe(
//!     EventType::BlockClick,
//!     PluginId::new("my-plugin"),
//!     Box::new(handler),
//! );
//! ```
//!
//! ## 分发事件
//! ```no_run
//! use pajo_core::event::{EventDispatcher, UserEvent, EventContext};
//! use pajo_core::core::BlockId;
//! use pajo_core::model::Document;
//!
//! let mut dispatcher = EventDispatcher::new();
//! let doc = Document::welcome();
//! let ctx = EventContext::new(&doc);
//!
//! let event = UserEvent::BlockClick {
//!     block_id: BlockId::new(),
//! };
//!
//! dispatcher.dispatch(&event, &ctx);
//! ```
//!
//! ## 实现自定义事件处理器
//! ```no_run
//! use pajo_core::event::{EventHandler, EventContext, UserEvent, EventType};
//!
//! struct MyHandler;
//!
//! impl EventHandler for MyHandler {
//!     fn handle(&mut self, event: &UserEvent, ctx: &EventContext) {
//!         match event {
//!             UserEvent::LinkClick { url } => {
//!                 println!("Link clicked: {}", url);
//!             }
//!             _ => {}
//!         }
//!     }
//!
//!     fn interested_events(&self) -> Vec<EventType> {
//!         vec![EventType::LinkClick]
//!     }
//! }
//! ```
//!
//! # 事件流程
//! 1. 用户交互产生事件（如点击、选择）
//! 2. 事件被发送到 EventDispatcher
//! 3. EventDispatcher 根据事件类型查找订阅的处理器
//! 4. 依次调用处理器的 handle 方法
//! 5. 处理器通过 EventContext 访问应用程序状态
//!
//! # 相关文档
//! - [架构概览](../docs/architecture/overview.md)
//! - [插件系统](../docs/architecture/plugin.md)

// 模块声明
mod app_event;
mod context;
mod dispatcher;
mod handler;
mod system_handler;
mod types;
mod user_event;

// 公开导出
pub use app_event::AppEvent;
pub use context::{EventContext, InlinePosition, TextSelection};
pub use dispatcher::EventDispatcher;
pub use handler::{EventHandler, FnHandler};
pub use system_handler::SystemEventHandler;
pub use types::EventType;
pub use user_event::{Attachment, AttachmentKind, UserEvent};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{BlockId, PluginId};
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
    fn test_event_system_integration() {
        // 创建事件分发器
        let mut dispatcher = EventDispatcher::new();

        // 创建系统处理器
        let system_handler = SystemEventHandler::silent();

        // 订阅事件
        dispatcher.subscribe(
            EventType::LinkClick,
            PluginId::core(),
            Box::new(system_handler),
        );

        // 创建事件上下文
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        // 创建并分发事件
        let event = UserEvent::LinkClick {
            url: "https://example.com".to_string(),
        };

        dispatcher.dispatch(&event, &ctx);

        // 验证处理器数量
        assert_eq!(dispatcher.handler_count(&EventType::LinkClick), 1);
    }

    #[test]
    fn test_multiple_handlers() {
        use std::sync::{Arc, Mutex};

        let mut dispatcher = EventDispatcher::new();
        let call_count = Arc::new(Mutex::new(0));

        // 创建第一个处理器
        let count1 = call_count.clone();
        let handler1 = FnHandler::new(
            move |_event, _ctx| {
                let mut count = count1.lock().unwrap();
                *count += 1;
            },
            vec![EventType::BlockClick],
        );

        // 创建第二个处理器
        let count2 = call_count.clone();
        let handler2 = FnHandler::new(
            move |_event, _ctx| {
                let mut count = count2.lock().unwrap();
                *count += 1;
            },
            vec![EventType::BlockClick],
        );

        // 订阅事件
        dispatcher.subscribe(
            EventType::BlockClick,
            PluginId::new("plugin1"),
            Box::new(handler1),
        );
        dispatcher.subscribe(
            EventType::BlockClick,
            PluginId::new("plugin2"),
            Box::new(handler2),
        );

        // 创建事件上下文
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        // 分发事件
        let event = UserEvent::BlockClick {
            block_id: crate::core::BlockId::new(),
        };
        dispatcher.dispatch(&event, &ctx);

        // 验证两个处理器都被调用
        let count = call_count.lock().unwrap();
        assert_eq!(*count, 2);
    }

    #[test]
    fn test_event_queue() {
        use std::sync::{Arc, Mutex};

        let mut dispatcher = EventDispatcher::new();
        let events = Arc::new(Mutex::new(Vec::new()));

        // 创建处理器，在处理第一个事件时分发第二个事件
        let events_clone = events.clone();
        let handler = FnHandler::new(
            move |event, _ctx| {
                let mut evts = events_clone.lock().unwrap();
                evts.push(format!("{}", event));
            },
            vec![EventType::All],
        );

        dispatcher.subscribe(EventType::All, PluginId::new("test"), Box::new(handler));

        // 创建事件上下文
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        // 分发事件
        let event = UserEvent::TextDeselect;
        dispatcher.dispatch(&event, &ctx);

        // 验证事件被处理
        let evts = events.lock().unwrap();
        assert_eq!(evts.len(), 1);
    }
}
