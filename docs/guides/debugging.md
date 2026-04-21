# 调试技巧

本文档介绍 Pajo 项目的调试方法和工具。

---

## 日志系统

### 日志级别

| 级别 | 用途 |
|------|------|
| ERROR | 错误，需要处理 |
| WARN | 警告，需要注意 |
| INFO | 重要信息 |
| DEBUG | 调试信息 |
| TRACE | 详细追踪 |

### 使用日志

```rust
use tracing::{info, debug, error, warn, trace};

fn process_document(doc: &Document) {
    info!(doc_id = ?doc.id, "开始处理文档");
    
    debug!(block_count = doc.blocks.len(), "块数量");
    
    for block in &doc.blocks {
        trace!(block_id = ?block.id, "处理块");
        
        if let Err(e) = process_block(block) {
            error!(error = %e, "块处理失败");
        }
    }
}
```

### 配置日志

```bash
# 显示所有日志
RUST_LOG=debug cargo run

# 特定模块
RUST_LOG=pajo_core=debug,pajo::engine=trace cargo run

# 写入文件
RUST_LOG=debug cargo run 2> debug.log
```

---

## 常见问题

### 编译错误

| 错误 | 解决方案 |
|------|----------|
| 借用检查失败 | 检查生命周期，考虑使用 `Arc` |
| trait 未实现 | 确认导入正确的 trait |
| 类型不匹配 | 检查泛型约束 |

### 运行时错误

| 现象 | 排查方向 |
|------|----------|
| 崩溃 | 检查 panic 位置，使用 `RUST_BACKTRACE=1` |
| 卡顿 | 检查阻塞操作，使用异步 |
| 内存增长 | 检查循环引用，使用 `Arc::weak` |

### 调试技巧

```bash
# 显示完整回溯
RUST_BACKTRACE=full cargo run

# 简短回溯
RUST_BACKTRACE=1 cargo run
```

---

## 调试工具

### GDB/LLDB

```bash
# 调试构建
cargo build

# 启动调试器
rust-gdb target/debug/pajo
# 或
rust-lldb target/debug/pajo
```

常用命令：

```
break main          # 设置断点
run                 # 运行
next                # 单步跳过
step                # 单步进入
print variable      # 打印变量
continue            # 继续运行
```

### VS Code 调试

`.vscode/launch.json`:

```json
{
    "version": "0.2.0",
    "configurations": [
        {
            "type": "lldb",
            "request": "launch",
            "name": "Debug Pajo",
            "cargo": {
                "args": ["build"],
                "filter": {
                    "name": "pajo",
                    "kind": "bin"
                }
            },
            "args": [],
            "cwd": "${workspaceFolder}"
        }
    ]
}
```

---

## 性能分析

### 基准测试

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn parse_benchmark(c: &mut Criterion) {
    let input = "# Title\n\nParagraph\n\n- Item 1\n- Item 2";
    
    c.bench_function("parse markdown", |b| {
        b.iter(|| Document::parse(black_box(input)))
    });
}

criterion_group!(benches, parse_benchmark);
criterion_main!(benches);
```

### 火焰图

```bash
# 安装工具
cargo install flamegraph

# 生成火焰图
cargo flamegraph

# 查看
open flamegraph.svg
```

### 内存分析

```bash
# 使用 valgrind (Linux)
valgrind --tool=massif target/debug/pajo
ms_print massif.out.* > memory.txt
```

---

*文档版本：1.0*  
*更新日期：2026-04-21*
