//! 插件系统模块
//!
//! 本模块提供了完整的插件系统实现，包括插件接口、注册表、生命周期管理等。
//!
//! # 设计理念
//! 核心极简，能力外延 —— 核心只提供基础设施，所有业务功能通过插件实现。
//!
//! # 架构设计
//! ```text
//! PluginSystem（插件系统）
//!   ├── plugins: Vec<Box<dyn Plugin>>（已加载的插件列表）
//!   ├── parsers: ParserRegistry（解析器注册表）
//!   ├── renderers: RendererRegistry（渲染器注册表）
//!   ├── handlers: ResourceHandlerRegistry（资源处理器注册表）
//!   └── events: EventDispatcher（事件分发器）
//!
//! Plugin（插件接口）
//!   ├── id() -> PluginId
//!   ├── name() -> &str
//!   ├── version() -> &str
//!   ├── initialize(api: &mut PluginApi)
//!   └── shutdown()
//!
//! 四大接口
//!   ├── Parser（文件解析）
//!   ├── BlockRenderer（块渲染）
//!   ├── ResourceHandler（资源处理）
//!   └── EventHandler（事件处理）
//! ```
//!
//! # 核心组件
//! - [`Plugin`]: 插件 trait，所有插件必须实现
//! - [`PluginSystem`]: 插件系统，管理插件生命周期
//! - [`PluginApi`]: 插件 API，提供插件访问核心系统能力的接口
//! - [`Parser`]: 解析器 trait，用于解析特定格式的文件
//! - [`BlockRenderer`]: 块渲染器 trait，用于渲染自定义块
//! - [`BlockRendererFactory`]: 块渲染器工厂 trait，用于创建渲染器实例
//! - [`ResourceHandler`]: 资源处理器 trait，用于处理特定类型的资源
//!
//! # 使用示例
//!
//! ## 创建插件
//! ```no_run
//! use pajo_core::plugin::{Plugin, PluginApi};
//! use pajo_core::core::{PluginId, PluginError};
//!
//! struct MyPlugin {
//!     id: PluginId,
//! }
//!
//! impl MyPlugin {
//!     fn new() -> Self {
//!         Self {
//!             id: PluginId::new("my-plugin"),
//!         }
//!     }
//! }
//!
//! impl Plugin for MyPlugin {
//!     fn id(&self) -> &PluginId {
//!         &self.id
//!     }
//!
//!     fn name(&self) -> &str {
//!         "My Plugin"
//!     }
//!
//!     fn version(&self) -> &str {
//!         "1.0.0"
//!     }
//!
//!     fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
//!         // 注册解析器、渲染器等
//!         Ok(())
//!     }
//!
//!     fn shutdown(&mut self) -> Result<(), PluginError> {
//!         // 清理资源
//!         Ok(())
//!     }
//! }
//! ```
//!
//! ## 加载插件
//! ```no_run
//! use pajo_core::plugin::PluginSystem;
//! use pajo_core::core::PluginError;
//!
//! let mut system = PluginSystem::new();
//!
//! // 加载插件
//! // system.load(Box::new(MyPlugin::new()))?;
//!
//! // 卸载插件
//! // system.unload(&plugin_id)?;
//! # Ok::<(), PluginError>(())
//! ```
//!
//! ## 实现解析器
//! ```no_run
//! use pajo_core::plugin::Parser;
//! use pajo_core::core::ParseError;
//! use pajo_core::model::Block;
//! use std::path::Path;
//!
//! struct MarkdownParser;
//!
//! impl Parser for MarkdownParser {
//!     fn name(&self) -> &str {
//!         "markdown"
//!     }
//!
//!     fn supported_extensions(&self) -> &[&str] {
//!         &["md", "markdown"]
//!     }
//!
//!     fn parse(&self, source: &str, path: &Path) -> Result<Vec<Box<dyn Block>>, ParseError> {
//!         // 解析逻辑...
//!         Ok(vec![])
//!     }
//! }
//! ```
//!
//! ## 实现渲染器
//! ```no_run
//! use pajo_core::plugin::{BlockRenderer, BlockRendererFactory, RenderContext};
//! use pajo_core::model::Block;
//!
//! struct CustomRendererFactory;
//!
//! impl BlockRendererFactory for CustomRendererFactory {
//!     fn block_type_id(&self) -> &'static str {
//!         "my_custom_type"
//!     }
//!
//!     fn priority(&self) -> i32 {
//!         10
//!     }
//!
//!     fn create(&self, _block: &dyn Block) -> Box<dyn BlockRenderer> {
//!         Box::new(CustomRenderer)
//!     }
//! }
//!
//! struct CustomRenderer;
//!
//! impl BlockRenderer for CustomRenderer {
//!     fn render(&mut self, ctx: &mut dyn RenderContext) {
//!         ctx.label("Custom Block Content");
//!     }
//!
//!     fn update(&mut self) {}
//!
//!     fn estimate_height(&self, _available_width: f32) -> f32 {
//!         20.0
//!     }
//! }
//! ```
//!
//! # 插件生命周期
//! ```mermaid
//! flowchart LR
//!     A[加载插件] --> B[调用 initialize]
//!     B --> C{成功?}
//!     C -->|是| D[插件运行]
//!     C -->|否| E[卸载插件]
//!     D --> F[调用 shutdown]
//!     F --> E
//! ```
//!
//! # 相关文档
//! - [架构概览](../docs/architecture/overview.md)
//! - [插件系统](../docs/architecture/plugin.md)
//! - [核心层设计](../docs/architecture/core.md)

// 模块声明
mod api;
mod manifest;
mod parser;
mod plugin;
mod renderer;
mod resource_handler;
mod scanner;
mod system;
mod registry;
mod loader;

// 公开导出
pub use api::{ParserRegistry, PluginApi, RendererRegistry};
pub use loader::{PluginLoader, PluginPtr};
pub use manifest::{FileFormatSpec, PluginManifest, PluginMeta};
pub use parser::Parser;
pub use plugin::Plugin;
pub use renderer::{
    is_builtin_block_type, BlockRenderer, BlockRendererFactory, Rect, RenderContext, RenderResult,
    Style, Theme, BUILTIN_BLOCK_TYPES,
};
pub use resource_handler::{ResourceHandler, ResourceHandlerRegistry};
pub use scanner::PluginScanner;
pub use system::PluginSystem;
pub use registry::{GlobalPluginRegistry, PluginRegistry};

// 重新导出事件处理器（从 event 模块）
pub use crate::event::EventHandler;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{PluginError, PluginId};

    /// 测试插件
    struct TestPlugin {
        id: PluginId,
    }

    impl TestPlugin {
        fn new() -> Self {
            Self {
                id: PluginId::new("test-plugin"),
            }
        }
    }

    impl Plugin for TestPlugin {
        fn id(&self) -> &PluginId {
            &self.id
        }

        fn name(&self) -> &str {
            "Test Plugin"
        }

        fn version(&self) -> &str {
            "1.0.0"
        }

        fn initialize(&mut self, _api: &mut PluginApi) -> Result<(), PluginError> {
            Ok(())
        }

        fn shutdown(&mut self) -> Result<(), PluginError> {
            Ok(())
        }
    }

    #[test]
    fn test_plugin_system_integration() {
        let mut system = PluginSystem::new();

        // 加载插件
        let plugin = TestPlugin::new();
        let plugin_id = plugin.id().clone();
        let result = system.load(Box::new(plugin));
        assert!(result.is_ok());
        assert_eq!(system.plugin_count(), 1);

        // 检查插件存在
        assert!(system.has_plugin(&plugin_id));

        // 卸载插件
        let result = system.unload(&plugin_id);
        assert!(result.is_ok());
        assert_eq!(system.plugin_count(), 0);
    }

    #[test]
    fn test_builtin_block_types() {
        // 检查内置块类型
        assert!(is_builtin_block_type("heading"));
        assert!(is_builtin_block_type("paragraph"));
        assert!(is_builtin_block_type("code"));
        assert!(!is_builtin_block_type("custom_type"));
    }

    #[test]
    fn test_parser_registry() {
        let registry = ParserRegistry::new();
        assert_eq!(registry.parser_count(), 0);
    }

    #[test]
    fn test_renderer_registry() {
        let registry = RendererRegistry::new();
        assert_eq!(registry.renderer_count("nonexistent"), 0);
    }

    #[test]
    fn test_resource_handler_registry() {
        let registry = ResourceHandlerRegistry::new();
        assert_eq!(registry.handler_count(), 0);
    }
}
