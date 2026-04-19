# Pajo 渲染器架构设计（最终版）

**日期**: 2026-04-19  
**主题**: BlockRenderer 架构设计与实现方案  
**状态**: 讨论完成，待实现

---

## 一、架构概述

### 1.1 核心设计

```
文档加载
    ↓
为每个 Block 创建独立的 Renderer 实例
    ↓
每帧执行：
    ├── update() → 所有 Renderer（无论是否在视口内）
    └── render() → 仅视口内的 Renderer
```

### 1.2 关键组件

| 组件 | 职责 | 生命周期 |
|------|------|----------|
| `Block` | 数据载体（纯数据结构） | 与文档相同 |
| `BlockRenderer` | 渲染逻辑 + 状态管理 | 与文档相同 |
| `RenderContext` | 绘制接口（简化版） | 每帧创建 |
| `RendererManager` | 管理所有 Renderer 实例 | 应用生命周期 |

---

## 二、详细设计

### 2.1 BlockRenderer Trait

```rust
/// 块渲染器 - 每个 Block 对应一个实例
pub trait BlockRenderer: Send {
    /// 创建时初始化
    fn new(block: &Block) -> Self where Self: Sized;
    
    /// 渲染到屏幕（仅在视口内时调用）
    fn render(&mut self, ctx: &mut dyn RenderContext);
    
    /// 是否需要持续更新
    fn needs_update(&self) -> bool { false }
    
    /// 每帧更新（无论是否在视口内都调用）
    /// 用于：动画、异步任务、状态同步等
    fn update(&mut self) {}
    
    /// 估计高度（用于虚拟化计算）
    fn estimate_height(&self, available_width: f32) -> f32;
}
```

### 2.2 RenderContext Trait（简化版）

```rust
/// 渲染上下文 - 提供基础绘制能力
pub trait RenderContext {
    /// 基础绘制
    fn label(&mut self, text: &str);
    fn image(&mut self, data: &ImageData);
    fn button(&mut self, text: &str) -> ButtonResponse;
    
    /// 布局信息（只读）
    fn available_width(&self) -> f32;
    fn theme(&self) -> &dyn Theme;
    
    /// 事件处理
    fn emit_event(&self, event: UIEvent);
}
```

### 2.3 RendererManager

```rust
/// 管理所有 Block 的 Renderer 实例
pub struct RendererManager {
    /// Block ID → Renderer 实例（文档加载时一次性创建）
    renderers: HashMap<BlockId, Box<dyn BlockRenderer>>,
    
    /// 当前视口可见的 Block ID 列表
    visible_ids: Vec<BlockId>,
}

impl RendererManager {
    /// 文档加载时：为每个 Block 创建 Renderer
    pub fn load_document(&mut self, doc: &Document) {
        for block in &doc.blocks {
            let renderer = create_renderer(block);
            self.renderers.insert(block.id, renderer);
        }
    }
    
    /// 每帧更新：所有 Renderer（支持异步任务）
    pub fn update_all(&mut self) {
        for renderer in self.renderers.values_mut() {
            if renderer.needs_update() {
                renderer.update();
            }
        }
    }
    
    /// 每帧渲染：仅视口内的 Renderer
    pub fn render_viewport(&mut self, ctx: &mut dyn RenderContext) {
        for id in &self.visible_ids {
            if let Some(renderer) = self.renderers.get_mut(id) {
                renderer.render(ctx);
            }
        }
    }
    
    /// 滚动时更新视口
    pub fn on_scroll(&mut self, new_range: Range<usize>, blocks: &[Block]) {
        self.visible_ids = blocks[new_range]
            .iter()
            .map(|b| b.id)
            .collect();
    }
}
```

---

## 三、设计决策与原因

### 3.1 每个 Block 一个 Renderer 实例

**决策**: 为每个 Block 创建独立的 Renderer 实例，生命周期与文档相同。

**原因**:
1. **状态隔离**: 每个 Block 的状态独立管理，避免 HashMap<BlockId, State> 的复杂性
2. **自然所有权**: 符合 Rust 所有权模型，避免共享状态的生命周期问题
3. **扩展性**: 第三方开发者可以简单地为自己的 Block 类型实现 Renderer
4. **并行潜力**: 每个 Renderer 实例可以独立更新，便于未来并行化

**权衡**:
- 内存开销: 文档有 10,000 个 Block 时，有 10,000 个 Renderer 实例
- 缓解: Renderer 实例通常很小（几个指针大小），且可以惰性创建

### 3.2 视口外不渲染但继续更新

**决策**: 视口外的 Block 不调用 `render()`，但仍然调用 `update()`。

**原因**:
1. **性能**: 避免绘制不可见内容，减少 GPU 负载
2. **功能完整性**: GIF 动画、异步加载等任务在后台继续执行
3. **用户体验**: 滚动回来时内容已准备就绪，无需等待加载

**示例场景**:
- GIF 动画块: 视口外继续解码帧，视口内直接显示当前帧
- 网页摘要块: 视口外继续异步加载，加载完成后立即显示

### 3.3 简化 RenderContext

**决策**: 保留 RenderContext 但大幅简化，直接暴露 egui 的基础能力。

**原因**:
1. **解耦**: 插件不直接依赖 egui 类型，便于测试和 mock
2. **类型组织**: 统一渲染接口，便于文档和工具链支持
3. **未来扩展**: 保留替换底层 GUI 框架的可能性

**权衡**:
- 如果确定永远使用 egui，可以直接传入 `&mut egui::Ui`
- 当前保留一层薄封装，保持架构灵活性

### 3.4 暂不封装高层 API

**决策**: 先实现底层 trait，暂不提供声明式/组合式 API。

**原因**:
1. **务实**: 先满足内置渲染器需求，发现重复模式后再抽象
2. **避免过度设计**: 不了解实际使用场景时，高层抽象容易偏离需求
3. **迭代优化**: 根据第三方开发者反馈，按需添加便捷 API

---

## 四、实现示例

### 4.1 简单文本块

```rust
pub struct ParagraphRenderer {
    content: String,
}

impl BlockRenderer for ParagraphRenderer {
    fn new(block: &Block) -> Self {
        Self {
            content: block.data::<ParagraphData>().content.clone(),
        }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        ctx.label(&self.content);
    }
    
    fn estimate_height(&self, available_width: f32) -> f32 {
        // 根据文本长度和宽度计算行数
        let lines = self.content.len() as f32 / (available_width / 8.0);
        lines * 16.0  // 每行 16px
    }
}
```

### 4.2 GIF 动画块

```rust
pub struct GifRenderer {
    decoder: GifDecoder,
    current_frame: usize,
    last_update: Instant,
}

impl BlockRenderer for GifRenderer {
    fn new(block: &Block) -> Self {
        Self {
            decoder: GifDecoder::new(&block.data::<ImageData>().bytes),
            current_frame: 0,
            last_update: Instant::now(),
        }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        let frame = self.decoder.get_frame(self.current_frame);
        ctx.image(frame);
    }
    
    fn needs_update(&self) -> bool { true }
    
    fn update(&mut self) {
        // 无论是否在视口内，都继续解码下一帧
        let now = Instant::now();
        if now - self.last_update >= self.decoder.frame_delay() {
            self.current_frame = (self.current_frame + 1) % self.decoder.frame_count();
            self.last_update = now;
        }
    }
    
    fn estimate_height(&self, _available_width: f32) -> f32 {
        self.decoder.height() as f32
    }
}
```

### 4.3 可折叠 YAML Frontmatter 块

```rust
pub struct YAMLFrontmatterRenderer {
    data: HashMap<String, String>,
    expanded: bool,
    animation_progress: f32,
}

impl BlockRenderer for YAMLFrontmatterRenderer {
    fn new(block: &Block) -> Self {
        Self {
            data: block.data::<YAMLData>().fields.clone(),
            expanded: false,
            animation_progress: 0.0,
        }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        // 折叠/展开按钮
        let button_text = if self.expanded { "▼ YAML" } else { "▶ YAML" };
        if ctx.button(button_text).clicked() {
            self.expanded = !self.expanded;
        }
        
        // 动画插值
        if self.expanded {
            self.animation_progress = (self.animation_progress + 0.1).min(1.0);
        } else {
            self.animation_progress = (self.animation_progress - 0.1).max(0.0);
        }
        
        // 根据动画进度渲染内容
        if self.animation_progress > 0.0 {
            ctx.push_clip_height(self.content_height() * self.animation_progress);
            for (key, value) in &self.data {
                ctx.label(&format!("{}: {}", key, value));
            }
            ctx.pop_clip();
        }
    }
    
    fn needs_update(&self) -> bool {
        // 动画进行中需要持续重绘
        (self.expanded && self.animation_progress < 1.0) ||
        (!self.expanded && self.animation_progress > 0.0)
    }
    
    fn estimate_height(&self, _available_width: f32) -> f32 {
        let header_height = 24.0;
        let content_height = if self.expanded || self.animation_progress > 0.0 {
            self.data.len() as f32 * 20.0 * self.animation_progress
        } else {
            0.0
        };
        header_height + content_height
    }
}
```

### 4.4 异步加载的网页摘要块

```rust
pub struct WebSummaryRenderer {
    state: Arc<Mutex<LoadState>>,
    _task: Option<JoinHandle<()>>,
}

enum LoadState {
    Loading,
    Loaded(String),
    Error(String),
}

impl BlockRenderer for WebSummaryRenderer {
    fn new(block: &Block) -> Self {
        let state = Arc::new(Mutex::new(LoadState::Loading));
        let url = block.data::<String>().clone();
        let state_clone = state.clone();
        
        // 启动异步任务（无论是否在视口内都加载）
        let task = tokio::spawn(async move {
            match fetch_url(&url).await {
                Ok(content) => *state_clone.lock().unwrap() = LoadState::Loaded(content),
                Err(e) => *state_clone.lock().unwrap() = LoadState::Error(e.to_string()),
            }
        });
        
        Self { state, _task: Some(task) }
    }
    
    fn render(&mut self, ctx: &mut dyn RenderContext) {
        match *self.state.lock().unwrap() {
            LoadState::Loading => ctx.label("加载中..."),
            LoadState::Loaded(ref content) => ctx.label(content),
            LoadState::Error(ref e) => ctx.label(&format!("错误: {}", e)),
        }
    }
    
    fn needs_update(&self) -> bool {
        // 加载完成前需要持续检查状态
        matches!(*self.state.lock().unwrap(), LoadState::Loading)
    }
    
    fn estimate_height(&self, _available_width: f32) -> f32 {
        100.0  // 预估高度，加载完成后可能需要调整
    }
}
```

---

## 五、可能的改进方向

### 5.1 短期改进（实现内置渲染器过程中）

1. **组件库**: 发现重复 UI 模式（Header、Body、Button 等）后，提取可复用组件
2. **工具函数**: 提供计算文本高度、处理换行等常用工具
3. **主题系统细化**: 定义更完整的主题接口（颜色、字体、间距等）

### 5.2 中期改进（有第三方开发者反馈后）

1. **声明式 API**: 提供宏或模板，简化简单 Block 的渲染实现
   ```rust
   #[derive(Block, DefaultRender)]
   struct QuoteBlock { ... }
   ```

2. **组合式 API**: 提供预置组件，支持组合构建界面
   ```rust
   Component::new()
       .with(Header::new(&self.title))
       .with(Body::new(&self.content))
       .render(ctx);
   ```

3. **调试工具**: 提供 Renderer 性能分析、状态检查等工具

### 5.3 长期改进（性能优化）

1. **并行渲染**: 视口内的 Renderer 并行执行 `render()`（CPU 密集型任务）
2. **渲染缓存**: 静态内容缓存为纹理，避免每帧重绘
3. **智能更新**: 只有状态变更的 Renderer 才需要重绘
4. **分层渲染**: 文本层、图片层、交互层分离，优化绘制顺序

### 5.4 架构演进可能

| 当前 | 演进方向 | 触发条件 |
|------|----------|----------|
| 每个 Block 一个 Renderer | 视口内才创建 Renderer | 内存压力成为瓶颈 |
| 单线程渲染 | 多线程并行 | CPU 成为瓶颈 |
| 即时模式 (egui) | 保留模式 (自定义) | 需要更精细的绘制控制 |
| 简化 RenderContext | 直接暴露 egui | 确定永远使用 egui |

---

## 六、与之前设计的对比

### 6.1 放弃的方案

| 方案 | 放弃原因 |
|------|----------|
| 单例 Renderer + HashMap 状态 | 状态管理复杂，不符合 Rust 所有权模型 |
| 视口外销毁 Renderer 实例 | 状态丢失问题，恢复逻辑复杂 |
| Renderer 完全无状态 | 无法支持动画、异步任务等场景 |
| 每个 Block 一个 Context | Context 应该是绘制工具，不是状态载体 |

### 6.2 关键转变

1. **从"单例 Renderer"到"每个 Block 一个 Renderer"**: 简化状态管理，提高扩展性
2. **从"视口外销毁"到"视口外不渲染但继续更新"**: 平衡性能与功能完整性
3. **从"完全无状态"到"实例管理自己的状态"**: 支持复杂交互场景
4. **从"提前封装高层 API"到"按需迭代"**: 避免过度设计，保持务实

---

## 七、参考文档

- [Block-Inline 架构讨论](block-renderer-architecture-2026-04-19.md)
- [渲染系统架构](../architecture/render.md)
- [核心层设计](../architecture/core.md)
- [数据模型](../architecture/model.md)

---

## 八、待办事项

- [ ] 实现 `BlockRenderer` trait 定义
- [ ] 实现 `RenderContext` trait 定义
- [ ] 实现 `RendererManager`
- [ ] 实现内置渲染器：Heading、Paragraph、Code、Quote、List、Table、Image、Divider
- [ ] 实现复杂渲染器：Collapsible、Attachment、GIF、WebSummary（用于验证架构）
- [ ] 性能测试：大文档（10,000+ Block）渲染性能
- [ ] 编写第三方开发者文档和示例

---

**结论**: 本架构在性能（视口外不渲染）、功能（异步任务继续执行）、扩展性（每个 Block 独立 Renderer）之间取得了平衡，同时保持了实现的简洁性。
