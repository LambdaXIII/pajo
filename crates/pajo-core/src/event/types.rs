//! 事件类型定义
//!
//! 本模块定义了事件系统中使用的事件类型枚举。
//!
//! # 设计说明
//! EventType 用于标识不同类型的事件，便于事件分发器进行路由。
//! 支持 All 类型，用于订阅所有事件。

use std::fmt;

/// 事件类型
///
/// 用于标识不同类型的用户交互事件，便于事件分发和订阅。
///
/// # 设计说明
/// - `All`: 特殊类型，用于订阅所有事件
/// - 其他类型对应具体的用户交互事件
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EventType {
    /// 订阅所有事件类型
    All,
    /// 块点击事件
    BlockClick,
    /// 文本选择事件
    TextSelect,
    /// 折叠切换事件
    CollapseToggle,
    /// 链接点击事件
    LinkClick,
    /// 附件触发事件
    AttachmentTrigger,
    /// 导航事件
    Navigate,
}

impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventType::All => write!(f, "All"),
            EventType::BlockClick => write!(f, "BlockClick"),
            EventType::TextSelect => write!(f, "TextSelect"),
            EventType::CollapseToggle => write!(f, "CollapseToggle"),
            EventType::LinkClick => write!(f, "LinkClick"),
            EventType::AttachmentTrigger => write!(f, "AttachmentTrigger"),
            EventType::Navigate => write!(f, "Navigate"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_type_display() {
        assert_eq!(format!("{}", EventType::All), "All");
        assert_eq!(format!("{}", EventType::BlockClick), "BlockClick");
        assert_eq!(format!("{}", EventType::TextSelect), "TextSelect");
        assert_eq!(format!("{}", EventType::CollapseToggle), "CollapseToggle");
        assert_eq!(format!("{}", EventType::LinkClick), "LinkClick");
        assert_eq!(
            format!("{}", EventType::AttachmentTrigger),
            "AttachmentTrigger"
        );
        assert_eq!(format!("{}", EventType::Navigate), "Navigate");
    }

    #[test]
    fn test_event_type_eq() {
        assert_eq!(EventType::All, EventType::All);
        assert_ne!(EventType::BlockClick, EventType::TextSelect);
    }

    #[test]
    fn test_event_type_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(EventType::BlockClick);
        set.insert(EventType::BlockClick);
        assert_eq!(set.len(), 1);
    }
}
