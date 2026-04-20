//! Markdown 解析器性能基准测试
//! 
//! 本文件包含 Markdown 解析器的性能基准测试，用于评估解析器的性能表现。

#![feature(test)]

extern crate test;

use pajo_markdown::MarkdownParser;
use std::path::Path;
use test::Bencher;

/// 测试用的 Markdown 文本
const TEST_MARKDOWN: &str = r#"
# 标题 1

这是一个**粗体**和*斜体*文本的示例。

## 标题 2

- 无序列表项 1
- 无序列表项 2
- 无序列表项 3

### 标题 3

```rust
fn main() {
    println!("Hello, world!");
}
```

> 这是一个引用块
> 包含多行内容

![示例图片](https://example.com/image.jpg "图片标题")

[链接文本](https://example.com)

---

| 表头 1 | 表头 2 |
|--------|--------|
| 单元格 1 | 单元格 2 |
| 单元格 3 | 单元格 4 |
"#;

/// 测试解析器性能
#[bench]
fn bench_markdown_parser(b: &mut Bencher) {
    let parser = MarkdownParser::new();
    let path = Path::new("test.md");
    
    b.iter(|| {
        let result = parser.parse(TEST_MARKDOWN, path);
        assert!(result.is_ok());
        let blocks = result.unwrap();
        assert!(!blocks.is_empty());
    });
}

/// 测试解析器处理大型 Markdown 文件的性能
#[bench]
fn bench_markdown_parser_large(b: &mut Bencher) {
    // 创建一个较大的 Markdown 文件内容
    let mut large_markdown = String::new();
    
    // 添加 100 个标题和段落
    for i in 1..=100 {
        large_markdown.push_str(&format!(
            "# 标题 {}\n\n这是第 {} 个段落，包含**粗体**和*斜体*文本。\n\n",
            i, i
        ));
    }
    
    // 添加 10 个代码块
    for i in 1..=10 {
        large_markdown.push_str(&format!(
            "```rust\nfn function_{}() {{\n    println!(\"Hello from function {}!\");\n}}\n```\n\n",
            i, i
        ));
    }
    
    // 添加 5 个列表
    for i in 1..=5 {
        large_markdown.push_str(&format!("## 列表 {}\n\n", i));
        for j in 1..=20 {
            large_markdown.push_str(&format!("- 列表项 {}-{}\n", i, j));
        }
        large_markdown.push_str("\n");
    }
    
    let parser = MarkdownParser::new();
    let path = Path::new("large.md");
    
    b.iter(|| {
        let result = parser.parse(&large_markdown, path);
        assert!(result.is_ok());
        let blocks = result.unwrap();
        assert!(!blocks.is_empty());
    });
}
