# Pajo（一页书）工作指引

## 项目概览
Pajo（一页书）是一款专注于**快速阅读与批注**的文档阅读器，使用**纯 Rust** 实现。

**设计理念**：核心极简，能力外延 —— 核心只提供基础设施，所有业务功能通过插件实现。

## 快速开始

### 环境配置
- **语言**: Rust 1.75+
- **构建**: `cargo build`
- **运行**: `cargo run`

### 开发服务器
```bash
# 启动开发服务器
cargo run

# 构建发布版本
cargo build --release
```

## 常用工作流

### 插件开发流程
1. 创建插件目录结构
2. 实现 Plugin 接口
3. 注册插件到系统
4. 测试插件功能

### 调试技巧
- 使用 `RUST_LOG=debug` 环境变量启用详细日志
- 检查插件加载状态
- 验证事件处理流程

## 文档导航

### 技术架构
- **核心概念** → [docs/concept.md](docs/concept.md)
- **架构设计** → [docs/architecture/](docs/architecture/)
- **插件系统** → [docs/architecture/plugin.md](docs/architecture/plugin.md)

### 开发指南
- **开发规范** → [docs/development.md](docs/development.md)
- **术语表** → [docs/glossary.md](docs/glossary.md)
- **设计图** → [docs/design-diagrams.md](docs/design-diagrams.md)

## 核心概念速查

### Block 系统
- 文档内容的基本单元
- 每个块有唯一的 BlockId
- 支持多文件拼接时的来源追踪

### Plugin 架构
- **Parser**: 文档解析
- **BlockRenderer**: 块渲染
- **ResourceHandler**: 资源处理
- **EventHandler**: 事件处理

### 事件机制
- **AppEvent**: 应用事件
- **UserEvent**: 用户交互事件

## 代码质量

### 提示词编写指南
编写 AI 提示词时，遵循以下原则以获得更高质量的 Rust 代码：

#### 明确约束
- **避免模糊指令**：明确要求使用 Rust 惯用写法
- **指定错误处理**：要求使用 `Result` 和 `?` 操作符，避免 `unwrap()`
- **性能要求**：明确避免不必要的 `clone()`，使用 `&[T]` 替代 `&Vec<T>`

#### 结构化表达
```
任务：实现 $1 功能
要求：
- 使用迭代器适配器
- 遵循 Rust 所有权规则
- 适当的生命周期标注
- 错误处理使用 Result 类型
```

#### 质量标准
- **可编译性**：确保示例代码能通过编译
- **可维护性**：简洁的函数命名，避免冗余注释
- **一致性**：保持代码风格与项目一致

### 代码检查工具
```bash
# 运行 Clippy 检查
cargo clippy

# 格式化代码
cargo fmt

# 检查依赖更新
cargo outdated
```

### 测试要求
- 测试函数命名应描述行为，避免 `test_` 前缀冗余
- 使用 `#[test]` 属性标记测试函数
- 保持测试案例与文档同步更新

## 命令速查

### 构建与运行
```bash
# 构建项目
cargo build

# 运行项目
cargo run

# 运行测试
cargo test

# 代码检查
cargo check
```

### 开发工具
```bash
# 清理构建缓存
cargo clean

# 更新依赖
cargo update

# 格式化代码
cargo fmt

# 代码检查
cargo clippy
```

## 问题排查

### 常见问题
1. **插件加载失败**：检查插件注册和依赖
2. **渲染异常**：验证 BlockRenderer 实现
3. **事件不响应**：确认事件处理器注册

### 调试步骤
1. 检查日志输出
2. 验证插件配置
3. 测试单个组件功能
4. 检查事件传播路径

---

**注意**：详细技术文档请参考 [docs/](docs/) 目录