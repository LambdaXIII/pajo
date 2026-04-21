# 渲染系统

本文档描述 Pajo 渲染系统的核心架构设计。各类型 Block 渲染器的详细实现见 [渲染器设计](../implementation/renderer-design.md)。

---

## 架构概览

```mermaid
flowchart TD
    subgraph 文档生命周期
        Load["文档加载"] --> Create["为每个 Block 创建 Renderer 实例"]
        Create --> Ready["渲染就绪"]
    end

    subgraph 帧循环
        Ready --> Frame["每帧执行"]
        Frame --> Update["update() 所有 Renderer"]
        Frame --> Render["render() 仅视口内 Renderer"]
        Update --> Frame
        Render --> Frame
    end

    style Update fill:#e1f5fe
    style Render fill:#e8f5e9
```

---

## 核心组件

### 组件职责

| 组件 | 职责 | 生命周期 |
|------|------|----------|
| Block | 数据载体，纯数据结构 | 与文档相同 |
| BlockRenderer | 渲染逻辑与状态管理 | 与文档相同 |
| RenderContext | 绘制接口抽象 | 每帧创建 |
| RendererManager | 管理所有 Renderer 实例 | 应用生命周期 |
| BlockRendererFactory | 创建特定类型 Renderer | 应用生命周期 |

### 组件关系

```mermaid
flowchart LR
    subgraph 数据层
        B[Block]
    end

    subgraph 渲染层
        RM[RendererManager]
        F[BlockRendererFactory]
        R[BlockRenderer]
        RC[RenderContext]
    end

    B --> |创建| F
    F --> |实例化| R
    R --> |持有状态| R
    RM --> |管理| R
    R --> |调用| RC
```

---

## BlockRenderer 接口

每个 Block 对应一个 Renderer 实例，负责该 Block 的渲染逻辑和状态管理。

### 接口定义

```
BlockRenderer 接口：
  render(context)        - 渲染到屏幕，仅在视口内调用
  needs_update()         - 是否需要每帧更新
  update()               - 每帧更新，视口外也调用
  estimate_height(width) - 预估高度，用于虚拟化
```

### 设计要点

| 方法 | 调用时机 | 用途 |
|------|----------|------|
| render | 仅视口内 | 绘制内容到屏幕 |
| needs_update | 每帧检查 | 判断是否需要更新 |
| update | 每帧（包括视口外） | 动画、异步任务、状态同步 |
| estimate_height | 布局计算 | 虚拟化滚动高度预估 |

### 实例创建机制

Renderer 实例通过工厂模式创建，而非直接构造：

```
文档加载流程：
  1. 遍历所有 Block
  2. 根据 Block 类型查找对应 Factory
  3. 调用 Factory.create(block) 创建 Renderer
  4. 注册到 RendererManager
```

---

## RenderContext 接口

渲染上下文提供基础绘制能力，是对底层 GUI 框架的抽象。

### 接口定义

```
RenderContext 接口：
  // 基础绘制
  label(text)            - 渲染文本
  image(data)            - 渲染图片
  button(text)           - 渲染按钮，返回交互状态

  // 样式控制
  push_style(style)      - 推送样式（粗体、斜体等）
  pop_style()            - 弹出样式

  // 布局信息
  available_width()      - 获取可用宽度
  theme()                - 获取当前主题

  // 事件
  emit_event(event)      - 触发事件
```

### 设计原理

| 方法类别 | 说明 |
|----------|------|
| 基础绘制 | 文本、图片、按钮等基本元素 |
| 样式控制 | 支持嵌套的样式栈机制 |
| 布局信息 | 只读访问当前布局约束 |
| 事件 | 向上层传递用户交互事件 |

---

## RendererManager

管理所有 Block 的 Renderer 实例，协调渲染流程。

### 核心职责

```
RendererManager 职责：
  load_document(doc)       - 文档加载时创建所有 Renderer
  update_all()             - 每帧更新所有 Renderer
  render_viewport(ctx)     - 每帧渲染视口内 Renderer
  on_scroll(range, blocks) - 滚动时更新可见 Block 列表
```

### 状态管理

```mermaid
flowchart TD
    subgraph RendererManager 状态
        A["renderers: Map<BlockId, Renderer>"]
        B["visible_ids: List<BlockId>"]
    end

    subgraph 更新流程
        C[滚动事件] --> D[计算可见范围]
        D --> E[更新 visible_ids]
        E --> F[仅渲染可见块]
    end

    A --> F
    B --> F
```

---

## BlockRendererFactory

工厂接口，用于创建特定类型 Block 的 Renderer。

### 接口定义

```
BlockRendererFactory 接口：
  block_type_id()     - 支持的块类型标识符
  priority()          - 优先级（数值越大越高）
  create(block)       - 创建 Renderer 实例
```

### 注册与查找

```
工厂注册流程：
  1. 插件启动时注册 Factory
  2. 按 block_type_id 分组
  3. 同类型按 priority 排序
  4. 创建时选择最高优先级 Factory
```

---

## 渲染流程

### 帧循环

```mermaid
sequenceDiagram
    participant App as 应用
    participant RM as RendererManager
    participant R as Renderer
    participant RC as RenderContext

    loop 每帧
        App->>RM: update_all()
        loop 所有 Renderer
            RM->>R: needs_update()?
            alt 需要更新
                RM->>R: update()
            end
        end

        App->>RM: render_viewport(ctx)
        loop 视口内 Renderer
            RM->>R: render(ctx)
            R->>RC: 绘制操作
        end
    end
```

### 视口外更新机制

视口外的 Block 不调用 `render()`，但仍然调用 `update()`。

**设计原因**：

| 原因 | 说明 |
|------|------|
| 性能 | 避免绘制不可见内容，减少 GPU 负载 |
| 功能完整性 | GIF 动画、异步加载等任务在后台继续执行 |
| 用户体验 | 滚动回来时内容已准备就绪 |

**典型场景**：

- GIF 动画：视口外继续解码帧，视口内直接显示当前帧
- 异步加载：视口外继续加载，加载完成后立即显示
- 状态同步：后台任务持续运行，保持数据一致性

---

## 内置渲染器

### 渲染器分类

| 类型 | 渲染器 | 特点 |
|------|--------|------|
| 静态 | HeadingRenderer, ParagraphRenderer, ThematicBreakRenderer | 无状态，needs_update 返回 false |
| 动画 | CodeRenderer, QuoteRenderer, ListItemRenderer | 有动画状态，动画期间需要更新 |
| 异步 | ImageRenderer, TableRenderer | 有加载/排序状态，需要异步处理 |

### 静态渲染器

无状态渲染器，内容不变化，仅需实现 `render()` 和 `estimate_height()`。

**示例**：
- HeadingRenderer - 标题渲染
- ParagraphRenderer - 段落渲染
- ThematicBreakRenderer - 分隔线渲染

### 动画渲染器

有状态渲染器，支持折叠、展开等动画效果。

**示例**：
- CodeRenderer - 代码块折叠动画
- QuoteRenderer - 引用块折叠动画
- ListItemRenderer - 任务列表勾选动画

### 异步渲染器

支持异步加载和交互操作的渲染器。

**示例**：
- ImageRenderer - 图片异步加载
- TableRenderer - 表格排序交互

---

## 性能优化策略

### 虚拟化滚动

```mermaid
flowchart LR
    A[预估高度] --> B[构建偏移映射]
    B --> C[二分查找可见块]
    C --> D[仅渲染可见块]
```

**实现要点**：
- 预估每个 Block 高度
- 构建 Y 偏移映射表
- 根据滚动位置二分查找可见范围
- 仅渲染可见 Block

### 高度缓存

```
HeightCache 结构：
  cache: Map<BlockId, (width, height)>

  get(block_id, width)  - 获取缓存高度
  invalidate(block_id)  - 失效单个缓存
  invalidate_all()      - 失效所有缓存
```

### 增量更新

```
增量更新策略：
  dirty_blocks: Set<BlockId>

  mark_dirty(block_id)  - 标记脏块
  render_viewport()     - 仅重绘脏块
```

---

## 相关文档

- [渲染器设计](../implementation/renderer-design.md) - 各类型 Block 渲染器详细设计
- [数据模型](model.md) - Block 和 Inline 定义
- [插件系统](plugin.md) - 插件扩展机制
- [架构概览](overview.md) - 整体架构
