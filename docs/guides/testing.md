# 测试指南

本文档介绍 Pajo 项目的测试策略和实践。

---

## 测试策略

### 测试层级

```
┌─────────────────────────────────────┐
│         集成测试 (tests/)            │
│    验证组件协作和端到端场景           │
├─────────────────────────────────────┤
│         单元测试 (src/内)            │
│    验证单个函数和模块行为             │
└─────────────────────────────────────┘
```

### 测试原则

- **单元测试**放在源码文件中，使用 `#[cfg(test)]`
- **集成测试**放在 `tests/` 目录
- **文档测试**用于验证示例代码

---

## 运行测试

### 基本命令

```bash
# 运行所有测试
cargo test

# 运行特定包测试
cargo test -p pajo-core

# 运行特定测试
cargo test test_name

# 显示输出
cargo test -- --nocapture
```

### 测试筛选

```bash
# 按模块筛选
cargo test module_name::

# 运行被忽略测试
cargo test -- --ignored

# 精确匹配
cargo test -- --exact test_name
```

---

## 编写测试

### 单元测试

```rust
// src/block.rs
pub struct Block {
    pub id: BlockId,
    pub content: String,
}

impl Block {
    pub fn new(content: &str) -> Self {
        Self {
            id: BlockId::new(),
            content: content.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_creation() {
        let block = Block::new("Hello");
        assert_eq!(block.content, "Hello");
    }

    #[test]
    fn test_block_id_unique() {
        let b1 = Block::new("A");
        let b2 = Block::new("B");
        assert_ne!(b1.id, b2.id);
    }
}
```

### 集成测试

```rust
// tests/document_test.rs
use pajo_core::{Document, Parser};

#[test]
fn test_parse_markdown() {
    let input = "# Title\n\nParagraph";
    let doc = Document::parse(input).unwrap();
    
    assert_eq!(doc.blocks.len(), 2);
    assert!(doc.blocks[0].is_heading());
}

#[test]
fn test_document_roundtrip() {
    let original = "# Test\n\nContent";
    let doc = Document::parse(original).unwrap();
    let output = doc.to_string();
    
    assert!(output.contains("Test"));
}
```

### 文档测试

```rust
/// 创建新块
///
/// # Examples
///
/// ```
/// use pajo_core::Block;
///
/// let block = Block::new("content");
/// assert!(!block.content.is_empty());
/// ```
pub fn new(content: &str) -> Self {
    // ...
}
```

---

## 测试最佳实践

### 使用断言宏

| 宏 | 用途 |
|----|------|
| `assert!` | 布尔断言 |
| `assert_eq!` | 相等断言 |
| `assert_ne!` | 不等断言 |
| `assert_matches!` | 模式匹配 |

### 测试隔离

```rust
#[test]
fn test_with_fixture() -> Result<(), Error> {
    // 使用临时目录
    let temp_dir = tempfile::tempdir()?;
    let file_path = temp_dir.path().join("test.md");
    
    // 测试逻辑...
    
    // 自动清理
    Ok(())
}
```

### 异步测试

```rust
#[tokio::test]
async fn test_async_operation() {
    let result = async_operation().await;
    assert!(result.is_ok());
}
```

### 属性测试

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_parse_never_panics(s in "\\PC*") {
        let _ = Document::parse(&s);
    }
}
```

---

## 测试覆盖率

```bash
# 安装工具
cargo install cargo-tarpaulin

# 生成覆盖率报告
cargo tarpaulin --out Html

# 查看报告
open tarpaulin-report.html
```

---

*文档版本：1.0*  
*更新日期：2026-04-21*
