//! 资源处理器 trait 定义
//!
//! 本模块定义了资源处理器的核心接口 ResourceHandler。
//!
//! # 设计说明
//! ResourceHandler 是所有资源处理器必须实现的 trait，用于处理特定类型的资源（如图片格式）。
//! 资源处理器负责加载、解码和转换资源数据。

use std::sync::Arc;

use crate::core::ResourceError;
use crate::model::ImageSource;

/// 资源处理器 trait
///
/// 所有资源处理器必须实现此 trait，用于处理特定类型的资源。
///
/// # 线程安全
/// ResourceHandler 必须实现 Send 和 Sync，以支持多线程资源加载。
///
/// # 设计说明
/// - `mime_types`: 返回支持的 MIME 类型
/// - `extensions`: 返回支持的文件扩展名
/// - `load`: 加载资源
/// - `supports_async`: 是否支持异步加载
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::ResourceHandler;
/// use pajo_core::core::ResourceError;
/// use pajo_core::model::ImageSource;
///
/// struct SvgHandler;
///
/// impl ResourceHandler for SvgHandler {
///     fn mime_types(&self) -> &[&str] {
///         &["image/svg+xml"]
///     }
///
///     fn extensions(&self) -> &[&str] {
///         &["svg"]
///     }
///
///     fn load(&self, source: &ImageSource) -> Result<Vec<u8>, ResourceError> {
///         // 加载 SVG 并转换为位图数据
///         Ok(vec![])
///     }
///
///     fn supports_async(&self) -> bool {
///         true
///     }
/// }
/// ```
pub trait ResourceHandler: Send + Sync {
    /// 返回支持的 MIME 类型
    ///
    /// # 返回值
    /// 返回支持的 MIME 类型列表，如 `["image/svg+xml", "image/svg"]`。
    ///
    /// # 设计说明
    /// 资源处理器注册表根据 MIME 类型查找处理器。
    fn mime_types(&self) -> &[&str];

    /// 返回支持的文件扩展名
    ///
    /// # 返回值
    /// 返回支持的文件扩展名列表（不含点号），如 `["svg"]`。
    ///
    /// # 设计说明
    /// 资源处理器注册表根据扩展名查找处理器。
    fn extensions(&self) -> &[&str];

    /// 加载资源
    ///
    /// # 参数
    /// - `source`: 图片来源
    ///
    /// # 返回值
    /// 返回加载后的资源数据（通常是解码后的位图数据）。
    ///
    /// # 错误
    /// 如果加载失败，返回 ResourceError。
    ///
    /// # 设计说明
    /// - 对于本地文件，应该读取并解码文件
    /// - 对于网络链接，应该下载并解码数据
    /// - 对于内嵌数据，应该解码数据
    /// - 返回的数据格式应该与渲染系统兼容
    fn load(&self, source: &ImageSource) -> Result<Vec<u8>, ResourceError>;

    /// 是否支持异步加载
    ///
    /// # 返回值
    /// 如果支持异步加载，返回 true。
    ///
    /// # 设计说明
    /// - 默认返回 false
    /// - 对于需要网络请求或长时间处理的资源，应该返回 true
    /// - 异步加载可以避免阻塞 UI 线程
    fn supports_async(&self) -> bool {
        false
    }
}

/// 资源处理器注册表
///
/// 管理所有注册的资源处理器，支持按 MIME 类型和扩展名查找。
///
/// # 设计说明
/// - 使用 HashMap 存储 MIME 类型和扩展名到处理器的映射
/// - 每个扩展名或 MIME 类型只对应一个处理器
/// - 后注册的处理器会覆盖先注册的处理器
///
/// # 使用示例
/// ```no_run
/// use pajo_core::plugin::{ResourceHandlerRegistry, ResourceHandler};
/// use std::path::Path;
///
/// let mut registry = ResourceHandlerRegistry::new();
///
/// // 注册处理器
/// // registry.register(Box::new(MyHandler));
///
/// // 根据路径查找处理器
/// let path = Path::new("image.svg");
/// if let Some(handler) = registry.find_by_path(path) {
///     // 使用处理器
/// }
/// ```
pub struct ResourceHandlerRegistry {
    /// MIME 类型 -> 处理器
    by_mime: std::collections::HashMap<String, Arc<dyn ResourceHandler>>,

    /// 扩展名 -> 处理器
    by_ext: std::collections::HashMap<String, Arc<dyn ResourceHandler>>,
}

impl ResourceHandlerRegistry {
    /// 创建新的资源处理器注册表
    ///
    /// # 示例
    /// ```
    /// use pajo_core::plugin::ResourceHandlerRegistry;
    ///
    /// let registry = ResourceHandlerRegistry::new();
    /// ```
    pub fn new() -> Self {
        Self {
            by_mime: std::collections::HashMap::new(),
            by_ext: std::collections::HashMap::new(),
        }
    }

    /// 注册资源处理器
    ///
    /// # 参数
    /// - `handler`: 资源处理器
    ///
    /// # 设计说明
    /// - 处理器会根据其 mime_types() 和 extensions() 方法自动注册到对应的映射
    /// - 后注册的处理器会覆盖先注册的处理器
    pub fn register(&mut self, handler: Box<dyn ResourceHandler>) {
        let handler: Arc<dyn ResourceHandler> = Arc::from(handler);

        // 注册 MIME 类型映射
        for mime in handler.mime_types() {
            self.by_mime
                .insert(mime.to_lowercase(), Arc::clone(&handler));
        }

        // 注册扩展名映射
        for ext in handler.extensions() {
            self.by_ext.insert(ext.to_lowercase(), Arc::clone(&handler));
        }
    }

    /// 根据 MIME 类型查找处理器
    ///
    /// # 参数
    /// - `mime_type`: MIME 类型
    ///
    /// # 返回值
    /// 返回对应的处理器引用，如果未找到则返回 None。
    pub fn find_by_mime(&self, mime_type: &str) -> Option<&dyn ResourceHandler> {
        self.by_mime
            .get(&mime_type.to_lowercase())
            .map(|h| h.as_ref())
    }

    /// 根据文件扩展名查找处理器
    ///
    /// # 参数
    /// - `extension`: 文件扩展名（不含点号）
    ///
    /// # 返回值
    /// 返回对应的处理器引用，如果未找到则返回 None。
    pub fn find_by_extension(&self, extension: &str) -> Option<&dyn ResourceHandler> {
        self.by_ext
            .get(&extension.to_lowercase())
            .map(|h| h.as_ref())
    }

    /// 根据文件路径查找处理器
    ///
    /// # 参数
    /// - `path`: 文件路径
    ///
    /// # 返回值
    /// 返回对应的处理器引用，如果未找到则返回 None。
    ///
    /// # 设计说明
    /// 从路径中提取扩展名并查找处理器。
    pub fn find_by_path(&self, path: &std::path::Path) -> Option<&dyn ResourceHandler> {
        path.extension()
            .and_then(|e| e.to_str())
            .and_then(|ext| self.find_by_extension(ext))
    }

    /// 获取已注册的处理器数量
    ///
    /// # 返回值
    /// 返回已注册的处理器总数（MIME 类型 + 扩展名映射）。
    pub fn handler_count(&self) -> usize {
        self.by_mime.len() + self.by_ext.len()
    }

    /// 清空所有处理器
    pub fn clear(&mut self) {
        self.by_mime.clear();
        self.by_ext.clear();
    }
}

impl Default for ResourceHandlerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试资源处理器
    struct TestHandler {
        mime_types: Vec<String>,
        extensions: Vec<String>,
    }

    impl TestHandler {
        fn new(mime_types: Vec<&str>, extensions: Vec<&str>) -> Self {
            Self {
                mime_types: mime_types.iter().map(|s| s.to_string()).collect(),
                extensions: extensions.iter().map(|s| s.to_string()).collect(),
            }
        }
    }

    impl ResourceHandler for TestHandler {
        fn mime_types(&self) -> &[&str] {
            // 返回静态切片需要 unsafe，这里简化处理
            &[]
        }

        fn extensions(&self) -> &[&str] {
            &[]
        }

        fn load(&self, _source: &ImageSource) -> Result<Vec<u8>, ResourceError> {
            Ok(vec![0x00, 0x01, 0x02])
        }

        fn supports_async(&self) -> bool {
            true
        }
    }

    #[test]
    fn test_resource_handler_registry_new() {
        let registry = ResourceHandlerRegistry::new();
        assert_eq!(registry.handler_count(), 0);
    }

    #[test]
    fn test_resource_handler_registry_default() {
        let registry = ResourceHandlerRegistry::default();
        assert_eq!(registry.handler_count(), 0);
    }

    #[test]
    fn test_resource_handler_registry_clear() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.clear();
        assert_eq!(registry.handler_count(), 0);
    }

    #[test]
    fn test_resource_handler_registry_find_by_extension() {
        let registry = ResourceHandlerRegistry::new();
        let result = registry.find_by_extension("svg");
        assert!(result.is_none());
    }

    #[test]
    fn test_resource_handler_registry_find_by_mime() {
        let registry = ResourceHandlerRegistry::new();
        let result = registry.find_by_mime("image/svg+xml");
        assert!(result.is_none());
    }

    #[test]
    fn test_resource_handler_registry_find_by_path() {
        let registry = ResourceHandlerRegistry::new();
        let result = registry.find_by_path(std::path::Path::new("test.svg"));
        assert!(result.is_none());
    }

    #[test]
    fn test_resource_handler_load() {
        let handler = TestHandler::new(vec!["image/test"], vec!["test"]);
        let source = ImageSource::from_data(vec![0x00]);
        let result = handler.load(&source);
        assert!(result.is_ok());
    }

    #[test]
    fn test_resource_handler_supports_async() {
        let handler = TestHandler::new(vec![], vec![]);
        assert!(handler.supports_async());
    }
}
