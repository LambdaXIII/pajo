# 核心层设计

本文档描述 Pajo 主程序的核心层设计。

---

## 主程序三层架构

```mermaid
flowchart TB
    subgraph Pajo["Pajo 主程序"]
        Framework["框架层 Framework"]
        Engine["引擎层 Engine"]
        Orchestrator["协调层 Orchestrator"]
    end
    
    Framework --> Engine
    Engine --> Orchestrator
    Orchestrator --> Framework
```

---

## 框架层 (Framework)

提供基础设施，不处理业务逻辑。

### 窗口管理

- eframe/egui 集成
- 窗口生命周期管理
- 窗口配置（大小、标题等）

### 事件系统

- 事件定义
- 事件分发
- 事件订阅

### 主题系统

- 主题加载
- 样式查询
- 资源管理

### 配置管理

- 设置读写
- 默认值
- 验证

---

## 引擎层 (Engine)

核心能力引擎。

### 渲染引擎

- BlockRenderer 管理
- RenderContext 提供
- 绘制调度

### 布局引擎

- 虚拟化计算
- 视口管理

### 资源管理

- 图片缓存
- 字体管理

### 虚拟化

- 可见性计算
- 高度估算

---

## 协调层 (Orchestrator)

连接框架、引擎和插件。

### 插件生命周期

- 加载
- 初始化
- 启用/禁用
- 卸载

### 事件路由

- 用户输入 → 插件处理 → 界面更新

### 文档加载协调

- 文件读取 → 解析器选择 → Block 构建 → Renderer 创建

### 面板管理

- 侧边栏、底部栏、浮动面板的注册和布局

---

## 注册表机制

### 解析器注册表

```rust
/// 解析器注册表
pub struct ParserRegistry {
    /// 扩展名 -> 解析器
    by_extension: HashMap<String, Arc<dyn Parser>>,
}

impl ParserRegistry {
    /// 注册解析器
    pub fn register(&mut self, parser: Box<dyn Parser>);
    
    /// 根据扩展名查找解析器
    pub fn find(&self, extension: &str) -> Option<&dyn Parser>;
}
```

### 渲染器注册表

```rust
/// 渲染器注册表
pub struct RendererRegistry {
    /// block_type_id -> 按优先级排序的工厂列表
    factories: HashMap<String, Vec<Box<dyn BlockRendererFactory>>>,
}

impl RendererRegistry {
    /// 注册渲染器工厂
    pub fn register(&mut self, factory: Box<dyn BlockRendererFactory>);
    
    /// 为指定块创建渲染器
    pub fn create_renderer(&self, block: &dyn Block) -> Option<Box<dyn BlockRenderer>>;
}
```

### 资源处理器注册表

```rust
/// 资源处理器注册表
pub struct ResourceHandlerRegistry {
    /// MIME 类型 -> 处理器
    by_mime: HashMap<String, Box<dyn ResourceHandler>>,
    /// 扩展名 -> 处理器
    by_ext: HashMap<String, Box<dyn ResourceHandler>>,
}

impl ResourceHandlerRegistry {
    /// 注册资源处理器
    pub fn register(&mut self, handler: Box<dyn ResourceHandler>);
    
    /// 根据路径查找处理器
    pub fn find_by_path(&self, path: &Path) -> Option<&dyn ResourceHandler>;
}
```

---

## 内置插件

内置插件仅记录功能，不包含实现细节：

| 插件 | 功能 | 扩展点 |
|------|------|--------|
| Markdown Parser | 解析 .md 文件为 Block 序列 | Parser |
| 内置渲染器 | 渲染 heading/paragraph/code 等 | BlockRendererFactory |
| 批注插件 | 文本选择、批注创建、批注显示 | EventHandler, PanelProvider |
| 大纲面板 | 显示文档标题结构 | PanelProvider |
| 文件浏览 | 文件夹作为 Document 展示 | Parser, BlockRendererFactory |

---

## 相关文档

- [架构概览](overview.md)
- [数据模型](model.md)
- [渲染系统](render.md)
- [插件系统](plugin.md)
