# 资源系统

本文档描述 Pajo 的资源处理系统设计与实现。

---

## 概述

资源系统负责加载和管理文档中引用的外部资源，如图片、附件等。

### 设计原则

- **插件扩展**：不同资源格式由不同插件处理，核心不硬编码任何格式支持
- **按需加载**：资源在渲染时按需加载，避免预加载浪费
- **缓存复用**：已加载资源缓存复用，减少重复加载开销

---

## 核心概念

### 资源来源类型

资源系统支持三种来源：

| 类型 | 说明 | 示例 |
|------|------|------|
| **本地路径** | 文件系统中的资源 | `./images/diagram.svg` |
| **网络链接** | 远程 URL 资源 | `https://example.com/image.png` |
| **内嵌数据** | Base64 编码的内嵌资源 | `data:image/png;base64,...` |

### 资源处理器

资源处理器是处理特定类型资源的组件，负责：

1. **识别资源类型**：通过 MIME 类型或文件扩展名
2. **加载资源数据**：从文件、网络或内存读取原始数据
3. **解码转换**：将原始数据转换为渲染系统可用的格式

---

## 资源处理器接口

### 核心方法

资源处理器必须实现以下核心方法：

| 方法 | 说明 | 返回值 |
|------|------|--------|
| `mime_types()` | 支持的 MIME 类型列表 | `["image/svg+xml", "image/svg"]` |
| `extensions()` | 支持的文件扩展名列表 | `["svg"]` |
| `load(source)` | 加载资源并返回解码后的数据 | 字节数组 |
| `supports_async()` | 是否支持异步加载 | 布尔值 |

### 处理器示例

#### SVG 处理器

- **MIME 类型**：`image/svg+xml`
- **扩展名**：`svg`
- **处理流程**：
  1. 读取 SVG 文件内容
  2. 解析 XML 结构
  3. 渲染为位图纹理
  4. 返回纹理数据

#### WebP 处理器

- **MIME 类型**：`image/webp`
- **扩展名**：`webp`
- **处理流程**：
  1. 读取 WebP 文件数据
  2. 解码为像素数据
  3. 创建纹理对象
  4. 返回纹理数据

---

## 资源处理器注册表

### 架构设计

```mermaid
flowchart TB
    subgraph Registry["资源处理器注册表"]
        MIME["MIME 类型映射表<br/>image/svg+xml → SvgHandler<br/>image/webp → WebPHandler"]
        EXT["扩展名映射表<br/>svg → SvgHandler<br/>webp → WebPHandler"]
        CACHE["资源缓存<br/>LRU + TTL"]
    end

    subgraph Handlers["已注册处理器"]
        SVG["SvgHandler<br/>SVG → 位图"]
        WEBP["WebPHandler<br/>WebP → 纹理"]
        PNG["PngHandler<br/>PNG → 纹理"]
        JPEG["JpegHandler<br/>JPEG → 纹理"]
    end

    MIME --> Handlers
    EXT --> Handlers
    CACHE -.-> Handlers
```

### 注册机制

处理器注册时，注册表会：

1. **建立 MIME 映射**：将处理器支持的所有 MIME 类型注册到映射表
2. **建立扩展名映射**：将处理器支持的所有扩展名注册到映射表
3. **覆盖旧处理器**：如果已有相同类型处理器，新的会覆盖旧的

### 查找机制

注册表支持三种查找方式：

| 查找方式 | 说明 | 示例 |
|---------|------|------|
| **按 MIME 类型** | 根据资源的 MIME 类型查找 | `find_by_mime("image/svg+xml")` |
| **按扩展名** | 根据文件扩展名查找 | `find_by_ext("svg")` |
| **按路径** | 从路径提取扩展名后查找 | `find_by_path("./diagram.svg")` |

**注意**：查找时不区分大小写，`SVG` 和 `svg` 会匹配到同一个处理器。

---

## 图片处理流程

### 完整流程

```mermaid
sequenceDiagram
    participant Parser as 解析器插件
    participant Core as 核心系统
    participant Registry as 资源注册表
    participant Cache as 资源缓存
    participant Handler as 资源处理器

    Note over Parser,Core: 阶段 1：文档解析
    Parser->>Core: 创建 Image Block<br/>source: "diagram.svg"

    Note over Core,Handler: 阶段 2：渲染时加载
    Core->>Registry: load(source)
    Registry->>Cache: 检查缓存

    alt 缓存命中
        Cache-->>Registry: 返回缓存数据
        Registry-->>Core: 返回资源数据
    else 缓存未命中
        Cache-->>Registry: 未命中
        Registry->>Registry: 查找处理器
        Registry->>Handler: load(source)
        Handler->>Handler: 读取文件
        Handler->>Handler: 解码数据
        Handler-->>Registry: 返回资源数据
        Registry->>Cache: 存入缓存
        Registry-->>Core: 返回资源数据
    end

    Core->>Core: 渲染图片
```

### 关键步骤说明

#### 1. 解析阶段

- 解析器识别图片语法（如 Markdown 的 `![]()`）
- 创建 `Image` Block，记录资源来源
- **不加载资源**，仅记录元信息

#### 2. 渲染阶段

- 渲染器请求加载资源
- 注册表检查缓存
- 缓存未命中时查找处理器并加载
- 加载成功后缓存结果

#### 3. 缓存策略

- **首次加载**：从文件读取并解码，存入缓存
- **再次加载**：直接从缓存返回，避免重复解码

---

## 资源缓存机制

### 缓存策略

资源缓存采用 **TTL + LRU** 双重策略：

```mermaid
flowchart LR
    subgraph Cache["资源缓存"]
        ENTRY1["资源 1<br/>时间: T1"]
        ENTRY2["资源 2<br/>时间: T2"]
        ENTRY3["资源 3<br/>时间: T3"]
    end

    subgraph Policy["缓存策略"]
        TTL["TTL 过期<br/>默认 300 秒"]
        LRU["LRU 淘汰<br/>默认 100 条"]
    end

    ENTRY1 --> TTL
    ENTRY2 --> TTL
    ENTRY3 --> LRU
```

### 缓存配置

| 配置项 | 默认值 | 说明 |
|--------|--------|------|
| **最大条目数** | 100 | 超过时淘汰最旧的条目 |
| **过期时间** | 300 秒 | 超过时间的条目自动失效 |

### 缓存管理

注册表提供以下缓存管理操作：

- **清理过期**：移除所有超过 TTL 的条目
- **清空缓存**：移除所有缓存条目
- **查询大小**：获取当前缓存条目数量

### 缓存生命周期

```mermaid
stateDiagram-v2
    [*] --> 未缓存: 资源首次加载
    未缓存 --> 已缓存: 加载成功
    已缓存 --> 已缓存: 再次访问<br/>缓存命中
    已缓存 --> 已过期: 超过 TTL
    已缓存 --> 已淘汰: 达到最大容量
    已过期 --> [*]: 清理时移除
    已淘汰 --> [*]: LRU 淘汰
```

---

## 扩展性设计

### 添加新资源类型

要支持新的资源类型，需要：

1. **实现处理器接口**：
   - 定义支持的 MIME 类型
   - 定义支持的扩展名
   - 实现加载逻辑

2. **注册处理器**：
   - 在应用启动时注册到注册表
   - 处理器会自动关联到对应的 MIME 类型和扩展名

### 异步加载支持

对于需要长时间处理的资源（如网络下载、复杂解码），处理器可以：

- 声明支持异步加载（`supports_async()` 返回 `true`）
- 实现异步加载方法
- 避免阻塞 UI 线程

---

## 错误处理

### 常见错误类型

| 错误类型 | 说明 | 处理建议 |
|---------|------|---------|
| **无处理器** | 未找到支持该类型的处理器 | 注册对应的资源处理器 |
| **不支持的来源** | 来源类型不被支持 | 使用支持的来源类型 |
| **加载失败** | 文件不存在或格式错误 | 检查文件路径和格式 |

### 错误传播

错误会从处理器传播到注册表，再到调用方：

```
处理器 → 注册表 → 核心系统 → 用户界面
```

调用方可以根据错误类型决定：
- 显示错误提示
- 使用占位图
- 重试加载

---

## 性能优化

### 缓存优化

- **合理设置 TTL**：根据资源更新频率调整过期时间
- **控制缓存大小**：避免内存占用过大
- **定期清理**：自动清理过期条目

### 加载优化

- **延迟加载**：仅在渲染时加载资源
- **异步加载**：大文件或网络资源使用异步加载
- **批量加载**：多个资源可以并行加载

---

## 相关文档

- [插件系统](plugin.md)：插件架构和接口设计
- [渲染系统](render.md)：渲染器和渲染流程
- [核心层设计](core.md)：核心系统架构
