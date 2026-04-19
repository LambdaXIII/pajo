//! 系统默认事件处理器实现
//!
//! 本模块实现了系统默认的事件处理器 SystemEventHandler。
//!
//! # 设计说明
//! SystemEventHandler 提供了基本的链接和附件处理功能，
//! 作为系统内置的默认处理器，处理常见的用户交互事件。

use super::context::EventContext;
use super::handler::EventHandler;
use super::types::EventType;
use super::user_event::{AttachmentKind, UserEvent};

/// 系统默认事件处理器
///
/// 提供基本的链接和附件处理功能。
///
/// # 功能
/// - 处理链接点击：使用系统默认浏览器打开链接
/// - 处理附件触发：根据附件类型执行相应操作
///
/// # 示例
/// ```no_run
/// use pajo_core::event::{SystemEventHandler, EventDispatcher, EventType};
/// use pajo_core::core::PluginId;
///
/// let mut dispatcher = EventDispatcher::new();
/// let system_handler = SystemEventHandler::new();
///
/// dispatcher.subscribe(
///     EventType::LinkClick,
///     PluginId::core(),
///     Box::new(system_handler),
/// );
/// ```
pub struct SystemEventHandler {
    /// 是否启用日志输出
    enable_logging: bool,
}

impl SystemEventHandler {
    /// 创建新的系统事件处理器
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::SystemEventHandler;
    ///
    /// let handler = SystemEventHandler::new();
    /// ```
    pub fn new() -> Self {
        Self {
            enable_logging: true,
        }
    }

    /// 创建禁用日志的系统事件处理器
    ///
    /// # 设计说明
    /// 在测试环境或需要静默处理时使用。
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::SystemEventHandler;
    ///
    /// let handler = SystemEventHandler::silent();
    /// ```
    pub fn silent() -> Self {
        Self {
            enable_logging: false,
        }
    }

    /// 打开链接
    ///
    /// # 参数
    /// - `url`: 要打开的链接
    ///
    /// # 设计说明
    /// 使用系统默认浏览器打开链接。
    /// 注意：此功能需要 `open` crate 或类似库的支持。
    fn open_link(&self, url: &str) {
        if self.enable_logging {
            eprintln!("[SystemHandler] 打开链接: {}", url);
        }

        // TODO: 集成 `open` crate 或类似库
        // 当前仅打印日志，实际项目中应该调用系统打开链接
        // if let Err(e) = open::that(url) {
        //     if self.enable_logging {
        //         eprintln!("[SystemHandler] 无法打开链接 {}: {}", url, e);
        //     }
        // }
    }

    /// 打开文件
    ///
    /// # 参数
    /// - `path`: 文件路径
    ///
    /// # 设计说明
    /// 使用系统默认应用程序打开文件。
    fn open_file(&self, path: &std::path::Path) {
        if self.enable_logging {
            eprintln!("[SystemHandler] 打开文件: {}", path.display());
        }

        // TODO: 集成 `open` crate 或类似库
        // 当前仅打印日志，实际项目中应该调用系统打开文件
        // if let Err(e) = open::that(path) {
        //     if self.enable_logging {
        //         eprintln!("[SystemHandler] 无法打开文件 {}: {}", path.display(), e);
        //     }
        // }
    }

    /// 处理附件
    ///
    /// # 参数
    /// - `attachment`: 附件信息
    fn handle_attachment(&self, attachment: &super::user_event::Attachment) {
        match &attachment.kind {
            AttachmentKind::File { path } => {
                self.open_file(path);
            }
            AttachmentKind::Url { url } => {
                self.open_link(url);
            }
            AttachmentKind::Embedded { data, mime_type } => {
                if self.enable_logging {
                    eprintln!(
                        "[SystemHandler] 内嵌附件: {} ({} bytes, {})",
                        attachment.name,
                        data.len(),
                        mime_type
                    );
                }
                // TODO: 实现内嵌附件处理
                // 可能需要保存到临时文件或显示预览
            }
        }
    }
}

impl Default for SystemEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHandler for SystemEventHandler {
    /// 处理事件
    ///
    /// # 参数
    /// - `event`: 用户交互事件
    /// - `_ctx`: 事件上下文（系统处理器通常不需要访问文档状态）
    ///
    /// # 处理的事件类型
    /// - LinkClick: 打开链接
    /// - AttachmentTrigger: 根据附件类型执行相应操作
    fn handle(&mut self, event: &UserEvent, _ctx: &EventContext) {
        match event {
            UserEvent::LinkClick { url } => {
                self.open_link(url);
            }
            UserEvent::AttachmentTrigger { attachment } => {
                self.handle_attachment(attachment);
            }
            _ => {
                // 系统处理器不处理其他事件
            }
        }
    }

    /// 返回感兴趣的事件类型
    ///
    /// # 返回值
    /// 返回 LinkClick 和 AttachmentTrigger 两种事件类型
    fn interested_events(&self) -> Vec<EventType> {
        vec![EventType::LinkClick, EventType::AttachmentTrigger]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BlockId;
    use crate::model::block::{Block, SourceInfo};
    use std::any::Any;
    use std::path::PathBuf;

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
    fn test_system_handler_new() {
        let handler = SystemEventHandler::new();
        assert!(handler.enable_logging);
    }

    #[test]
    fn test_system_handler_silent() {
        let handler = SystemEventHandler::silent();
        assert!(!handler.enable_logging);
    }

    #[test]
    fn test_system_handler_default() {
        let handler = SystemEventHandler::default();
        assert!(handler.enable_logging);
    }

    #[test]
    fn test_system_handler_interested_events() {
        let handler = SystemEventHandler::new();
        let events = handler.interested_events();
        assert_eq!(events.len(), 2);
        assert!(events.contains(&EventType::LinkClick));
        assert!(events.contains(&EventType::AttachmentTrigger));
    }

    #[test]
    fn test_system_handler_handle_link_click() {
        let mut handler = SystemEventHandler::silent();
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let event = UserEvent::LinkClick {
            url: "https://example.com".to_string(),
        };

        // 不应该 panic
        handler.handle(&event, &ctx);
    }

    #[test]
    fn test_system_handler_handle_attachment_file() {
        let mut handler = SystemEventHandler::silent();
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let attachment = super::super::user_event::Attachment::file(
            "test.txt",
            PathBuf::from("/path/to/test.txt"),
        );

        let event = UserEvent::AttachmentTrigger { attachment };

        // 不应该 panic
        handler.handle(&event, &ctx);
    }

    #[test]
    fn test_system_handler_handle_attachment_url() {
        let mut handler = SystemEventHandler::silent();
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let attachment = super::super::user_event::Attachment::url("link", "https://example.com");

        let event = UserEvent::AttachmentTrigger { attachment };

        // 不应该 panic
        handler.handle(&event, &ctx);
    }

    #[test]
    fn test_system_handler_handle_attachment_embedded() {
        let mut handler = SystemEventHandler::silent();
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let attachment =
            super::super::user_event::Attachment::embedded("image", vec![0, 1, 2, 3], "image/png");

        let event = UserEvent::AttachmentTrigger { attachment };

        // 不应该 panic
        handler.handle(&event, &ctx);
    }

    #[test]
    fn test_system_handler_ignore_other_events() {
        let mut handler = SystemEventHandler::silent();
        let doc = create_test_document();
        let ctx = EventContext::new(&doc);

        let event = UserEvent::BlockClick {
            block_id: BlockId::new(),
        };

        // 不应该 panic，也不应该做任何事情
        handler.handle(&event, &ctx);
    }
}
