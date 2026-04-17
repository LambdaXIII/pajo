//! 资源处理器注册表
//!
//! 本模块实现 [`ResourceHandlerRegistry`]，用于管理资源加载器。
//!
//! # 功能
//! - 按 MIME 类型或扩展名查找处理器
//! - 资源加载结果缓存
//! - 支持同步加载

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use crate::core::ResourceError;
use crate::model::ImageSource;
use crate::plugin::ResourceHandler;

/// 资源缓存
///
/// 存储已加载的资源数据，支持 TTL 过期和 LRU 淘汰。
struct ResourceCache {
    /// 资源数据缓存
    data: HashMap<PathBuf, (Vec<u8>, Instant)>,
    /// 最大缓存数量
    max_entries: usize,
    /// 缓存过期时间（秒）
    ttl: u64,
}

impl ResourceCache {
    /// 创建新的资源缓存
    fn new(max_entries: usize, ttl: u64) -> Self {
        Self {
            data: HashMap::new(),
            max_entries,
            ttl,
        }
    }

    /// 获取缓存
    fn get(&self, path: &PathBuf) -> Option<Vec<u8>> {
        self.data.get(path).and_then(|(data, time)| {
            // 检查是否过期
            if time.elapsed().as_secs() < self.ttl {
                Some(data.clone())
            } else {
                None
            }
        })
    }

    /// 存入缓存
    fn insert(&mut self, path: PathBuf, data: Vec<u8>) {
        // 如果超过最大数量，淘汰最旧的
        if self.data.len() >= self.max_entries {
            self.evict_oldest();
        }
        self.data.insert(path, (data, Instant::now()));
    }

    /// 淘汰最旧的缓存项
    fn evict_oldest(&mut self) {
        if let Some((oldest_path, _)) = self
            .data
            .iter()
            .min_by_key(|(_, (_, time))| *time)
        {
            let oldest_path = oldest_path.clone();
            self.data.remove(&oldest_path);
        }
    }

    /// 清理过期缓存
    fn cleanup(&mut self) {
        let now = Instant::now();
        self.data.retain(|_, (_, time)| {
            now.duration_since(*time).as_secs() < self.ttl
        });
    }

    /// 清空缓存
    fn clear(&mut self) {
        self.data.clear();
    }

    /// 获取缓存数量
    fn len(&self) -> usize {
        self.data.len()
    }

    /// 检查缓存是否为空
    #[allow(dead_code)]
    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl std::fmt::Debug for ResourceCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourceCache")
            .field("max_entries", &self.max_entries)
            .field("ttl", &self.ttl)
            .field("entry_count", &self.data.len())
            .finish()
    }
}

/// 资源处理器注册表
///
/// 管理资源处理器，支持按 MIME 类型和扩展名查找，并提供资源缓存。
///
/// # 示例
/// ```ignore
/// use pajo::registry::ResourceHandlerRegistry;
///
/// let mut registry = ResourceHandlerRegistry::new();
///
/// // 注册处理器
/// registry.register(Box::new(SvgHandler::new()));
///
/// // 加载资源
/// let data = registry.load(&ImageSource::from_path("diagram.svg"))?;
/// ```
pub struct ResourceHandlerRegistry {
    /// MIME 类型 -> 处理器映射
    by_mime: HashMap<String, Arc<dyn ResourceHandler>>,
    /// 扩展名 -> 处理器映射
    by_ext: HashMap<String, Arc<dyn ResourceHandler>>,
    /// 资源缓存
    cache: ResourceCache,
}

impl std::fmt::Debug for ResourceHandlerRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourceHandlerRegistry")
            .field("mime_count", &self.by_mime.len())
            .field("ext_count", &self.by_ext.len())
            .field("cache", &self.cache)
            .finish()
    }
}

impl ResourceHandlerRegistry {
    /// 创建新的资源处理器注册表
    ///
    /// 默认配置：
    /// - 最大缓存数量：100
    /// - 缓存过期时间：300 秒（5 分钟）
    pub fn new() -> Self {
        Self {
            by_mime: HashMap::new(),
            by_ext: HashMap::new(),
            cache: ResourceCache::new(100, 300),
        }
    }

    /// 创建带自定义缓存配置的注册表
    ///
    /// # 参数
    /// - `max_entries`: 最大缓存数量
    /// - `ttl`: 缓存过期时间（秒）
    pub fn with_cache_config(max_entries: usize, ttl: u64) -> Self {
        Self {
            by_mime: HashMap::new(),
            by_ext: HashMap::new(),
            cache: ResourceCache::new(max_entries, ttl),
        }
    }

    /// 注册资源处理器
    ///
    /// 处理器会为其支持的所有 MIME 类型和扩展名注册。
    /// 如果已有处理器，新的会覆盖旧的。
    ///
    /// # 参数
    /// - `handler`: 处理器实例
    ///
    /// # 示例
    /// ```ignore
    /// registry.register(Box::new(SvgHandler::new()));
    /// ```
    pub fn register(&mut self, handler: Box<dyn ResourceHandler>) {
        let handler: Arc<dyn ResourceHandler> = Arc::from(handler);

        // 注册 MIME 类型
        for mime in handler.mime_types() {
            let mime_lower = mime.to_lowercase();
            self.by_mime.insert(mime_lower, Arc::clone(&handler));
        }

        // 注册扩展名
        for ext in handler.extensions() {
            let ext_lower = ext.to_lowercase();
            self.by_ext.insert(ext_lower, Arc::clone(&handler));
        }
    }

    /// 根据 MIME 类型查找处理器
    ///
    /// # 参数
    /// - `mime`: MIME 类型（不区分大小写）
    pub fn find_by_mime(&self, mime: &str) -> Option<&dyn ResourceHandler> {
        let mime_lower = mime.to_lowercase();
        self.by_mime.get(&mime_lower).map(|h| h.as_ref())
    }

    /// 根据扩展名查找处理器
    ///
    /// # 参数
    /// - `extension`: 文件扩展名（不含点，不区分大小写）
    pub fn find_by_ext(&self, extension: &str) -> Option<&dyn ResourceHandler> {
        let ext_lower = extension.to_lowercase();
        self.by_ext.get(&ext_lower).map(|h| h.as_ref())
    }

    /// 根据路径查找处理器
    ///
    /// 从路径中提取扩展名，然后查找对应的处理器。
    ///
    /// # 参数
    /// - `path`: 文件路径
    pub fn find_by_path(&self, path: &std::path::Path) -> Option<&dyn ResourceHandler> {
        path.extension()
            .and_then(|ext| ext.to_str())
            .and_then(|ext| self.find_by_ext(ext))
    }

    /// 加载资源
    ///
    /// 首先检查缓存，如果缓存未命中则查找处理器并加载。
    /// 加载成功后会缓存结果。
    ///
    /// # 参数
    /// - `source`: 资源来源
    ///
    /// # 返回值
    /// 返回资源数据
    ///
    /// # 错误
    /// - `ResourceError::NoHandler`: 没有找到对应的处理器
    /// - 其他错误由处理器返回
    ///
    /// # 示例
    /// ```ignore
    /// let data = registry.load(&ImageSource::from_path("image.png"))?;
    /// ```
    pub fn load(&mut self, source: &ImageSource) -> Result<Vec<u8>, ResourceError> {
        // 检查缓存（仅对本地文件路径）
        if let ImageSource::Path(path) = source {
            if let Some(data) = self.cache.get(path) {
                return Ok(data);
            }
        }

        // 查找处理器
        let handler = match source {
            ImageSource::Path(path) => self.find_by_path(path),
            ImageSource::Url(_) => {
                // URL 类型的资源需要特殊处理
                // 目前返回错误，后续可以扩展
                return Err(ResourceError::UnsupportedSource);
            }
            ImageSource::Data(_) => {
                // 内嵌数据需要根据内容类型判断
                // 目前返回错误，后续可以扩展
                return Err(ResourceError::UnsupportedSource);
            }
        }
        .ok_or_else(|| {
            let source_desc = match source {
                ImageSource::Path(p) => p.display().to_string(),
                ImageSource::Url(u) => u.clone(),
                ImageSource::Data(_) => "embedded data".to_string(),
            };
            ResourceError::NoHandler(source_desc)
        })?;

        // 加载资源
        let data = handler.load(source)?;

        // 缓存结果（仅对本地文件路径）
        if let ImageSource::Path(path) = source {
            self.cache.insert(path.clone(), data.clone());
        }

        Ok(data)
    }

    /// 清理过期缓存
    pub fn cleanup_cache(&mut self) {
        self.cache.cleanup();
    }

    /// 清空缓存
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// 获取缓存数量
    pub fn cache_size(&self) -> usize {
        self.cache.len()
    }

    /// 获取已注册的 MIME 类型列表
    pub fn registered_mime_types(&self) -> Vec<&str> {
        self.by_mime.keys().map(|s| s.as_str()).collect()
    }

    /// 获取已注册的扩展名列表
    pub fn registered_extensions(&self) -> Vec<&str> {
        self.by_ext.keys().map(|s| s.as_str()).collect()
    }

    /// 检查 MIME 类型是否已注册
    pub fn has_mime_type(&self, mime: &str) -> bool {
        let mime_lower = mime.to_lowercase();
        self.by_mime.contains_key(&mime_lower)
    }

    /// 检查扩展名是否已注册
    pub fn has_extension(&self, extension: &str) -> bool {
        let ext_lower = extension.to_lowercase();
        self.by_ext.contains_key(&ext_lower)
    }

    /// 清空所有注册的处理器
    pub fn clear(&mut self) {
        self.by_mime.clear();
        self.by_ext.clear();
        self.cache.clear();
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

    /// 测试用的资源处理器
    struct MockHandler {
        mime_types: Vec<&'static str>,
        extensions: Vec<&'static str>,
        supports_async: bool,
    }

    impl MockHandler {
        fn new(mime_types: Vec<&'static str>, extensions: Vec<&'static str>) -> Self {
            Self {
                mime_types,
                extensions,
                supports_async: false,
            }
        }
    }

    impl ResourceHandler for MockHandler {
        fn mime_types(&self) -> &[&str] {
            &self.mime_types
        }

        fn extensions(&self) -> &[&str] {
            &self.extensions
        }

        fn load(&self, _source: &ImageSource) -> Result<Vec<u8>, ResourceError> {
            Ok(vec![0x00, 0x01, 0x02])
        }

        fn supports_async(&self) -> bool {
            self.supports_async
        }
    }

    #[test]
    fn test_resource_handler_registry_new() {
        let registry = ResourceHandlerRegistry::new();
        assert!(registry.registered_mime_types().is_empty());
        assert!(registry.registered_extensions().is_empty());
        assert!(registry.cache_size() == 0);
    }

    #[test]
    fn test_resource_handler_registry_register() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        assert!(registry.has_mime_type("image/svg+xml"));
        assert!(registry.has_extension("svg"));
    }

    #[test]
    fn test_resource_handler_registry_case_insensitive() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        // MIME 类型不区分大小写
        assert!(registry.has_mime_type("image/SVG+xml"));
        assert!(registry.has_mime_type("IMAGE/SVG+XML"));

        // 扩展名不区分大小写
        assert!(registry.has_extension("SVG"));
        assert!(registry.has_extension("Svg"));
    }

    #[test]
    fn test_resource_handler_registry_find_by_mime() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        assert!(registry.find_by_mime("image/svg+xml").is_some());
        assert!(registry.find_by_mime("image/png").is_none());
    }

    #[test]
    fn test_resource_handler_registry_find_by_ext() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        assert!(registry.find_by_ext("svg").is_some());
        assert!(registry.find_by_ext("png").is_none());
    }

    #[test]
    fn test_resource_handler_registry_find_by_path() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        assert!(registry.find_by_path(std::path::Path::new("diagram.svg")).is_some());
        assert!(registry.find_by_path(std::path::Path::new("image.png")).is_none());
    }

    #[test]
    fn test_resource_handler_registry_load() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        let source = ImageSource::from_path("diagram.svg");
        let result = registry.load(&source);

        assert!(result.is_ok());
        let data = result.unwrap();
        assert_eq!(data, vec![0x00, 0x01, 0x02]);
    }

    #[test]
    fn test_resource_handler_registry_load_cache() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        let source = ImageSource::from_path("diagram.svg");

        // 第一次加载
        let result1 = registry.load(&source);
        assert!(result1.is_ok());

        // 第二次加载应该从缓存获取
        let result2 = registry.load(&source);
        assert!(result2.is_ok());

        // 缓存应该有 1 个条目
        assert_eq!(registry.cache_size(), 1);
    }

    #[test]
    fn test_resource_handler_registry_load_no_handler() {
        let mut registry = ResourceHandlerRegistry::new();

        let source = ImageSource::from_path("unknown.xyz");
        let result = registry.load(&source);

        assert!(matches!(result, Err(ResourceError::NoHandler(_))));
    }

    #[test]
    fn test_resource_handler_registry_load_unsupported_source() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        // URL 来源目前不支持
        let source = ImageSource::from_url("https://example.com/image.svg");
        let result = registry.load(&source);

        assert!(matches!(result, Err(ResourceError::UnsupportedSource)));

        // 内嵌数据目前不支持
        let source = ImageSource::from_data(vec![0x00]);
        let result = registry.load(&source);

        assert!(matches!(result, Err(ResourceError::UnsupportedSource)));
    }

    #[test]
    fn test_resource_handler_registry_clear_cache() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        let source = ImageSource::from_path("diagram.svg");
        registry.load(&source).unwrap();

        assert_eq!(registry.cache_size(), 1);

        registry.clear_cache();
        assert_eq!(registry.cache_size(), 0);
    }

    #[test]
    fn test_resource_handler_registry_clear() {
        let mut registry = ResourceHandlerRegistry::new();
        registry.register(Box::new(MockHandler::new(
            vec!["image/svg+xml"],
            vec!["svg"],
        )));

        let source = ImageSource::from_path("diagram.svg");
        registry.load(&source).unwrap();

        registry.clear();

        assert!(registry.registered_mime_types().is_empty());
        assert!(registry.registered_extensions().is_empty());
        assert_eq!(registry.cache_size(), 0);
    }

    #[test]
    fn test_resource_cache_ttl() {
        // 创建一个 TTL 为 0 的缓存（立即过期）
        let mut cache = ResourceCache::new(100, 0);

        let path = PathBuf::from("test.svg");
        let data = vec![0x00, 0x01];

        cache.insert(path.clone(), data);

        // 由于 TTL 为 0，缓存应该已经过期
        let result = cache.get(&path);
        assert!(result.is_none());
    }

    #[test]
    fn test_resource_cache_max_entries() {
        // 创建一个最大容量为 2 的缓存
        let mut cache = ResourceCache::new(2, 300);

        // 插入 3 个条目
        for i in 0..3 {
            let path = PathBuf::from(format!("test{}.svg", i));
            let data = vec![i as u8];
            cache.insert(path, data);
        }

        // 应该只有 2 个条目（最旧的被淘汰）
        assert_eq!(cache.len(), 2);
    }
}
