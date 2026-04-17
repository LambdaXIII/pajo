# 资源处理

本文档详细描述 Pajo 的资源处理系统设计。

---

## 概述

资源处理系统负责加载和管理文档中引用的外部资源，如图片、附件等。

### 设计原则

1. **插件扩展**：不同资源格式由不同插件处理
2. **按需加载**：资源在渲染时按需加载
3. **缓存机制**：已加载资源缓存复用

---

## ResourceHandler 接口

```rust
/// 资源处理器 trait
/// 
/// 插件实现此接口来处理特定类型的资源。
pub trait ResourceHandler: Send + Sync {
    /// 支持的 MIME 类型
    fn mime_types(&self) -> &[&str];
    
    /// 支持的文件扩展名
    fn extensions(&self) -> &[&str];
    
    /// 加载资源
    fn load(&self, source: &ImageSource) -> Result<TextureHandle, ResourceError>;
    
    /// 是否支持异步加载
    fn supports_async(&self) -> bool {
        false
    }
    
    /// 异步加载（可选）
    fn load_async(&self, source: &ImageSource) -> Result<AsyncTextureHandle, ResourceError> {
        Err(ResourceError::AsyncNotSupported)
    }
}
```

---

## ResourceHandlerRegistry

```mermaid
flowchart TB
    subgraph Registry["资源处理器注册表"]
        MIME["MIME 类型映射<br/>image/jpeg → JpegHandler<br/>image/svg+xml → SvgHandler"]
        EXT["扩展名映射<br/>jpg → JpegHandler<br/>svg → SvgHandler"]
    end
    
    subgraph Handlers["资源处理器"]
        Jpeg["JpegHandler"]
        Png["PngHandler"]
        Svg["SvgHandler"]
        WebP["WebPHandler"]
    end
    
    Registry --> Handlers
```

```rust
/// 资源处理器注册表
pub struct ResourceHandlerRegistry {
    /// MIME 类型 -> 处理器
    by_mime: HashMap<String, Box<dyn ResourceHandler>>,
    /// 扩展名 -> 处理器
    by_ext: HashMap<String, Box<dyn ResourceHandler>>,
    /// 资源缓存
    cache: HashMap<PathBuf, TextureHandle>,
}

impl ResourceHandlerRegistry {
    /// 注册资源处理器
    pub fn register(&mut self, handler: Box<dyn ResourceHandler>) {
        for mime in handler.mime_types() {
            self.by_mime.insert(mime.to_string(), handler.clone());
        }
        for ext in handler.extensions() {
            self.by_ext.insert(ext.to_string(), handler.clone());
        }
    }
    
    /// 根据路径查找处理器
    pub fn find_by_path(&self, path: &Path) -> Option<&dyn ResourceHandler> {
        path.extension()
            .and_then(|e| self.by_ext.get(&e.to_string_lossy().to_lowercase()))
            .map(|h| h.as_ref())
    }
    
    /// 加载资源
    pub fn load(&mut self, source: &ImageSource) -> Result<TextureHandle, ResourceError> {
        // 检查缓存
        if let ImageSource::Path(path) = source {
            if let Some(texture) = self.cache.get(path) {
                return Ok(texture.clone());
            }
        }
        
        // 查找处理器
        let handler = match source {
            ImageSource::Path(path) => self.find_by_path(path),
            _ => None,
        }.ok_or(ResourceError::NoHandler)?;
        
        // 加载资源
        let texture = handler.load(source)?;
        
        // 缓存
        if let ImageSource::Path(path) = source {
            self.cache.insert(path.clone(), texture.clone());
        }
        
        Ok(texture)
    }
}
```

---

## 图片处理流程

```mermaid
sequenceDiagram
    participant MD as Markdown插件
    participant Core as 核心系统
    participant RR as 资源处理器注册表
    participant SVG as SVG插件
    participant Cache as 缓存
    
    Note over MD,Core: 阶段1：解析
    MD->>Core: Block::Image { source: "diagram.svg" }
    
    Note over Core,Cache: 阶段2：渲染时加载
    Core->>RR: load("diagram.svg")
    RR->>Cache: 检查缓存
    Cache-->>RR: 未命中
    RR->>RR: 查找处理器
    RR->>SVG: load(source)
    SVG->>SVG: 解析 SVG
    SVG->>SVG: 渲染为纹理
    SVG-->>RR: TextureHandle
    RR->>Cache: 存入缓存
    RR-->>Core: TextureHandle
    Core->>Core: 渲染图片
```

---

## 示例：SVG 处理器

```rust
struct SvgHandler;

impl ResourceHandler for SvgHandler {
    fn mime_types(&self) -> &[&str] {
        &["image/svg+xml"]
    }
    
    fn extensions(&self) -> &[&str] {
        &["svg"]
    }
    
    fn load(&self, source: &ImageSource) -> Result<TextureHandle, ResourceError> {
        let path = match source {
            ImageSource::Path(p) => p,
            _ => return Err(ResourceError::UnsupportedSource),
        };
        
        let svg_content = std::fs::read_to_string(path)
            .map_err(|e| ResourceError::Io(e.to_string()))?;
        
        // 解析 SVG 并渲染为纹理
        let texture = render_svg_to_texture(&svg_content)?;
        Ok(texture)
    }
}

fn render_svg_to_texture(svg: &str) -> Result<TextureHandle, ResourceError> {
    // 使用 resvg 或其他 SVG 渲染库
    // ...
}
```

---

## 示例：WebP 处理器

```rust
struct WebPHandler;

impl ResourceHandler for WebPHandler {
    fn mime_types(&self) -> &[&str] {
        &["image/webp"]
    }
    
    fn extensions(&self) -> &[&str] {
        &["webp"]
    }
    
    fn load(&self, source: &ImageSource) -> Result<TextureHandle, ResourceError> {
        let data = match source {
            ImageSource::Path(path) => std::fs::read(path)?,
            ImageSource::Data(d) => d.clone(),
            _ => return Err(ResourceError::UnsupportedSource),
        };
        
        // 解码 WebP
        let image = webp::decode(&data)?;
        let texture = create_texture(&image)?;
        Ok(texture)
    }
}
```

---

## 资源缓存机制

```rust
/// 资源缓存
pub struct ResourceCache {
    /// 纹理缓存
    textures: HashMap<PathBuf, (TextureHandle, Instant)>,
    /// 最大缓存数量
    max_entries: usize,
    /// 缓存过期时间（秒）
    ttl: u64,
}

impl ResourceCache {
    /// 获取缓存
    pub fn get(&self, path: &Path) -> Option<TextureHandle> {
        self.textures.get(path).and_then(|(texture, time)| {
            if time.elapsed().as_secs() < self.ttl {
                Some(texture.clone())
            } else {
                None
            }
        })
    }
    
    /// 存入缓存
    pub fn insert(&mut self, path: PathBuf, texture: TextureHandle) {
        // LRU 淘汰
        if self.textures.len() >= self.max_entries {
            self.evict_oldest();
        }
        self.textures.insert(path, (texture, Instant::now()));
    }
    
    /// 清理过期缓存
    pub fn cleanup(&mut self) {
        let now = Instant::now();
        self.textures.retain(|_, (_, time)| {
            now.duration_since(*time).as_secs() < self.ttl
        });
    }
}
```

---

## 相关文档

- [架构概览](overview.md)
- [插件系统](plugin.md)
- [渲染系统](render.md)
