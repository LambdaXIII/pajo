# 安装指南

本指南帮助你安装并运行 Pajo。

## 系统要求

### 操作系统

- Windows 10 或更高版本
- macOS 10.15 或更高版本
- Linux（主流发行版）

### 硬件要求

- 内存：最低 512 MB，推荐 2 GB 以上
- 存储：约 50 MB 可用空间
- 显示器：最低分辨率 1024 × 768

## 安装步骤

### 方式一：下载安装包（推荐）

1. 访问 [Pajo 发布页面](https://github.com/pajo/pajo/releases)
2. 下载适合你操作系统的安装包：
   - Windows：`.msi` 或 `.exe`
   - macOS：`.dmg`
   - Linux：`.AppImage` 或 `.deb`
3. 运行安装程序，按提示完成安装

### 方式二：便携版本

1. 下载对应平台的便携版本压缩包
2. 解压到任意目录
3. 直接运行可执行文件，无需安装

### 方式三：从源码构建

如果你熟悉 Rust 开发环境：

```bash
git clone https://github.com/pajo/pajo.git
cd pajo
cargo build --release
```

构建完成后，可执行文件位于 `target/release/` 目录。

## 验证安装

安装完成后，验证是否正常工作：

### 检查版本

打开终端或命令行，运行：

```bash
pajo --version
```

你应该看到版本号输出，例如：

```
pajo 0.1.0
```

### 启动应用

直接运行：

```bash
pajo
```

应用窗口应该正常打开。

### 打开文件

尝试打开一个 Markdown 文件：

```bash
pajo your-document.md
```

文件内容应该正常显示。

## 常见问题

### 找不到命令

**问题**：运行 `pajo` 提示"命令未找到"

**解决**：
- 确认安装路径已添加到系统 PATH
- 或使用完整路径运行

### 权限不足（Linux/macOS）

**问题**：运行时提示权限被拒绝

**解决**：

```bash
chmod +x pajo
```

### Windows 安全警告

**问题**：Windows 提示"无法验证发布者"

**解决**：点击"更多信息" → "仍要运行"

## 下一步

- [快速开始](quick-start.md) - 了解基本操作

---

**父文档**: [文档索引](../INDEX.md)

**相关文档**:
- [项目简介](README.md) - Pajo 项目介绍
- [快速开始](quick-start.md) - 基本操作指南
- [开发指南](../guides/development.md) - 开发环境搭建
