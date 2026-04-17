//! 注册表模块
//!
//! 本模块提供插件注册表的核心实现：
//! - [`ParserRegistry`]: 解析器注册表，按扩展名管理解析器
//! - [`RendererRegistry`]: 渲染器注册表，管理自定义块渲染器
//! - [`ResourceHandlerRegistry`]: 资源处理器注册表，管理资源加载器
//!
//! # 设计原则
//! 1. **按扩展名/类型查找**: 快速定位对应的处理器
//! 2. **内置保护**: 内置块类型不可被插件覆盖
//! 3. **缓存机制**: 资源加载结果可缓存复用

pub mod parser_registry;
pub mod renderer_registry;
pub mod resource_registry;

// 重新导出主要类型
pub use parser_registry::ParserRegistry;
pub use renderer_registry::{BUILTIN_BLOCK_TYPES, RendererRegistry};
pub use resource_registry::ResourceHandlerRegistry;
