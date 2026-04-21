# 渲染器设计

本文档描述 Pajo 渲染器的核心设计，包括分类、架构和性能优化策略。

---

## 渲染器分类

```mermaid
flowchart LR
    subgraph Static["静态渲染器"]
        H[HeadingRenderer]
        P[ParagraphRenderer]
        L[ListRenderer]
        T[ThematicBreakRenderer]
    end

    subgraph Animated["动画渲染器"]
        C[CodeRenderer]
        Q[QuoteRenderer]
        LI[ListItemRenderer]
    end

    subgraph Async["异步渲染器"]
        I[ImageRenderer]
        TB[TableRenderer]
    end

    Static --> |needs_update: false| Render[仅渲染]
    Animated --> |动画期间| Update[更新 + 渲染]
    Async --> |加载/排序| Update
```

### 分类说明

| 类型 | 特点 | needs_update 场景 |
|------|------|------------------|
| 静态渲染器 | 无状态，内容不变化 | 始终返回 false |
| 动画渲染器 | 有动画状态，支持折叠/展开 | 动画进行期间返回 true |
| 异步渲染器 | 有加载/排序状态 | 加载或排序期间返回 true |

---

## 核心概念

### 渲染器接口

```
BlockRenderer 接口:
  render(context: RenderContext)     - 渲染块内容
  needs_update() -> bool             - 是否需要更新
  update()                           - 更新状态
  estimate_height(width) -> float    - 预估高度
  handle_event(event) -> bool        - 处理事件
```

### 渲染上下文

```
RenderContext 核心接口:
  push_style(style)       - 推送样式
  pop_style()             - 弹出样式
  label(text)             - 渲染文本标签
  button(text)            - 渲染按钮
  link(text, target)      - 渲染链接
  image(source, alt)      - 渲染图片
  horizontal(contents)    - 水平布局
  vertical(contents)      - 垂直布局
```

---

## 静态渲染器

### HeadingRenderer

**用途**：渲染标题块，支持 1-6 级标题。

**状态**：无状态。

**设计要点**：
- 根据 level 调整字体大小
- 应用主题定义的标题间距
- 渲染 Inline 内容

```
render(context):
  font_size = 根据 level 计算
  context.push_style(FontSize(font_size))
  渲染 inlines
  context.pop_style()
```

### ParagraphRenderer

**用途**：渲染段落块，处理文本换行。

**状态**：无状态。

**设计要点**：
- 处理 Inline 嵌套样式
- 支持文本对齐
- 计算多行文本高度

### ListRenderer

**用途**：渲染列表块，支持有序/无序列表。

**状态**：无状态。

**设计要点**：
- 根据类型渲染标记（数字/圆点）
- 计算缩进
- 递归渲染子项

### ThematicBreakRenderer

**用途**：渲染分隔线。

**状态**：无状态。

---

## 动画渲染器

### CodeRenderer

**用途**：渲染代码块，支持折叠和复制。

**状态**：折叠状态、动画进度、复制状态。

**设计要点**：
- 折叠动画使用插值
- 代码内容保持原始格式
- 支持语法高亮（通过插件）

### QuoteRenderer

**用途**：渲染引用块，支持折叠动画。

**状态**：折叠状态、动画进度。

**设计要点**：
- 左侧竖线标识引用
- 折叠按钮控制展开
- 子块高度动画插值

### ListItemRenderer

**用途**：渲染列表项，支持任务列表。

**状态**：勾选状态（任务列表）。

**设计要点**：
- 复选框交互
- 嵌套列表渲染

---

## 异步渲染器

### ImageRenderer

**用途**：渲染图片块，支持异步加载。

**状态**：加载状态、图片数据。

**设计要点**：
- 异步加载图片资源
- 加载期间显示占位符
- 支持点击缩放

### TableRenderer

**用途**：渲染表格块，支持排序。

**状态**：排序列、排序方向、悬停行。

**设计要点**：
- 表头点击排序
- 列宽自适应
- 行悬停高亮

---

## 状态管理

### 状态分类

```mermaid
flowchart LR
    subgraph Persistent["持久状态"]
        A[折叠状态]
        B[任务列表勾选]
        C[表格排序]
    end

    subgraph Temporary["临时状态"]
        D[图片加载状态]
        E[动画进度]
        F[悬停状态]
    end

    subgraph Cached["缓存状态"]
        G[高度缓存]
        H[纹理缓存]
    end
```

### 状态管理策略

| 状态类型 | 存储位置 | 生命周期 | 持久化 |
|---------|---------|---------|--------|
| 折叠状态 | Renderer 内部 | 文档生命周期 | 否 |
| 任务勾选 | Renderer 内部 | 文档生命周期 | 可选 |
| 表格排序 | Renderer 内部 | 文档生命周期 | 否 |
| 图片加载 | Renderer 内部 | 加载完成 | 否 |
| 动画进度 | Renderer 内部 | 动画结束 | 否 |
| 高度缓存 | HeightCache | 直到失效 | 否 |
| 纹理缓存 | TextureCache | 直到失效 | 否 |

---

## 性能优化

### 虚拟化滚动

```mermaid
flowchart TD
    A[预估高度] --> B[构建偏移映射]
    B --> C[二分查找可见块]
    C --> D[仅渲染可见块]

    subgraph ViewportTracker
        E["offset_map: 偏移列表"]
        F["viewport_range: 视口范围"]
        G["visible_range: 可见块范围"]
    end
```

**实现要点**：
- 构建每个 Block 的 Y 偏移映射
- 根据滚动位置二分查找可见范围
- 仅渲染可见 Block

### 高度缓存

```
HeightCache 结构：
  cache: Map<BlockId, (width, height)>

缓存策略：
  - 渲染后缓存实际高度
  - 宽度变化时失效
  - 内容变化时失效
```

### 异步图片加载

```
ImageLoader 结构：
  tasks: Map<String, Task>
  states: Map<String, LoadState>

加载流程：
  1. 检查缓存
  2. 启动异步任务
  3. 更新加载状态
  4. 渲染时检查状态
```

---

## 主题系统

### Theme 接口

```
Theme 接口：

  // 间距
  paragraph_gap()   - 段落间距
  heading_gap()     - 标题间距
  list_indent()     - 列表缩进
  code_padding()    - 代码块内边距

  // 颜色
  text_color()          - 主文本颜色
  text_secondary_color() - 次要文本颜色
  border_color()        - 边框颜色
  surface_color()       - 表面颜色
  background_color()    - 背景颜色

  // 圆角
  code_rounding()   - 代码块圆角
  table_rounding()  - 表格圆角

  // 字体
  font_size()       - 基础字体大小
  line_height()     - 行高
```

### 样式继承

```mermaid
flowchart TD
    A[Theme 默认] --> B[Block 样式]
    B --> C[Inline 样式]
    C --> D[最终渲染]

    subgraph Inheritance["继承规则"]
        E[Theme 定义基础值]
        F[Block 可覆盖]
        G[Inline 可再次覆盖]
    end
```

---

## 详细实现

各渲染器的详细实现请参考：

- [渲染器实现细节](./renderer-impl-details.md) - 9种渲染器的完整实现

---

**父文档**: [文档索引](../INDEX.md) > [实现指南](../INDEX.md#实现指南)

**相关文档**:
- [渲染系统](../architecture/render-system.md) - 核心架构设计
- [数据模型](../architecture/data-model.md) - Block 和 Inline 定义
- [Block 类型设计](./block-types.md) - 内置 Block 类型
- [Inline 类型设计](./inline-types.md) - Inline 类型详解
- [术语表](../reference/glossary.md) - 核心术语定义
