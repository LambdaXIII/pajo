# 渲染器实现细节

本文档描述 Pajo 各类型 Block 渲染器的详细实现。

---

## 静态渲染器实现

### ParagraphRenderer

```
ParagraphRenderer 状态：
  block: ParagraphBlock
    - inlines: 行内内容列表
    - alignment: 对齐方式

render(context):
  处理对齐方式
  for inline in inlines:
    render_inline(inline, context)

render_inline(inline, context):
  match inline 类型:
    Text: context.label(text)
    Strong: 
      context.push_style(Bold)
      递归渲染子元素
      context.pop_style()
    Emphasis:
      context.push_style(Italic)
      递归渲染子元素
      context.pop_style()
    Code:
      context.push_style(CodeStyle)
      context.label(code)
      context.pop_style()
    Link:
      if context.link(text, url).clicked():
        context.emit_event(OpenLink(url))

estimate_height(width):
  return 计算换行后的行数 * line_height
```

### ListRenderer

```
ListRenderer 状态：
  block: ListBlock
    - items: 列表项列表
    - ordered: 是否有序
    - start_number: 起始编号

render(context):
  for i, item in enumerate(items):
    context.horizontal():
      // 渲染标记
      if ordered:
        marker = "{}.".format(start_number + i)
      else:
        marker = "•"
      context.label(marker)
      
      // 渲染内容
      context.indent(theme.list_indent()):
        render_child(item, context)

estimate_height(width):
  return sum(item.heights) + (items.count - 1) * gap
```

---

## 动画渲染器实现

### CodeRenderer

```
CodeRenderer 状态：
  block: CodeBlock
    - code: 代码内容
    - language: 语言标识
  folded: bool
  animation_progress: float  // 0.0 ~ 1.0
  copied: bool

render(context):
  // 头部（语言标签 + 折叠按钮）
  context.horizontal():
    context.label(language)
    if context.button(folded ? "▶" : "▼").clicked():
      folded = !folded
    if context.button("复制").clicked():
      context.emit_event(CopyToClipboard(code))
      copied = true

  // 代码内容（动画插值）
  if animation_progress > 0.0:
    height = content_height * animation_progress
    context.clip(height):
      context.code_block(code)

needs_update():
  return (folded && animation_progress > 0.0) ||
         (!folded && animation_progress < 1.0)

update():
  target = folded ? 0.0 : 1.0
  delta = 0.1  // 动画速度
  animation_progress = lerp(animation_progress, target, delta)

estimate_height(width):
  header = 32.0
  content = content_height * animation_progress
  return header + content
```

### QuoteRenderer

```
QuoteRenderer 状态：
  block: QuoteBlock
    - children: 子块列表
  folded: bool
  animation_progress: float

render(context):
  context.horizontal():
    context.vertical_line(theme.border_color(), 3.0)
    context.indent(8.0):
      // 折叠按钮
      if context.button(folded ? "▶" : "▼").clicked():
        folded = !folded
      
      // 子块（动画插值）
      if animation_progress > 0.0:
        for child in children:
          render_child(child, context)

needs_update():
  return 动画进行中

update():
  // 同 CodeRenderer

estimate_height(width):
  header = 24.0
  content = children_height * animation_progress
  return header + content
```

### ListItemRenderer

```
ListItemRenderer 状态：
  block: ListItemBlock
    - content: 内容块
    - children: 子列表项
    - marker: 标记类型
  checked: Option<bool>  // 任务列表

render(context):
  context.horizontal():
    // 任务列表复选框
    if checked is Some:
      if context.checkbox(checked).clicked():
        checked = !checked
        context.emit_event(TaskToggled(block.id, checked))
    
    // 标记
    context.label(marker_to_string(marker))
    
    // 内容
    context.indent(theme.list_indent()):
      render_block(content, context)
      
      // 子列表
      for child in children:
        render_block(child, context)

handle_event(event):
  if event is Click && hit_test(event.pos):
    // 处理点击事件
    return true
  return false
```

---

## 异步渲染器实现

### ImageRenderer

```
ImageRenderer 状态：
  block: ImageBlock
    - source: ImageSource
    - alt: 替代文本
  load_state: LoadState
    - Loading
    - Loaded(texture_id, size)
    - Failed(error)

render(context):
  match load_state:
    Loading:
      context.spinner()
      context.label("加载中...")
    
    Loaded(texture_id, size):
      // 计算显示尺寸（保持比例）
      display_size = calculate_display_size(size, context.available_width())
      
      if context.image(texture_id, display_size).clicked():
        context.emit_event(ImageClicked(block.id))
    
    Failed(error):
      context.label("❌ 图片加载失败")
      context.label(alt)

needs_update():
  return load_state is Loading

update():
  // 检查加载任务状态
  if loading_task.completed():
    result = loading_task.result()
    if result.success:
      load_state = Loaded(result.texture_id, result.size)
    else:
      load_state = Failed(result.error)

estimate_height(width):
  match load_state:
    Loading: return 100.0  // 占位高度
    Loaded(_, size): return calculate_height(size, width)
    Failed: return 50.0

handle_event(event):
  if event is ImageLoaded && event.id == block.id:
    load_state = Loaded(event.texture_id, event.size)
    return true
  return false
```

### TableRenderer

```
TableRenderer 状态：
  block: TableBlock
    - headers: 表头列表
    - rows: 数据行列表
    - alignments: 列对齐方式
  sort_column: Option<int>
  sort_ascending: bool
  hovered_row: Option<int>

render(context):
  context.table():
    // 表头
    context.header_row():
      for i, header in enumerate(headers):
        is_sorted = sort_column == i
        
        if context.header_cell(header, is_sorted).clicked():
          if sort_column == i:
            sort_ascending = !sort_ascending
          else:
            sort_column = i
            sort_ascending = true
        
        if is_sorted:
          icon = sort_ascending ? "▲" : "▼"
          context.label(icon)

    // 排序后的数据行
    sorted_rows = sort_rows(rows, sort_column, sort_ascending)
    
    for i, row in enumerate(sorted_rows):
      is_hovered = hovered_row == i
      
      context.row(is_hovered):
        for j, cell in enumerate(row):
          align = alignments[j]
          context.cell(cell, align)

needs_update():
  return false  // 表格不需要每帧更新

handle_event(event):
  if event is MouseMove:
    hovered_row = calculate_hovered_row(event.pos)
    return true
  return false

estimate_height(width):
  header_height = 32.0
  row_height = 24.0
  return header_height + rows.count * row_height
```

---

## 样式栈机制

```mermaid
flowchart TD
    A[Theme 默认样式] --> B[样式栈累积]
    B --> C[TextFormat 显式样式]
    C --> D[最终样式]

    subgraph Stack["样式栈操作"]
        E[push_style] --> F[应用嵌套格式]
        F --> G[pop_style]
        G --> H[退出嵌套格式]
    end
```

### Inline 类型处理

| Inline 类型 | 处理方式 |
|-------------|----------|
| Text | 直接渲染文本 |
| Strong | 推送粗体样式，递归渲染子元素 |
| Emphasis | 推送斜体样式，递归渲染子元素 |
| Strikethrough | 推送删除线样式，递归渲染子元素 |
| Code | 渲染为行内代码 |
| Link | 渲染为可点击链接 |
| Image | 渲染为行内图片 |
| LineBreak | 换行 |
| SoftBreak | 空格 |

---

## 渲染上下文扩展接口

```
RenderContext 扩展接口：

  // 样式控制
  push_style(style)       - 推送样式
  pop_style()             - 弹出样式
  current_style()         - 获取当前样式

  // 富文本渲染
  rich_text(text, style)  - 渲染富文本
  formatted_text(text, fmt) - 渲染格式化文本

  // 交互元素
  button(text)            - 渲染按钮
  link(text, target)      - 渲染链接
  checkbox(checked)       - 渲染复选框

  // 图片渲染
  image(source, alt)      - 渲染图片
  texture(id, size)       - 渲染纹理

  // 布局控制
  horizontal(contents)    - 水平布局
  vertical(contents)      - 垂直布局
  indent(amount, contents) - 缩进布局

  // 主题与配置
  theme()                 - 获取主题
  available_width()       - 获取可用宽度
```

---

**父文档**: [文档索引](../INDEX.md) > [实现指南](../INDEX.md#实现指南) > [渲染器设计](./renderer-design.md)

**相关文档**:
- [渲染器设计](./renderer-design.md) - 渲染器核心设计
- [渲染系统](../architecture/render-system.md) - 核心架构设计
- [数据模型](../architecture/data-model.md) - Block 和 Inline 定义
- [术语表](../reference/glossary.md) - 核心术语定义
