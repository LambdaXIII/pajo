# 插件协作

本文档详细描述 Pajo 的插件协作机制。

---

## 核心原则

### 插件只与核心交互

插件之间不能直接调用，所有通信通过核心系统中转。核心是唯一的协调者。

```mermaid
flowchart LR
    subgraph Valid["✓ 正确"]
        P1["插件A"] -->|"请求"| C["核心"]
        C -->|"调用"| P2["插件B"]
    end
    
    subgraph Invalid["✗ 错误"]
        PA["插件A"] -.->|"直接调用"| PB["插件B"]
    end
    
    style Invalid fill:#ffe0e0
```

---

## 核心协调角色

```mermaid
flowchart TB
    subgraph Core["核心系统"]
        PS["插件系统<br/>加载、调用插件"]
        PR["解析器注册表"]
        RR["渲染器注册表"]
        RH["资源处理器注册表"]
        ED["事件分发器"]
    end
    
    subgraph Plugins["插件"]
        FB["文件夹浏览插件"]
        MD["Markdown插件"]
        IMG["图片插件"]
        AN["批注插件"]
    end
    
    PS --> Plugins
    PR --> MD
    PR --> FB
    RR --> Plugins
    RH --> IMG
    ED --> AN
```

---

## 多文件拼接场景

### 场景描述

文件夹浏览插件将一个文件夹包装为 Document，用户在树状列表中激活文档，阅读区域显示拼接后的内容。

```mermaid
flowchart TB
    subgraph User["用户视角"]
        A["打开文件夹 notes/"] --> B["树状列表"]
        B --> C["激活多个文档"]
        C --> D["阅读区显示拼接内容"]
    end
```

### 实现流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心系统
    participant FB as 文件夹浏览插件
    participant MD as Markdown插件
    
    User->>Core: 打开文件夹 notes/
    Core->>FB: parse(notes/)
    
    Note over FB: 扫描目录结构
    
    FB->>Core: 请求解析 intro.md
    Core->>MD: parse(intro.md)
    MD-->>Core: Vec<Block> + SourceInfo
    Core-->>FB: Vec<Block> + SourceInfo
    
    FB->>Core: 请求解析 main.md
    Core->>MD: parse(main.md)
    MD-->>Core: Vec<Block> + SourceInfo
    Core-->>FB: Vec<Block> + SourceInfo
    
    Note over FB: 拼接所有 Block
    
    FB-->>Core: Document {<br/>  source: Composite([...]),<br/>  blocks: [...]<br/>}
    
    Core->>Core: 设置当前 Document
```

### 关键代码

```rust
impl Parser for FolderBrowserPlugin {
    fn extensions(&self) -> &[&str] {
        &[] // 不处理特定扩展名
    }
    
    fn parse(&self, path: &Path, ctx: &mut ParseContext) -> Result<Vec<Block>, ParseError> {
        // 扫描目录
        let entries = scan_directory(path)?;
        
        // 确定要拼接的文件
        let files = self.select_files(&entries);
        
        let mut all_blocks = Vec::new();
        let mut parts = Vec::new();
        
        for file in files {
            // 通过核心请求解析
            let blocks = ctx.resolve_sub_file(&file)?;
            
            let start = all_blocks.len();
            all_blocks.extend(blocks);
            let end = all_blocks.len();
            
            parts.push(SubDocument {
                path: file.clone(),
                block_range: start..end,
                parser: PluginId::new("markdown"), // 实际应动态获取
            });
        }
        
        // 返回拼接后的 Document
        Ok(all_blocks)
    }
}
```

---

## 来源追踪

### SourceInfo 结构

```rust
/// 来源信息
pub struct SourceInfo {
    /// 原始文件路径
    pub file: PathBuf,
    /// 原始行号范围
    pub line_range: Range<usize>,
    /// 提供者插件（如文件夹浏览插件）
    pub provider: PluginId,
    /// 解析者插件（如 Markdown 插件）
    pub parser: PluginId,
}
```

### 来源追踪链

```mermaid
flowchart TB
    subgraph Scenario["场景：文件夹浏览"]
        FB["文件夹浏览插件<br/>provider"]
        MD["Markdown插件<br/>parser"]
        File["notes/chapter1/main.md<br/>file"]
        Lines["第 42-45 行<br/>line_range"]
    end
    
    subgraph Result["SourceInfo"]
        S1["provider: folder_browser"]
        S2["parser: markdown"]
        S3["file: notes/chapter1/main.md"]
        S4["line_range: 42..45"]
    end
    
    FB --> S1
    MD --> S2
    File --> S3
    Lines --> S4
```

---

## 批注追踪

### 批注创建流程

```mermaid
sequenceDiagram
    participant User as 用户
    participant AN as 批注插件
    participant Core as 核心系统
    participant Doc as Document
    
    User->>AN: 选中文字，创建批注
    AN->>Core: 获取选中 Block
    Core->>Doc: 查找 Block
    Doc-->>Core: Block { source, ... }
    Core-->>AN: Block + SourceInfo
    
    Note over AN: 从 SourceInfo 获取<br/>原始文件路径和行号
    
    AN->>AN: 保存批注<br/>文件: main.md<br/>行号: 42-45
    
    Note over AN: 批注文件保存位置<br/>main.md.annotation
```

### 批注存储

```rust
/// 批注
pub struct Annotation {
    /// 批注 ID
    pub id: String,
    /// 原始文件路径
    pub file: PathBuf,
    /// 行号范围
    pub line_range: Range<usize>,
    /// 批注内容
    pub content: String,
    /// 创建时间
    pub created_at: DateTime,
}

impl AnnotationPlugin {
    /// 保存批注
    pub fn save_annotation(&self, annotation: &Annotation) -> Result<(), Error> {
        // 批注文件与原文件同目录
        let annotation_path = annotation.file.with_extension("md.annotation");
        let content = serde_json::to_string(annotation)?;
        std::fs::write(&annotation_path, content)?;
        Ok(())
    }
    
    /// 加载批注
    pub fn load_annotations(&self, file: &Path) -> Result<Vec<Annotation>, Error> {
        let annotation_path = file.with_extension("md.annotation");
        if !annotation_path.exists() {
            return Ok(vec![]);
        }
        let content = std::fs::read_to_string(&annotation_path)?;
        let annotations = serde_json::from_str(&content)?;
        Ok(annotations)
    }
}
```

---

## 插件协作示例

### 完整场景：文件夹浏览 + Markdown + 图片 + 批注

```mermaid
sequenceDiagram
    participant User as 用户
    participant Core as 核心系统
    participant FB as 文件夹浏览插件
    participant MD as Markdown插件
    participant IMG as 图片插件
    participant AN as 批注插件
    
    User->>Core: 打开文件夹 notes/
    Core->>FB: parse(notes/)
    
    FB->>Core: 请求解析 intro.md
    Core->>MD: parse(intro.md)
    MD-->>Core: Vec<Block>
    Core-->>FB: Vec<Block>
    
    Note over MD: intro.md 包含图片引用
    
    FB->>Core: 请求解析 main.md
    Core->>MD: parse(main.md)
    MD-->>Core: Vec<Block> (含 Block::Image)
    Core-->>FB: Vec<Block>
    
    FB-->>Core: Document
    
    Note over Core,IMG: 渲染时加载图片
    Core->>IMG: load(diagram.svg)
    IMG-->>Core: TextureHandle
    
    Note over User,AN: 用户创建批注
    User->>AN: 选中文本，添加批注
    AN->>Core: 获取 Block
    Core-->>AN: Block + SourceInfo
    AN->>AN: 保存批注到 main.md.annotation
```

---

## 相关文档

- [架构概览](overview.md)
- [核心层设计](core.md)
- [数据模型](model.md)
- [插件系统](plugin.md)
