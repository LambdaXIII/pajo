//! 全面测试 Markdown 解析器
//!
//! 本文件包含以下测试：
//! 1. 各种 Markdown 语法元素的解析测试
//! 2. 大文件处理性能测试
//! 3. 边界情况测试
//!
//! 注意：渲染功能已移至主程序的内置渲染器，本测试只测试解析功能

use std::path::Path;
use std::time::Instant;

use pajo_core::model::Block;
use pajo_core::Parser;
use super::MarkdownParser;

/// 测试各种 Markdown 语法元素的解析
#[test]
fn test_markdown_syntax_elements() {
    let parser = MarkdownParser::new();
    let path = Path::new("test.md");
    
    // 测试所有 Markdown 语法元素
    let markdown_content = r#"# Heading 1

## Heading 2

### Heading 3

#### Heading 4

##### Heading 5

###### Heading 6

This is a paragraph with **bold** and *italic* text.

This paragraph has ~~strikethrough~~ text and `inline code`.

[External link](https://example.com)

![Image](https://example.com/image.png "Image title")

> This is a blockquote
> 
> With multiple lines

```rust
fn main() {
    println!("Hello, world!");
}
```

- Unordered list item 1
- Unordered list item 2
- Unordered list item 3

1. Ordered list item 1
2. Ordered list item 2
3. Ordered list item 3

---

| Header 1 | Header 2 |
| -------- | -------- |
| Cell 1   | Cell 2   |
| Cell 3   | Cell 4   |
"#;
    
    let result = parser.parse(markdown_content, path);
    assert!(result.is_ok(), "解析 Markdown 内容失败");
    
    let blocks = result.unwrap();
    assert!(!blocks.is_empty(), "解析结果为空");
    
    // 验证解析出的块类型
    let block_types: Vec<&str> = blocks.iter().map(|b| b.block_type_id()).collect();
    println!("解析出的块类型: {:?}", block_types);
    
    // 至少应该包含标题、段落、引用、代码、列表、分隔线等块类型
    assert!(block_types.contains(&"heading"), "缺少标题块");
    assert!(block_types.contains(&"paragraph"), "缺少段落块");
    assert!(block_types.contains(&"quote"), "缺少引用块");
    assert!(block_types.contains(&"code"), "缺少代码块");
    assert!(block_types.contains(&"list"), "缺少列表块");
    assert!(block_types.contains(&"thematic_break"), "缺少分隔线块");
}

/// 测试大文件处理性能
#[test]
fn test_large_file_performance() {
    let parser = MarkdownParser::new();
    let path = Path::new("large.md");
    
    // 生成一个大的 Markdown 文件内容
    let mut large_content = String::new();
    
    // 添加 1000 个标题和段落
    for i in 1..=1000 {
        large_content.push_str(&format!("# Heading {}\n\n", i));
        large_content.push_str(&format!("This is paragraph {} with **bold** and *italic* text.\n\n", i));
        large_content.push_str(&format!("- List item {}\n", i));
        large_content.push_str(&format!("- List item {}\n\n", i + 1));
    }
    
    // 测量解析时间
    let start = Instant::now();
    let result = parser.parse(&large_content, path);
    let duration = start.elapsed();
    
    assert!(result.is_ok(), "解析大文件失败");
    
    let blocks = result.unwrap();
    println!("解析大文件耗时: {:?}", duration);
    println!("解析出 {} 个块", blocks.len());
    
    // 验证解析结果
    assert!(!blocks.is_empty(), "大文件解析结果为空");
    
    // 对于 1000 个标题，应该至少有 1000 个标题块
    let heading_count = blocks.iter().filter(|b| b.block_type_id() == "heading").count();
    assert!(heading_count >= 1000, "标题块数量不足");
}

/// 测试边界情况
#[test]
fn test_edge_cases() {
    let parser = MarkdownParser::new();
    let path = Path::new("edge_cases.md");
    
    // 测试空内容
    let empty_result = parser.parse("", path);
    assert!(empty_result.is_ok());
    let empty_blocks = empty_result.unwrap();
    assert!(empty_blocks.is_empty(), "空内容应该解析为空");
    
    // 测试只有空白字符的内容
    let whitespace_result = parser.parse("   \n\n   \t\n", path);
    assert!(whitespace_result.is_ok());
    let whitespace_blocks = whitespace_result.unwrap();
    assert!(whitespace_blocks.is_empty(), "空白内容应该解析为空");
    
    // 测试嵌套结构
    let nested_content = r#"# Level 1

## Level 2

### Level 3

> Blockquote
> 
> - Nested list item
> - Another nested list item
"#;
    
    let nested_result = parser.parse(nested_content, path);
    assert!(nested_result.is_ok());
    let nested_blocks = nested_result.unwrap();
    assert!(!nested_blocks.is_empty(), "嵌套结构解析失败");
}

/// 测试行内元素的解析
#[test]
fn test_inline_elements() {
    let parser = MarkdownParser::new();
    let path = Path::new("inline.md");
    
    // 测试各种行内元素
    let inline_content = r#"This is **bold**, *italic*, ~~strikethrough~~ text.

This has `inline code` and [a link](https://example.com).

This has ![an image](https://example.com/image.png).
"#;
    
    let result = parser.parse(inline_content, path);
    assert!(result.is_ok());
    
    let blocks = result.unwrap();
    assert!(!blocks.is_empty());
    
    // 检查是否解析出了段落块
    let paragraph_count = blocks.iter().filter(|b| b.block_type_id() == "paragraph").count();
    assert!(paragraph_count > 0, "缺少段落块");
}

/// 测试列表的解析
#[test]
fn test_lists() {
    let parser = MarkdownParser::new();
    let path = Path::new("lists.md");
    
    // 测试有序和无序列表
    let list_content = r#"- Unordered item 1
- Unordered item 2
  - Nested unordered item

1. Ordered item 1
2. Ordered item 2
   1. Nested ordered item
"#;
    
    let result = parser.parse(list_content, path);
    assert!(result.is_ok());
    
    let blocks = result.unwrap();
    assert!(!blocks.is_empty());
    
    // 检查是否解析出了列表块
    let list_count = blocks.iter().filter(|b| b.block_type_id() == "list").count();
    assert!(list_count > 0, "缺少列表块");
}

/// 测试代码块的解析
#[test]
fn test_code_blocks() {
    let parser = MarkdownParser::new();
    let path = Path::new("code.md");
    
    // 测试代码块
    let code_content = r#"```rust
fn main() {
    println!("Hello, world!");
}
```

```python
def hello():
    print("Hello, world!")
```
"#;
    
    let result = parser.parse(code_content, path);
    assert!(result.is_ok());
    
    let blocks = result.unwrap();
    assert!(!blocks.is_empty());
    
    // 检查是否解析出了代码块
    let code_count = blocks.iter().filter(|b| b.block_type_id() == "code").count();
    assert!(code_count > 0, "缺少代码块");
}

/// 测试标题解析
#[test]
fn test_headings() {
    let parser = MarkdownParser::new();
    let path = Path::new("headings.md");
    
    let heading_content = r#"# Heading 1
## Heading 2
### Heading 3
#### Heading 4
##### Heading 5
###### Heading 6
"#;
    
    let result = parser.parse(heading_content, path);
    assert!(result.is_ok());
    
    let blocks = result.unwrap();
    
    // 检查是否解析出了 6 个标题块
    let heading_count = blocks.iter().filter(|b| b.block_type_id() == "heading").count();
    assert_eq!(heading_count, 6, "应该有 6 个标题块");
}

/// 测试引用块解析
#[test]
fn test_blockquotes() {
    let parser = MarkdownParser::new();
    let path = Path::new("blockquotes.md");
    
    let quote_content = r#"> This is a blockquote
> 
> With multiple lines
"#;
    
    let result = parser.parse(quote_content, path);
    assert!(result.is_ok());
    
    let blocks = result.unwrap();
    
    // 检查是否解析出了引用块
    let quote_count = blocks.iter().filter(|b| b.block_type_id() == "quote").count();
    assert!(quote_count > 0, "缺少引用块");
}

/// 测试分隔线解析
#[test]
fn test_thematic_break() {
    let parser = MarkdownParser::new();
    let path = Path::new("thematic.md");
    
    let break_content = r#"Some text

---

More text
"#;
    
    let result = parser.parse(break_content, path);
    assert!(result.is_ok());
    
    let blocks = result.unwrap();
    
    // 检查是否解析出了分隔线块
    let break_count = blocks.iter().filter(|b| b.block_type_id() == "thematic_break").count();
    assert!(break_count > 0, "缺少分隔线块");
}

/// 测试链接和图片解析
#[test]
fn test_links_and_images() {
    let parser = MarkdownParser::new();
    let path = Path::new("links.md");
    
    let link_content = r#"[External link](https://example.com)

![Image](https://example.com/image.png "Image title")
"#;
    
    let result = parser.parse(link_content, path);
    assert!(result.is_ok());
    
    let blocks = result.unwrap();
    assert!(!blocks.is_empty());
    
    // 检查是否解析出了链接和图片
    let has_image = blocks.iter().any(|b| b.block_type_id() == "image");
    let has_paragraph = blocks.iter().any(|b| b.block_type_id() == "paragraph");
    assert!(has_image || has_paragraph, "缺少链接或图片相关块");
}