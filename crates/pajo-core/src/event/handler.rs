//! 事件处理器 trait 定义
//!
//! 本模块定义了事件处理器的核心接口 EventHandler。
//!
//! # 设计说明
//! EventHandler 是所有事件处理器必须实现的 trait，用于处理用户交互事件。
//! 通过实现此 trait，插件可以订阅并响应特定类型的事件。

use super::context::EventContext;
use super::types::EventType;
use super::user_event::UserEvent;

/// 事件处理器 trait
///
/// 所有事件处理器必须实现此 trait，用于处理用户交互事件。
///
/// # 线程安全
/// EventHandler 必须实现 Send 和 Sync，以支持多线程事件分发。
///
/// # 设计说明
/// - `handle`: 处理事件的核心方法
/// - `interested_events`: 返回感兴趣的事件类型，默认为所有事件
///
/// # 示例
/// ```
/// use pajo_core::event::{EventHandler, EventContext, UserEvent, EventType};
///
/// struct MyHandler;
///
/// impl EventHandler for MyHandler {
///     fn handle(&mut self, event: &UserEvent, ctx: &EventContext) {
///         match event {
///             UserEvent::BlockClick { block_id } => {
///                 println!("Block clicked: {}", block_id);
///             }
///             _ => {}
///         }
///     }
///
///     fn interested_events(&self) -> Vec<EventType> {
///         vec![EventType::BlockClick]
///     }
/// }
/// ```
pub trait EventHandler: Send + Sync {
    /// 处理事件
    ///
    /// # 参数
    /// - `event`: 用户交互事件
    /// - `ctx`: 事件上下文，提供访问当前文档的能力
    ///
    /// # 设计说明
    /// 此方法在事件分发时被调用，处理器应该：
    /// 1. 检查事件类型（如果订阅了多种事件）
    /// 2. 根据事件内容执行相应操作
    /// 3. 通过 ctx 访问应用程序状态
    ///
    /// # 注意事项
    /// - 不要在处理过程中阻塞过长时间
    /// - 避免在处理过程中修改事件或上下文
    fn handle(&mut self, event: &UserEvent, ctx: &EventContext);

    /// 返回感兴趣的事件类型
    ///
    /// # 返回值
    /// 返回处理器感兴趣的事件类型列表。
    /// 默认返回 `EventType::All`，表示订阅所有事件。
    ///
    /// # 设计说明
    /// 通过此方法，事件分发器可以优化事件分发，只将相关事件发送给处理器。
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::{EventHandler, EventType};
    ///
    /// struct LinkHandler;
    ///
    /// impl EventHandler for LinkHandler {
    /// fn handle(&mut self, event: &pajo_core::event::UserEvent, ctx: &pajo_core::event::EventContext) {
    ///         // 处理链接点击
    ///     }
    ///
    ///     fn interested_events(&self) -> Vec<EventType> {
    ///         vec![EventType::LinkClick]
    ///     }
    /// }
    /// ```
    fn interested_events(&self) -> Vec<EventType> {
        vec![EventType::All]
    }
}

/// 事件处理器包装器
///
/// 用于将闭包转换为 EventHandler trait 对象。
///
/// # 设计说明
/// 提供便捷的方式创建简单的事件处理器，无需定义完整的结构体。
pub struct FnHandler<F>
where
    F: FnMut(&UserEvent, &EventContext) + Send + Sync,
{
    /// 处理函数
    handler: F,
    /// 感兴趣的事件类型
    events: Vec<EventType>,
}

impl<F> FnHandler<F>
where
    F: FnMut(&UserEvent, &EventContext) + Send + Sync,
{
    /// 创建新的闭包处理器
    ///
    /// # 参数
    /// - `handler`: 处理函数
    /// - `events`: 感兴趣的事件类型列表
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::{FnHandler, EventType};
    ///
    /// let handler = FnHandler::new(
    ///     |event, ctx| {
    ///         println!("Event: {}", event);
    ///     },
    ///     vec![EventType::BlockClick],
    /// );
    /// ```
    pub fn new(handler: F, events: Vec<EventType>) -> Self {
        Self { handler, events }
    }
}

impl<F> EventHandler for FnHandler<F>
where
    F: FnMut(&UserEvent, &EventContext) + Send + Sync,
{
    fn handle(&mut self, event: &UserEvent, ctx: &EventContext) {
        (self.handler)(event, ctx);
    }

    fn interested_events(&self) -> Vec<EventType> {
        self.events.clone()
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

    /// 创建测试文档
    fn create_test_document() -> crate::model::Document {
        let source = crate::model::document::Source::single("test.md");
        let block_source = SourceInfo::core("test.md", 1..2);
        let blocks: Vec<Box<dyn Block>> = vec![Box::new(TestBlock::new(block_source))];
        crate::model::Document::new(source, blocks)
    }

    struct TestHandler {
        call_count: usize,
    }

    impl TestHandler {
        fn new() -> Self {
            Self { call_count: 0 }
        }
    }

    impl EventHandler for TestHandler {
        fn handle(&mut self, event: &UserEvent, _ctx: &EventContext) {
            self.call_count += 1;
            if let UserEvent::BlockClick { block_id } = event {
                println!("Block clicked: {}", block_id);
            }
        }

        fn interested_events(&self) -> Vec<EventType> {
            vec![EventType::BlockClick]
        }
    }

    #[test]
    fn test_event_handler() {
        let mut handler = TestHandler::new();
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let event = UserEvent::BlockClick {
            block_id: BlockId::new(),
        };

        handler.handle(&event, &ctx);
        assert_eq!(handler.call_count, 1);
    }

    #[test]
    fn test_event_handler_interested_events() {
        let handler = TestHandler::new();
        let events = handler.interested_events();
        assert_eq!(events, vec![EventType::BlockClick]);
    }

    #[test]
    fn test_fn_handler() {
        let mut call_count = 0;
        let mut handler = FnHandler::new(
            |_event, _ctx| {
                call_count += 1;
            },
            vec![EventType::LinkClick],
        );

        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let event = UserEvent::LinkClick {
            url: "https://example.com".to_string(),
        };

        handler.handle(&event, &ctx);
        assert_eq!(call_count, 1);
    }

    #[test]
    fn test_fn_handler_interested_events() {
        let handler = FnHandler::new(|_event, _ctx| {}, vec![EventType::TextSelect]);
        let events = handler.interested_events();
        assert_eq!(events, vec![EventType::TextSelect]);
    }
}
