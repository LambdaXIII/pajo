# Markdown 插件架构设计

## 1. 项目背景与目标

Pajo（一页书）是一款专注于快速阅读与批注的文档阅读器，采用纯 Rust 实现。其核心设计理念是"核心极简，能力外延"，所有业务功能通过插件实现。

本文档旨在设计一个 Markdown 解析插件，实现 Markdown 文件的解析功能，将 Markdown 文本转换为 Pajo 的文档模型结构。

## 2. 插件架构设计

### 2.1 核心架构

```mermaid
flowchart TD
    subgraph 主程序
        App[PajoApp]
        PluginSystem[插件系统]
        ParserRegistry[解析器注册表]
        FileFormatRegistry[文件格式注册表]
    end

    subgraph Markdown插件
        MarkdownPlugin[Markdown插件]
        MarkdownParser[Markdown解析器]
        InlineParser[行内元素解析器]
    end

    App --> PluginSystem
    PluginSystem --> ParserRegistry
    PluginSystem --> FileFormatRegistry
    MarkdownPlugin --> MarkdownParser
    MarkdownParser --> InlineParser
    MarkdownPlugin -->|注册| ParserRegistry
    MarkdownPlugin -->|注册| FileFormatRegistry
```

### 2.2 架构说明

1. **插件系统集成**：
   - Markdown 插件通过实现 `Plugin` trait 与主程序的插件系统集成
   - 在插件初始化时，注册 Markdown 解析器到解析器注册表
   - 注册 Markdown 文件格式到文件格式注册表，支持文件对话框筛选和拖拽功能

2. **解析器设计**：
   - `MarkdownParser` 实现 `Parser` trait，负责解析 Markdown 文件
   - 支持的文件扩展名为 `md` 和 `markdown`
   - 解析过程分为块级解析和行内元素解析

3. **解析流程**：
   - 读取 Markdown 文件内容
   - 按行解析，识别块级元素（标题、段落、代码块等）
   - 对文本内容进行行内元素解析（粗体、斜体、链接等）
   - 构建对应的 Block 结构

## 3. 功能设计

### 3.1 支持的 Markdown 语法

| 语法元素 | 对应的 Block 类型 | 实现状态 |
|---------|----------------|----------|
| 标题 | HeadingBlock | 计划实现 |
| 段落 | ParagraphBlock | 计划实现 |
| 代码块 | CodeBlock | 计划实现 |
| 引用块 | QuoteBlock | 计划实现 |
| 列表 | ListBlock + ListItemBlock | 计划实现 |
| 分隔线 | ThematicBreakBlock | 计划实现 |
| 图片 | ImageBlock | 计划实现 |
| 表格 | TableBlock | 计划实现 |
| 不支持的语法 | ErrorBlock | 已实现 |

### 3.2 行内元素支持

| 行内元素 | 对应的 Inline 类型 | 实现状态 |
|---------|----------------|----------|
| 粗体 | Inline::Strong | 计划实现 |
| 斜体 | Inline::Emphasis | 计划实现 |
| 链接 | Inline::Link | 计划实现 |
| 代码 | Inline::Code | 计划实现 |
| 图片 | Inline::Image | 计划实现 |

### 3.3 高级功能

- **错误处理**：提供详细的解析错误信息，包括错误位置和原因
- **性能优化**：采用流式解析，支持大文件处理
- **扩展性**：预留扩展点，支持自定义语法扩展

#### 错误处理机制

当解析器遇到暂时不支持的语法时，会生成 **ErrorBlock** 而不是中断解析或跳过内容。这保证了：

1. **文档结构完整性**：不会因为解析失败而中断整个文档的渲染
2. **用户可感知**：用户可以看到哪些内容未被正确解析
3. **便于调试**：ErrorBlock 包含摘要和详情，便于定位问题

**ErrorBlock 使用示例**：

```rust
use pajo_core::model::{ErrorBlock, SourceInfo};

// 当遇到不支持的语法时
let source = SourceInfo::core("doc.md", line..line+1);
let error_block = ErrorBlock::new(
    "不支持的 Markdown 语法",
    "此处使用了当前解析器尚未支持的语法结构：数学公式",
    source
);
// 将 error_block 添加到文档块列表中
```

**渲染效果**：
- 默认显示错误摘要（⚠ 不支持的 Markdown 语法）
- 点击可展开查看详细错误信息
- 使用红色警告样式提示用户

## 4. 与主程序的集成

### 4.1 插件注册

```rust
impl Plugin for MarkdownPlugin {
    fn initialize(&mut self, api: &mut PluginApi) -> Result<(), PluginError> {
        api.register_parser(Box::new(MarkdownParser::new()));
        api.register_file_format(
            "Markdown Document",
            &["md", "markdown"],
            Some("text/markdown")
        );
        Ok(())
    }
}
```

### 4.2 解析流程集成

1. 主程序通过文件扩展名查找对应的解析器
2. 调用 Markdown 解析器的 `parse` 方法
3. 解析器返回解析后的 Block 序列
4. 主程序将 Block 序列渲染到界面

### 4.3 文件格式注册

为了支持文件对话框筛选和拖拽功能，需要：

1. **主程序设计**：
   - 在 `PluginApi` 中添加 `register_file_format` 方法
   - 主程序维护文件格式注册表
   - 实现文件对话框，使用注册表中的文件格式
   - 实现拖拽功能，检测文件扩展名并调用相应的解析器

2. **插件实现**：
   - 在插件初始化时调用 `api.register_file_format` 注册 Markdown 文件格式
   - 提供文件类型名称、扩展名列表和 MIME 类型

3. **集成流程**：
   - 插件加载时注册文件格式
   - 主程序构建文件对话框筛选器
   - 用户选择或拖拽文件时，根据扩展名匹配解析器

## 5. 代码结构设计

### 5.1 插件结构

```
plugins/pajo-markdown/
├── src/
│   ├── lib.rs              # 插件入口
│   ├── parser.rs           # Markdown 解析器
│   ├── inline_parser.rs    # 行内元素解析器
│   ├── block_parser.rs     # 块级元素解析器
│   └── error.rs            # 错误定义
└── Cargo.toml
```

### 5.2 核心组件

1. **MarkdownPlugin**：插件主结构体，实现 `Plugin` trait
2. **MarkdownParser**：实现 `Parser` trait，负责整体解析流程
3. **InlineParser**：负责解析行内元素
4. **BlockParser**：负责解析块级元素

## 6. 技术选型

### 6.1 解析策略

- **手工解析**：不依赖第三方库，完全自主实现解析逻辑
- **流式解析**：按行读取，逐行解析，减少内存占用
- **状态机**：使用状态机管理解析状态，提高解析效率

### 6.2 性能考虑

- **惰性解析**：只在需要时解析，避免不必要的计算
- **缓存机制**：缓存解析结果，避免重复解析
- **并行处理**：支持并行解析大文件

## 7. 预期成果

- 完整的 Markdown 解析插件，支持标准 Markdown 语法
- 与主程序无缝集成，提供流畅的 Markdown 阅读体验
- 高性能的解析引擎，支持大文件处理
- 良好的错误处理和用户反馈机制

## 8. 风险评估

| 风险 | 影响 | 应对措施 |
|------|------|----------|
| 解析复杂度 | 实现难度高 | 分阶段实现，先支持核心语法 |
| 性能问题 | 大文件解析慢 | 优化解析算法，采用流式处理 |
| 兼容性问题 | 不同 Markdown 变体支持 | 支持 CommonMark 标准，预留扩展点 |
| 错误处理 | 解析错误难以定位 | 提供详细的错误信息和位置指示 |

## 9. 结论

Markdown 插件是 Pajo 文档阅读器的重要组成部分，通过实现标准 Markdown 语法的解析，为用户提供流畅的 Markdown 阅读体验。插件采用模块化设计，与主程序的插件系统无缝集成，同时预留扩展点，支持未来功能的扩展。