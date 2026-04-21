# 开发环境搭建

本文档介绍 Pajo 项目的开发环境配置。

---

## 系统要求

| 组件 | 最低版本 | 说明 |
|------|----------|------|
| Rust | 1.75+ | 编译器和工具链 |
| Git | 2.30+ | 版本控制 |
| 操作系统 | Windows 10/11, macOS 10.15+, Linux | 主流桌面系统 |

---

## 依赖安装

### 安装 Rust

```bash
# 使用 rustup 安装
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Windows 使用 PowerShell
# winget install Rustlang.Rustup
```

### 验证安装

```bash
rustc --version   # 应显示 1.75.0 或更高
cargo --version
rustup show
```

### 安装必要组件

```bash
# 代码格式化
rustup component add rustfmt

# 静态检查
rustup component add clippy
```

---

## 项目构建

### 克隆仓库

```bash
git clone https://github.com/pajo/pajo.git
cd pajo
```

### 开发构建

```bash
# 完整构建
cargo build

# 构建特定包
cargo build -p pajo-core
cargo build -p pajo

# 发布构建（优化）
cargo build --release
```

### 构建输出

| 目标 | 路径 |
|------|------|
| 调试版 | `target/debug/pajo` |
| 发布版 | `target/release/pajo` |

---

## 运行项目

### 基本运行

```bash
# 运行主程序
cargo run

# 运行并传递参数
cargo run -- --help
cargo run -- /path/to/file.md
```

### 工作区命令

```bash
# 在特定包中运行
cargo run -p pajo

# 检查整个工作区
cargo check --workspace
```

---

## 项目结构

```
pajo/
├── Cargo.toml              # 工作区配置
├── crates/
│   └── pajo-core/          # 核心库
├── pajo/                   # 主程序
│   └── src/
│       ├── framework/      # 框架层
│       ├── engine/         # 引擎层
│       └── orchestrator/   # 协调层
└── plugins/
    └── pajo-markdown/      # Markdown 插件
```

---

## 开发工作流

### 常用命令

```bash
# 格式化代码
cargo fmt

# 静态检查
cargo clippy -- -D warnings

# 运行测试
cargo test

# 生成文档
cargo doc --open
```

### 快速检查脚本

```bash
#!/bin/bash
# 完整检查
cargo fmt -- --check
cargo clippy -- -D warnings
cargo test
echo "检查完成"
```

---

## 常见问题

### 编译速度慢

```bash
# 使用 sccache 加速
rustup run stable cargo install sccache
export RUSTC_WRAPPER=sccache
```

### 链接失败

```bash
# Linux 安装依赖
sudo apt-get install libgtk-3-dev libwebkit2gtk-4.0-dev

# macOS 安装依赖
brew install gtk+3
```

---

*文档版本：1.0*  
*更新日期：2026-04-21*
