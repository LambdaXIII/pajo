# Pajo（一页书）

## 项目简介
Pajo（一页书）是一款专注于**快速阅读与批注**的文档阅读器，使用**纯 Rust** 实现。

## 设计理念
**核心极简，能力外延** —— 核心只提供基础设施，所有业务功能通过插件实现。

## 文档位置
详见 [文档索引](docs/INDEX.md)

## 开发规范
- **语言**: Rust 1.75+
- **构建**: `cargo build`
- **运行**: `cargo run`
- **术语**: 使用 [术语表](docs/glossary.md) 中的标准术语
- **插件**: 核心只提供基础设施，所有业务功能通过插件实现

## 核心架构
- **Block**: 文档内容的基本单元，每个块有唯一的 BlockId
- **Plugin**: 四大接口：Parser、BlockRenderer、ResourceHandler、EventHandler
- **Event**: 分为 AppEvent（应用事件）和 UserEvent（用户交互事件）
- **Source**: 每个块携带 SourceInfo，支持多文件拼接时的来源追踪
