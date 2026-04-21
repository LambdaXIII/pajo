# 贡献指南

本文档介绍如何为 Pajo 项目贡献代码。

---

## 贡献流程

```mermaid
flowchart LR
    A[Fork 仓库] --> B[创建分支]
    B --> C[编写代码]
    C --> D[提交 PR]
    D --> E[代码审查]
    E --> F[合并]
```

### 步骤说明

1. **Fork 仓库**
   - 点击 GitHub 上的 Fork 按钮
   - 克隆你的 Fork 到本地

2. **创建分支**
   ```bash
   git checkout -b feature/your-feature
   # 或
   git checkout -b fix/issue-description
   ```

3. **编写代码**
   - 遵循代码规范
   - 添加测试
   - 更新文档

4. **提交 PR**
   - 推送到你的 Fork
   - 创建 Pull Request
   - 填写描述模板

---

## 代码规范

### 格式化

```bash
# 自动格式化
cargo fmt

# 检查格式
cargo fmt -- --check
```

### 静态检查

```bash
# 运行 clippy
cargo clippy -- -D warnings

# 允许特定警告
cargo clippy -- -A clippy::some_lint
```

### 命名规范

| 类型 | 规范 | 示例 |
|------|------|------|
| 结构体 | PascalCase | `Document`, `BlockRenderer` |
| 函数 | snake_case | `parse_file`, `render_block` |
| 常量 | SCREAMING_SNAKE_CASE | `MAX_WIDTH` |
| 模块 | snake_case | `plugin_system`, `render_context` |

### 文档注释

```rust
/// 解析文档内容
///
/// # Arguments
///
/// * `source` - 源文件内容
/// * `path` - 文件路径（用于错误报告）
///
/// # Returns
///
/// 成功返回解析后的文档，失败返回 ParseError
///
/// # Examples
///
/// ```
/// let doc = parse_document("# Hello", "test.md")?;
/// ```
pub fn parse_document(source: &str, path: &Path) -> Result<Document, ParseError> {
    // ...
}
```

---

## 提交规范

### 提交信息格式

```
<type>(<scope>): <subject>

<body>

<footer>
```

### 类型说明

| 类型 | 用途 |
|------|------|
| feat | 新功能 |
| fix | 修复 Bug |
| docs | 文档更新 |
| style | 代码格式 |
| refactor | 重构 |
| test | 测试相关 |
| chore | 构建/工具 |

### 示例

```
feat(parser): 添加 YAML 前置元数据解析

支持从 Markdown 文件头部解析 YAML 格式的元数据，
包括标题、作者、日期等字段。

Closes #123
```

---

## 审查流程

### 审查清单

- [ ] 代码符合规范
- [ ] 测试通过
- [ ] 文档已更新
- [ ] 无安全漏洞
- [ ] 性能影响已评估

### 审查原则

1. **建设性反馈**
   - 说明问题原因
   - 提供改进建议

2. **及时响应**
   - 48 小时内响应
   - 明确下一步行动

3. **尊重作者**
   - 对事不对人
   - 认可好的实现

---

## 开发约定

### 分支命名

| 前缀 | 用途 | 示例 |
|------|------|------|
| feature/ | 新功能 | `feature/plugin-hot-reload` |
| fix/ | Bug 修复 | `fix/memory-leak` |
| docs/ | 文档 | `docs/api-reference` |
| refactor/ | 重构 | `refactor/block-system` |

### 文件组织

```
src/
├── lib.rs              # 模块声明
├── core/               # 核心功能
│   ├── mod.rs
│   └── ...
└── utils/              # 工具函数
    ├── mod.rs
    └── ...
```

---

*文档版本：1.0*  
*更新日期：2026-04-21*
