//! 用户交互事件定义
//!
//! 本模块定义了用户交互事件类型 UserEvent 及其相关类型。
//!
//! # 设计说明
//! UserEvent 用于表示用户交互产生的事件，如点击、选择、折叠等。
//! 这些事件通常由用户界面触发，通过事件分发器传递给订阅者。

use std::fmt;
use std::path::PathBuf;

use crate::core::BlockId;

use super::context::TextSelection;
use super::types::EventType;

/// 用户交互事件
///
/// 表示用户交互产生的事件，用于通知订阅者用户的操作。
///
/// # 事件分类
/// - 块级事件：BlockClick, CollapseToggle
/// - 文本选择事件：TextSelect, TextDeselect
/// - 链接事件：LinkClick
/// - 附件事件：AttachmentTrigger
/// - 导航事件：NavigateTo
///
/// # 示例
/// ```
/// use pajo_core::event::UserEvent;
/// use pajo_core::core::BlockId;
///
/// let event = UserEvent::BlockClick {
///     block_id: BlockId::new(),
/// };
/// ```
#[derive(Clone, Debug)]
pub enum UserEvent {
    // === 块级事件 ===
    /// 块被点击
    ///
    /// # 字段
    /// - `block_id`: 被点击的块的唯一标识符
    BlockClick {
        /// 被点击的块的唯一标识符
        block_id: BlockId,
    },

    /// 折叠状态变化
    ///
    /// # 字段
    /// - `block_id`: 折叠状态变化的块的唯一标识符
    /// - `is_open`: 新的折叠状态（true 表示展开，false 表示折叠）
    CollapseToggle {
        /// 折叠状态变化的块的唯一标识符
        block_id: BlockId,
        /// 新的折叠状态（true 表示展开，false 表示折叠）
        is_open: bool,
    },

    // === 文本选择事件 ===
    /// 文本被选择
    ///
    /// # 字段
    /// - `selection`: 文本选择范围信息
    TextSelect {
        /// 文本选择范围信息
        selection: TextSelection,
    },

    /// 选择被清除
    TextDeselect,

    // === 链接事件 ===
    /// 链接被点击
    ///
    /// # 字段
    /// - `url`: 链接的 URL
    LinkClick {
        /// 链接的 URL
        url: String,
    },

    // === 附件事件 ===
    /// 附件被触发
    ///
    /// # 字段
    /// - `attachment`: 附件信息
    AttachmentTrigger {
        /// 附件信息
        attachment: Attachment,
    },

    // === 导航事件 ===
    /// 导航到指定位置
    ///
    /// # 字段
    /// - `block_id`: 目标块的唯一标识符
    NavigateTo {
        /// 目标块的唯一标识符
        block_id: BlockId,
    },
}

impl UserEvent {
    /// 获取事件类型
    ///
    /// # 返回值
    /// 返回事件对应的 EventType
    ///
    /// # 示例
    /// ```
    /// use pajo_core::event::{UserEvent, EventType};
    /// use pajo_core::core::BlockId;
    ///
    /// let event = UserEvent::BlockClick {
    ///     block_id: BlockId::new(),
    /// };
    /// assert_eq!(event.event_type(), EventType::BlockClick);
    /// ```
    pub fn event_type(&self) -> EventType {
        match self {
            UserEvent::BlockClick { .. } => EventType::BlockClick,
            UserEvent::CollapseToggle { .. } => EventType::CollapseToggle,
            UserEvent::TextSelect { .. } => EventType::TextSelect,
            UserEvent::TextDeselect => EventType::TextSelect,
            UserEvent::LinkClick { .. } => EventType::LinkClick,
            UserEvent::AttachmentTrigger { .. } => EventType::AttachmentTrigger,
            UserEvent::NavigateTo { .. } => EventType::Navigate,
        }
    }
}

impl fmt::Display for UserEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UserEvent::BlockClick { block_id } => {
                write!(f, "BlockClick({})", block_id)
            }
            UserEvent::CollapseToggle { block_id, is_open } => {
                write!(
                    f,
                    "CollapseToggle({}, {})",
                    block_id,
                    if *is_open { "open" } else { "closed" }
                )
            }
            UserEvent::TextSelect { selection } => {
                write!(f, "TextSelect({})", selection.selected_text)
            }
            UserEvent::TextDeselect => {
                write!(f, "TextDeselect")
            }
            UserEvent::LinkClick { url } => {
                write!(f, "LinkClick({})", url)
            }
            UserEvent::AttachmentTrigger { attachment } => {
                write!(f, "AttachmentTrigger({})", attachment)
            }
            UserEvent::NavigateTo { block_id } => {
                write!(f, "NavigateTo({})", block_id)
            }
        }
    }
}

/// 附件信息
///
/// 表示文档中的附件，支持多种附件类型。
///
/// # 设计说明
/// 附件可以是文件、URL 或内嵌数据，用于支持文档中的多媒体内容。
#[derive(Clone, Debug)]
pub struct Attachment {
    /// 附件名称
    pub name: String,
    /// 附件类型
    pub kind: AttachmentKind,
}

impl Attachment {
    /// 创建文件附件
    ///
    /// # 参数
    /// - `name`: 附件名称
    /// - `path`: 文件路径
    pub fn file(name: impl Into<String>, path: PathBuf) -> Self {
        Self {
            name: name.into(),
            kind: AttachmentKind::File { path },
        }
    }

    /// 创建 URL 附件
    ///
    /// # 参数
    /// - `name`: 附件名称
    /// - `url`: URL 地址
    pub fn url(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind: AttachmentKind::Url { url: url.into() },
        }
    }

    /// 创建内嵌附件
    ///
    /// # 参数
    /// - `name`: 附件名称
    /// - `data`: 内嵌数据
    /// - `mime_type`: MIME 类型
    pub fn embedded(name: impl Into<String>, data: Vec<u8>, mime_type: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind: AttachmentKind::Embedded {
                data,
                mime_type: mime_type.into(),
            },
        }
    }
}

impl fmt::Display for Attachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// 附件类型
///
/// 定义附件的具体类型和相关信息。
#[derive(Clone, Debug)]
pub enum AttachmentKind {
    /// 文件附件
    ///
    /// # 字段
    /// - `path`: 文件路径
    File {
        /// 文件路径
        path: PathBuf,
    },

    /// URL 附件
    ///
    /// # 字段
    /// - `url`: URL 地址
    Url {
        /// URL 地址
        url: String,
    },

    /// 内嵌附件
    ///
    /// # 字段
    /// - `data`: 内嵌数据
    /// - `mime_type`: MIME 类型
    Embedded {
        /// 内嵌数据
        data: Vec<u8>,
        /// MIME 类型
        mime_type: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_event_block_click() {
        let block_id = BlockId::new();
        let event = UserEvent::BlockClick {
            block_id: block_id.clone(),
        };
        assert_eq!(event.event_type(), EventType::BlockClick);
        assert!(format!("{}", event).contains("BlockClick"));
    }

    #[test]
    fn test_user_event_collapse_toggle() {
        let block_id = BlockId::new();
        let event = UserEvent::CollapseToggle {
            block_id: block_id.clone(),
            is_open: true,
        };
        assert_eq!(event.event_type(), EventType::CollapseToggle);
        let display = format!("{}", event);
        assert!(display.contains("open"));
    }

    #[test]
    fn test_user_event_link_click() {
        let event = UserEvent::LinkClick {
            url: "https://example.com".to_string(),
        };
        assert_eq!(event.event_type(), EventType::LinkClick);
        assert!(format!("{}", event).contains("example.com"));
    }

    #[test]
    fn test_user_event_navigate_to() {
        let block_id = BlockId::new();
        let event = UserEvent::NavigateTo {
            block_id: block_id.clone(),
        };
        assert_eq!(event.event_type(), EventType::Navigate);
    }

    #[test]
    fn test_attachment_file() {
        let attachment = Attachment::file("test.txt", PathBuf::from("/path/to/test.txt"));
        assert_eq!(attachment.name, "test.txt");
        assert!(matches!(attachment.kind, AttachmentKind::File { .. }));
    }

    #[test]
    fn test_attachment_url() {
        let attachment = Attachment::url("link", "https://example.com");
        assert_eq!(attachment.name, "link");
        assert!(matches!(attachment.kind, AttachmentKind::Url { .. }));
    }

    #[test]
    fn test_attachment_embedded() {
        let attachment = Attachment::embedded("image", vec![0, 1, 2], "image/png");
        assert_eq!(attachment.name, "image");
        if let AttachmentKind::Embedded { data, mime_type } = attachment.kind {
            assert_eq!(data, vec![0, 1, 2]);
            assert_eq!(mime_type, "image/png");
        } else {
            panic!("Expected Embedded variant");
        }
    }

    #[test]
    fn test_user_event_clone() {
        let event1 = UserEvent::TextDeselect;
        let event2 = event1.clone();
        assert_eq!(format!("{}", event1), format!("{}", event2));
    }
}
