# Inline 类型设计文档

## 概述

Inline 表示文档中的**行内元素**，是构成段落（Paragraph）的基本单元。与 Block 不同，Inline 元素可以相互嵌套，形成富文本结构。

## 为什么使用枚举类型

### 编译期类型安全

使用枚举（Enum）而非 trait 对象，确保所有 Inline 变体在编译期确定：

```
// 枚举方式：编译期确定所有可能变体
enum Inline {
    Text(Text),
    Strong(Inline),     // 嵌套其他 Inline
    Link { text: Inline, url: String },
    // ...
}

// 对比 trait 对象方式：运行时动态分发
trait InlineTrait {}
Box<dyn InlineTrait>  // 运行时开销，失去类型信息
```

**优势**：
- 编译期检查所有变体是否被处理
- 无运行时动态分发开销
- 模式匹配 exhaustiveness 检查

### 嵌套支持

富文本需要支持嵌套（如**粗体中包含*斜体***），枚举通过递归定义实现：

```
Strong(Inline)  // 粗体包含一个 Inline，可以是任何变体
```

## 类型层次结构

```mermaid
classDiagram
    class Inline {
        <<enumeration>>
        Text
        Strong
        Emphasis
        Strikethrough
        Code
        Link
        Image
        Emoji
        LineBreak
        SoftBreak
    }

    class Text {
        +String content
    }

    class Strong {
        +Inline content
    }

    class Emphasis {
        +Inline content
    }

    class Strikethrough {
        +Inline content
    }

    class Code {
        +String content
        +Option~String~ language
    }

    class Link {
        +Inline text
        +String url
        +Option~String~ title
    }

    class Image {
        +Inline alt
        +String src
        +Option~String~ title
    }

    class Emoji {
        +String shortcode
    }

    class LineBreak
    class SoftBreak

    Inline --> Text
    Inline --> Strong
    Inline --> Emphasis
    Inline --> Strikethrough
    Inline --> Code
    Inline --> Link
    Inline --> Image
    Inline --> Emoji
    Inline --> LineBreak
    Inline --> SoftBreak

    Strong --> Inline : 嵌套
    Emphasis --> Inline : 嵌套
    Strikethrough --> Inline : 嵌套
    Link --> Inline : 嵌套
```

## Inline 变体详解

### 1. Text（纯文本）

**设计目的**：承载无格式的原始文本内容，是 Inline 的叶子节点。

**结构**：
```
Text {
    content: String
}
```

**使用场景**：
- 段落中的普通文字
- 其他格式化元素之间的连接文本
- 作为嵌套结构的底层内容

**嵌套规则**：不可嵌套其他 Inline（叶子节点）。

---

### 2. Strong（粗体）

**设计目的**：表示重要、强调的内容，通常以粗体渲染。

**结构**：
```
Strong {
    content: Inline  // 递归嵌套
}
```

**使用场景**：
- 关键词强调
- 警告或重要提示
- 标题中的强调部分

**嵌套规则**：可包含任何 Inline，包括另一个 Strong（虽然不建议）。

**示例**：
```
Strong(Text("重要提示"))
Strong(Emphasis(Text("粗斜体")))  // 嵌套斜体
```

---

### 3. Emphasis（斜体）

**设计目的**：表示语气强调、术语或引用，通常以斜体渲染。

**结构**：
```
Emphasis {
    content: Inline
}
```

**使用场景**：
- 术语首次出现
- 外来语
- 轻微强调

**嵌套规则**：可包含任何 Inline。

---

### 4. Strikethrough（删除线）

**设计目的**：表示已删除、过时或不再有效的内容。

**结构**：
```
Strikethrough {
    content: Inline
}
```

**使用场景**：
- 修订记录
- 价格对比（原价）
- 已弃用的功能说明

**嵌套规则**：可包含任何 Inline。

---

### 5. Code（行内代码）

**设计目的**：表示代码片段、命令或技术标识符。

**结构**：
```
Code {
    content: String,
    language: Option<String>  // 可选语言标识
}
```

**使用场景**：
- 函数名、变量名
- 命令行指令
- 短代码片段

**嵌套规则**：不可嵌套其他 Inline（内容纯文本）。

**设计考量**：
- 内容为纯文本而非 Inline，避免代码中的特殊字符被解析为格式标记
- 可选 language 字段用于语法高亮提示

---

### 6. Link（链接）

**设计目的**：创建可点击的超链接。

**结构**：
```
Link {
    text: Inline,           // 显示文本（可格式化）
    url: String,            // 目标地址
    title: Option<String>   // 悬停提示
}
```

**使用场景**：
- 外部网址引用
- 文档内部跳转
- 资源下载链接

**嵌套规则**：text 字段可包含任何 Inline（除 Link 本身，避免嵌套链接）。

**示例**：
```
Link {
    text: Strong(Text("点击这里")),
    url: "https://example.com",
    title: Some("访问示例网站")
}
```

---

### 7. Image（行内图片）

**设计目的**：在文本流中嵌入图片。

**结构**：
```
Image {
    alt: Inline,            // 替代文本（可格式化）
    src: String,            // 图片源地址
    title: Option<String>   // 悬停提示
}
```

**使用场景**：
- 表情图标
- 行内示意图
- 技术文档中的符号

**嵌套规则**：alt 字段可包含简单 Inline（Text、Strong 等），通常不包含 Image。

---

### 8. Emoji（表情）

**设计目的**：表示 Unicode 表情符号，支持短代码解析。

**结构**：
```
Emoji {
    shortcode: String  // 如 "smile", "rocket"
}
```

**使用场景**：
- 情感表达
- 视觉标记（:warning: :info:）
- 轻量级图标

**嵌套规则**：不可嵌套（原子元素）。

**渲染说明**：shortcode 在渲染阶段映射为对应 Unicode 字符或图片。

---

### 9. LineBreak（硬换行）

**设计目的**：强制换行，结束当前行。

**结构**：
```
LineBreak
```

**使用场景**：
- 诗歌换行
- 地址格式
- 需要精确控制换行的场景

**嵌套规则**：无（空变体）。

**与 SoftBreak 区别**：LineBreak 始终渲染为换行，SoftBreak 可能被渲染为空格。

---

### 10. SoftBreak（软换行）

**设计目的**：表示源码中的换行，渲染时可能转换为空格。

**结构**：
```
SoftBreak
```

**使用场景**：
- 长段落源码换行
- 保持源码可读性而不影响渲染

**嵌套规则**：无（空变体）。

**渲染行为**：
- 常规渲染：转换为空格
- 硬换行模式：渲染为换行
- 保留空白模式：保留为换行

## 嵌套规则总结

| 变体 | 是否可嵌套 | 嵌套内容 | 说明 |
|------|-----------|----------|------|
| Text | 否 | - | 叶子节点 |
| Strong | 是 | Inline | 可包含任何 Inline |
| Emphasis | 是 | Inline | 可包含任何 Inline |
| Strikethrough | 是 | Inline | 可包含任何 Inline |
| Code | 否 | - | 纯文本内容 |
| Link | 是 | Inline | text 字段可格式化 |
| Image | 是 | Inline | alt 字段可简单格式化 |
| Emoji | 否 | - | 原子元素 |
| LineBreak | 否 | - | 空变体 |
| SoftBreak | 否 | - | 空变体 |

## 渲染流程示意

```mermaid
flowchart TD
    A[Inline 枚举] --> B{变体类型}

    B -->|Text| C[直接输出文本]
    B -->|Strong| D[添加粗体标记<br/>递归渲染内容]
    B -->|Emphasis| E[添加斜体标记<br/>递归渲染内容]
    B -->|Strikethrough| F[添加删除线标记<br/>递归渲染内容]
    B -->|Code| G[按代码样式渲染<br/>转义特殊字符]
    B -->|Link| H[渲染链接文本<br/>包装为超链接]
    B -->|Image| I[渲染图片标签<br/>使用 alt 文本]
    B -->|Emoji| J[短代码转 Unicode]
    B -->|LineBreak| K[输出换行符]
    B -->|SoftBreak| L[输出空格或换行]

    D --> A
    E --> A
    F --> A
    H --> A
    I --> A
```

## 设计原则

1. **单一职责**：每个变体只负责一种语义
2. **可组合性**：通过嵌套实现复杂格式
3. **渲染无关**：Inline 只表示结构，渲染由 Renderer 决定
4. **可扩展性**：新增变体不影响现有代码（需处理新变体）

---

**父文档**: [文档索引](../INDEX.md) > [实现指南](../INDEX.md#实现指南)

**相关文档**:
- [数据模型](../architecture/data-model.md) - 核心数据模型设计
- [Block 类型设计](./block-types.md) - Block 类型详解
- [渲染器设计](./renderer-design.md) - 渲染器设计细节
- [术语表](../reference/glossary.md) - 核心术语定义
