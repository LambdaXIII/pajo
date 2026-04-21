# 用户场景

本文档描述 Pajo 的典型使用场景，帮助理解系统的设计目标。

---

## 阅读场景

### 多文件拼接阅读

**场景**：用户打开一个文件夹，选择多个文件进行拼接阅读。

**流程**：

```mermaid
sequenceDiagram
    participant 用户
    participant 文件列表
    participant 阅读区域
    participant 大纲面板

    用户->>文件列表: 打开文件夹
    文件列表->>阅读区域: 显示文件树
    用户->>文件列表: 选择多个文件
    文件列表->>阅读区域: 按排序顺序拼接内容
    阅读区域->>大纲面板: 整合所有文件大纲
    大纲面板->>用户: 显示统一导航结构
```

**关键设计**：

- 文件列表按标题字母排序（非选择顺序）
- 文件之间自动添加视觉分隔
- 大纲整合所有文件的结构
- 每个 Block 携带 SourceInfo，可追溯到原始文件

### 大纲导航

**场景**：用户通过大纲快速定位到文档的特定章节。

**流程**：

1. 用户打开大纲面板
2. 大纲面板显示文档的标题结构
3. 用户点击大纲项
4. 阅读区域自动滚动/翻页到对应位置

**关键设计**：

- Block 提供 `heading_level()` 方法
- 大纲面板通过 `PanelProvider` 接口实现
- 点击事件通过 `EventHandler` 处理
- 定位使用 Block 的位置信息

### 全文搜索

**场景**：用户在当前阅读区域搜索特定内容。

**功能**：

- 搜索范围：当前阅读区域的所有内容
- 搜索方式：普通文本、大小写敏感、Glob 模式、正则表达式
- 格式过滤：可限定搜索范围（标题、加粗、链接、代码等）
- 结果高亮：搜索结果高亮显示，支持快速跳转

**关键设计**：

- 搜索插件通过 `PanelProvider` 提供搜索面板
- 通过 `EventHandler` 处理搜索交互
- 搜索结果通过 Block 和 Inline 定位

---

## 批注场景

### 文本选择

**场景**：用户选择文本内容进行批注。

**选择模式**：

| 模式 | 操作方式 | 适用场景 |
|------|----------|----------|
| 文本模式 | 鼠标拖拽选择文字流 | 段落、句子级批注 |
| 元素模式 | 鼠标悬停显示虚线框，点击选择 | 图片、表格、代码块等元素 |

**关键设计**：

- 文本选择基于 Inline 结构
- 元素选择基于 Block 边界
- 选择结果通过 `UserEvent::TextSelect` 传递

### 批注创建

**场景**：用户为选中的内容添加批注。

**流程**：

```mermaid
sequenceDiagram
    participant 用户
    participant 阅读区域
    participant 批注泡泡
    participant 批注栏

    用户->>阅读区域: 选择内容
    阅读区域->>批注泡泡: 弹出输入泡泡
    用户->>批注泡泡: 输入批注内容
    批注泡泡->>批注栏: 显示批注块
    批注栏->>批注栏: 保存到 .pajo 文件
```

**输入模式**：

- **自由文本**：直接输入批注内容
- **预置意见**：从预设列表中选择（10 个固定栏位）

**关键设计**：

- 批注使用 SourceInfo（file + line_range）定位
- 批注存储在独立的 `.pajo` 文件中
- 批注文件包含原始文件路径和修改时间戳

### 批注管理

**场景**：用户查看和编辑已有的批注。

**功能**：

- 批注展示：被批注内容高亮显示，批注栏显示批注块
- 对齐方式：批注块尽量与对应正文内容垂直对齐
- 交互：点击批注块，正文自动定位；批注块可折叠/展开
- 编辑：点击批注块进入编辑模式，支持修改和删除

**关键设计**：

- 批注插件通过 `PanelProvider` 提供批注栏
- 批注变更实时同步到 `.pajo` 文件
- 多文件批注分别存储在对应的 `.pajo` 文件中

---

## 审阅场景

### 命令行审阅

**场景**：用户通过命令行启动审阅模式，添加批注并输出结果。

**启动方式**：

```bash
pajo doc.md --review
```

**流程**：

```mermaid
sequenceDiagram
    participant CLI
    participant Pajo
    participant 用户

    CLI->>Pajo: 启动审阅模式
    Pajo->>用户: 显示文档和批注界面
    用户->>Pajo: 添加批注
    用户->>Pajo: 点击"通过"或"反馈"
    Pajo->>CLI: 输出 XML 到 stdout
    Pajo->>Pajo: 退出程序
```

**关键设计**：

- 批注插件通过 `CliExtension` 接口扩展命令行
- 审阅模式不自动保存 `.pajo` 文件
- 输出格式为 XML，便于程序解析

### 批注输出

**输出格式**：

```xml
<pajo version="1.0" review="true">
    <approved>true</approved>
    <annotations>
        <annotation>
            <file>doc.md</file>
            <line_range>10-15</line_range>
            <content>这段内容需要修改</content>
        </annotation>
    </annotations>
</pajo>
```

**字段说明**：

| 字段 | 说明 |
|------|------|
| approved | 是否通过审阅 |
| file | 批注对应的原始文件 |
| line_range | 批注对应的行号范围 |
| content | 批注内容 |

---

## 场景与概念映射

| 场景 | 核心概念 | 关键接口 |
|------|----------|----------|
| 多文件拼接 | Document、SourceInfo | Parser、FileWatcher |
| 大纲导航 | Block、heading_level | PanelProvider、NavigationProvider |
| 全文搜索 | Block、Inline | PanelProvider、EventHandler |
| 批注创建 | SourceInfo | EventHandler、PanelProvider |
| 批注管理 | SourceInfo | EventHandler、PanelProvider |
| 命令行审阅 | SourceInfo | CliExtension |

---

**父文档**: [文档索引](../INDEX.md) > [概念设计](../INDEX.md#概念设计)

**相关文档**:
- [设计哲学](philosophy.md) - 核心理念和设计原则
- [核心概念](core-concepts.md) - Block、Document、Plugin 等核心概念
- [插件系统架构](../architecture/plugin-system.md) - 插件接口设计
- [快速开始](../getting-started/quick-start.md) - 基本操作指南
