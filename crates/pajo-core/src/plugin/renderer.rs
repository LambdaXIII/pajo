//! 块渲染器 trait 定义
//!
//! 本模块定义了块渲染器的核心接口和抽象类型：
//! - [`Rect`]: 矩形区域，表示可用渲染空间
//! - [`Theme`]: 主题接口，提供颜色和样式信息
//! - [`RenderContext`]: 渲染上下文，提供渲染所需的全部信息
//! - [`BlockRenderer`]: 块渲染器 trait，用于将 Block 渲染到 UI
//! - [`RenderResult`]: 渲染结果枚举
//!
//! # 设计说明
//! 由于 pajo-core 不能依赖具体的 GUI 框架（如 egui），本模块定义了抽象接口：
//! - `Theme` trait 使用 trait object (`dyn Theme`) 避免依赖具体类型
//! - `RenderContext` trait 提供渲染所需的所有操作
//! - `Rect` 是一个简单的值类型，可转换为具体的 GUI 矩形类型
//!
//! # 重要约束
//! 内置块类型（Heading、Paragraph 等）使用内置渲染器，不可覆盖。
//! 插件只能为 BlockKind::Custom 注册渲染器。

use crate::core::BlockId;
use crate::model::{Block, Document};

// ============================================================================
// 抽象类型定义
// ============================================================================

/// 矩形区域
///
/// 表示一个二维矩形区域，用于描述渲染可用空间。
///
/// # 字段说明
/// - `min`: 左上角坐标 (x, y)
/// - `max`: 右下角坐标 (x, y)
///
/// # 设计说明
/// 这是一个 GUI 无关的抽象类型，具体的 GUI 框架（如 egui）可以
/// 将其转换为自己的矩形类型（如 `egui::Rect`）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// 左上角坐标 (x, y)
    pub min: (f32, f32),
    /// 右下角坐标 (x, y)
    pub max: (f32, f32),
}

impl Rect {
    /// 创建新的矩形区域
    ///
    /// # 参数
    /// - `min_x`: 左上角 x 坐标
    /// - `min_y`: 左上角 y 坐标
    /// - `max_x`: 右下角 x 坐标
    /// - `max_y`: 右下角 y 坐标
    pub fn new(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Self {
        Self {
            min: (min_x, min_y),
            max: (max_x, max_y),
        }
    }

    /// 从两个点创建矩形
    ///
    /// # 参数
    /// - `min`: 左上角坐标
    /// - `max`: 右下角坐标
    pub fn from_points(min: (f32, f32), max: (f32, f32)) -> Self {
        Self { min, max }
    }

    /// 获取矩形宽度
    pub fn width(&self) -> f32 {
        (self.max.0 - self.min.0).max(0.0)
    }

    /// 获取矩形高度
    pub fn height(&self) -> f32 {
        (self.max.1 - self.min.1).max(0.0)
    }

    /// 检查矩形是否有效（宽高都为正）
    pub fn is_valid(&self) -> bool {
        self.width() > 0.0 && self.height() > 0.0
    }

    /// 创建零矩形
    pub fn zero() -> Self {
        Self {
            min: (0.0, 0.0),
            max: (0.0, 0.0),
        }
    }
}

impl Default for Rect {
    fn default() -> Self {
        Self::zero()
    }
}

/// 主题接口
///
/// 提供渲染所需的颜色、字体和样式信息。
///
/// # 设计说明
/// 这是一个抽象接口，具体的主题实现由 pajo crate 提供。
/// 使用 trait object (`dyn Theme`) 可以在不依赖具体类型的情况下访问主题信息。
///
/// # 线程安全
/// Theme trait 要求实现 Send 和 Sync，以支持多线程渲染。
pub trait Theme: Send + Sync {
    /// 获取主题名称
    fn name(&self) -> &str;

    /// 获取是否为深色主题
    fn is_dark(&self) -> bool;

    /// 获取文本颜色
    fn text_color(&self) -> (f32, f32, f32, f32);

    /// 获取背景颜色
    fn background_color(&self) -> (f32, f32, f32, f32);

    /// 获取强调色
    fn accent_color(&self) -> (f32, f32, f32, f32);

    /// 获取代码块背景色
    fn code_background(&self) -> (f32, f32, f32, f32);

    /// 获取引用块边框色
    fn quote_border_color(&self) -> (f32, f32, f32, f32);

    /// 获取链接颜色
    fn link_color(&self) -> (f32, f32, f32, f32);

    /// 获取标题字体大小（级别 1-6）
    ///
    /// # 参数
    /// - `level`: 标题级别 (1-6)
    fn heading_font_size(&self, level: u8) -> f32;

    /// 获取正文字体大小
    fn body_font_size(&self) -> f32;

    /// 获取代码字体大小
    fn code_font_size(&self) -> f32;

    /// 获取行高倍数
    fn line_height(&self) -> f32;
}

/// 渲染上下文
///
/// 提供渲染块所需的所有信息和操作。
///
/// # 设计说明
/// 这是一个抽象接口，将渲染逻辑与具体的 GUI 框架解耦。
/// 具体的实现由 pajo crate 提供，封装 egui 等框架的具体操作。
///
/// # 核心功能
/// - 访问当前文档和主题
/// - 获取当前渲染位置和可用空间
/// - 添加 UI 元素（文本、间距等）
///
/// # 线程安全
/// RenderContext trait 不要求 Send + Sync，因为渲染通常在主线程进行。
/// 但具体实现可能有自己的线程安全要求。
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::{RenderContext, RenderResult, BlockRenderer};
/// use pajo_core::model::Block;
///
/// struct MyRenderer;
///
/// impl BlockRenderer for MyRenderer {
///     fn render(&self, block: &Block, ctx: &mut dyn RenderContext) -> RenderResult {
///         // 获取主题信息
///         let theme = ctx.theme();
///         let text_color = theme.text_color();
///
///         // 获取文档信息
///         let doc = ctx.document();
///
///         // 获取当前块 ID
///         let block_id = ctx.current_block_id();
///
///         // 渲染内容
///         ctx.add_space(10.0);
///         ctx.label("Hello, World!");
///
///         RenderResult::ok()
///     }
///
///     fn supports(&self, block: &Block) -> bool {
///         true
///     }
/// }
/// ```
pub trait RenderContext {
    /// 获取当前主题
    ///
    /// 返回主题接口的引用，用于获取颜色、字体等信息。
    fn theme(&self) -> &dyn Theme;

    /// 获取当前文档
    ///
    /// 返回当前正在渲染的文档。
    fn document(&self) -> &Document;

    /// 获取当前块 ID
    ///
    /// 返回当前正在渲染的块的唯一标识符。
    fn current_block_id(&self) -> &BlockId;

    /// 添加垂直间距
    ///
    /// 在当前渲染位置添加指定高度的垂直空白。
    ///
    /// # 参数
    /// - `amount`: 间距高度（像素）
    fn add_space(&mut self, amount: f32);

    /// 渲染文本标签
    ///
    /// 在当前渲染位置添加文本标签。
    ///
    /// # 参数
    /// - `text`: 要显示的文本内容
    ///
    /// # 设计说明
    /// 这是一个基础的文本渲染方法，具体样式由主题决定。
    /// 如需更复杂的文本渲染（如富文本），可以使用其他方法或直接访问底层 UI 框架。
    fn label(&mut self, text: &str);

    /// 获取可用宽度
    ///
    /// 返回当前可用于渲染的水平空间宽度（像素）。
    fn available_width(&self) -> f32;

    /// 获取可用矩形区域
    ///
    /// 返回当前可用于渲染的矩形区域。
    fn available_rect(&self) -> Rect;
}

// ============================================================================
// 渲染结果
// ============================================================================

/// 渲染结果
///
/// 表示块渲染操作的返回结果。
///
/// # 变体说明
/// - `Ok`: 渲染成功，停止处理
/// - `Continue`: 渲染成功，继续处理子元素
/// - `UseDefault`: 使用默认渲染器
/// - `Error`: 渲染失败
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderResult {
    /// 渲染成功
    ///
    /// 表示渲染已完成，不需要进一步处理。
    Ok,

    /// 渲染成功，继续处理子元素
    ///
    /// 表示当前块已渲染，但需要继续处理其子元素。
    /// 适用于包含嵌套块的块类型（如 Quote、ListItem）。
    Continue,

    /// 使用默认渲染器
    ///
    /// 表示当前渲染器无法处理此块，应该使用默认渲染器。
    /// 用于实现渲染器链：当自定义渲染器不支持时，回退到默认渲染器。
    UseDefault,

    /// 渲染失败
    ///
    /// 表示渲染过程中发生错误。
    /// 包含错误信息字符串。
    Error(String),
}

impl RenderResult {
    /// 创建成功的渲染结果
    pub fn ok() -> Self {
        Self::Ok
    }

    /// 创建继续处理的渲染结果
    pub fn continue_processing() -> Self {
        Self::Continue
    }

    /// 使用默认渲染器
    pub fn use_default() -> Self {
        Self::UseDefault
    }

    /// 创建错误的渲染结果
    ///
    /// # 参数
    /// - `message`: 错误信息
    pub fn error(message: impl Into<String>) -> Self {
        Self::Error(message.into())
    }

    /// 检查是否成功
    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok | Self::Continue)
    }

    /// 检查是否需要使用默认渲染器
    pub fn should_use_default(&self) -> bool {
        matches!(self, Self::UseDefault)
    }

    /// 检查是否为错误
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error(_))
    }
}

/// 块渲染器 trait
///
/// 所有块渲染器必须实现此 trait，用于将 Block 渲染到 UI。
///
/// # 线程安全
/// BlockRenderer 必须实现 Send 和 Sync，以支持多线程渲染。
///
/// # 重要约束
/// 内置块类型（Heading、Paragraph 等）使用内置渲染器，不可覆盖。
/// 插件只能为 BlockKind::Custom 注册渲染器。
///
/// # 设计说明
/// - `render`: 渲染块的核心方法（泛型方法，接受任何实现了 RenderContext 的上下文）
/// - `supports`: 检查是否支持渲染指定块
/// - `priority`: 渲染器优先级（数值越大优先级越高）
///
/// # 注意
/// render 方法是泛型方法，可以接受任何实现了 RenderContext trait 的上下文类型。
/// 这样设计的好处是：
/// - 渲染器不需要在类型定义时指定上下文类型
/// - 同一个渲染器可以用于不同的渲染上下文
/// - 更符合 Rust 的 trait 约束习惯
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::{BlockRenderer, RenderContext, RenderResult};
/// use pajo_core::model::Block;
///
/// struct CustomBlockRenderer;
///
/// impl BlockRenderer for CustomBlockRenderer {
///     fn render(&self, block: &Block, ctx: &mut dyn RenderContext) -> RenderResult {
///         // 获取主题信息
///         let theme = ctx.theme();
///         let text_color = theme.text_color();
///
///         // 获取文档信息
///         let doc = ctx.document();
///
///         // 渲染内容
///         ctx.add_space(10.0);
///         ctx.label("Hello, World!");
///
///         RenderResult::ok()
///     }
///
///     fn supports(&self, block: &Block) -> bool {
///         // 只支持特定类型的自定义块
///         matches!(
///             &block.kind,
///             pajo_core::model::BlockKind::Custom { block_type, .. } if block_type == "my_custom_type"
///         )
///     }
///
///     fn priority(&self) -> i32 {
///         10  // 高优先级
///     }
/// }
/// ```
pub trait BlockRenderer: Send + Sync {
    fn render(&self, block: &Block, ctx: &mut dyn RenderContext) -> RenderResult;

    fn supports(&self, block: &Block) -> bool;

    fn priority(&self) -> i32 {
        0
    }
}

/// 内置块类型列表
///
/// 这些块类型使用内置渲染器，插件不能覆盖。
pub const BUILTIN_BLOCK_TYPES: &[&str] = &[
    "heading",
    "paragraph",
    "code",
    "quote",
    "list_item",
    "image",
    "table",
    "divider",
    "collapsible",
    "attachment",
];

/// 检查是否为内置块类型
///
/// # 参数
/// - `block_type`: 块类型标识
///
/// # 返回值
/// 如果是内置块类型，返回 true。
pub fn is_builtin_block_type(block_type: &str) -> bool {
    BUILTIN_BLOCK_TYPES.contains(&block_type)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::block::{BlockKind, SourceInfo};
    use crate::model::Document;

    /// 测试主题
    struct TestTheme {
        name: String,
        is_dark: bool,
    }

    impl Theme for TestTheme {
        fn name(&self) -> &str {
            &self.name
        }

        fn is_dark(&self) -> bool {
            self.is_dark
        }

        fn text_color(&self) -> (f32, f32, f32, f32) {
            (0.0, 0.0, 0.0, 1.0)
        }

        fn background_color(&self) -> (f32, f32, f32, f32) {
            (1.0, 1.0, 1.0, 1.0)
        }

        fn accent_color(&self) -> (f32, f32, f32, f32) {
            (0.0, 0.5, 1.0, 1.0)
        }

        fn code_background(&self) -> (f32, f32, f32, f32) {
            (0.95, 0.95, 0.95, 1.0)
        }

        fn quote_border_color(&self) -> (f32, f32, f32, f32) {
            (0.7, 0.7, 0.7, 1.0)
        }

        fn link_color(&self) -> (f32, f32, f32, f32) {
            (0.0, 0.0, 0.8, 1.0)
        }

        fn heading_font_size(&self, level: u8) -> f32 {
            match level {
                1 => 32.0,
                2 => 28.0,
                3 => 24.0,
                4 => 20.0,
                5 => 18.0,
                6 => 16.0,
                _ => 16.0,
            }
        }

        fn body_font_size(&self) -> f32 {
            16.0
        }

        fn code_font_size(&self) -> f32 {
            14.0
        }

        fn line_height(&self) -> f32 {
            1.5
        }
    }

    /// 测试渲染上下文（用于测试）
    struct TestContext {
        document: Document,
        current_block_id: BlockId,
        theme: TestTheme,
        available_width: f32,
    }

    impl RenderContext for TestContext {
        fn theme(&self) -> &dyn Theme {
            &self.theme
        }

        fn document(&self) -> &Document {
            &self.document
        }

        fn current_block_id(&self) -> &BlockId {
            &self.current_block_id
        }

        fn add_space(&mut self, _amount: f32) {
            // 测试实现，什么都不做
        }

        fn label(&mut self, _text: &str) {
            // 测试实现，什么都不做
        }

        fn available_width(&self) -> f32 {
            self.available_width
        }

        fn available_rect(&self) -> Rect {
            Rect::new(0.0, 0.0, self.available_width, 1000.0)
        }
    }

    /// 测试渲染器
    struct TestRenderer {
        priority: i32,
    }

    impl TestRenderer {
        fn new(priority: i32) -> Self {
            Self { priority }
        }
    }

    impl BlockRenderer for TestRenderer {
        fn render(&self, _block: &Block, _ctx: &mut dyn RenderContext) -> RenderResult {
            RenderResult::ok()
        }

        fn supports(&self, block: &Block) -> bool {
            block.kind.is_custom()
        }

        fn priority(&self) -> i32 {
            self.priority
        }
    }

    fn create_test_block() -> Block {
        Block::new(
            BlockKind::custom("test_type", serde_json::json!({"key": "value"})),
            SourceInfo::core("test.md", 1..2),
        )
    }

    fn create_test_document() -> Document {
        let source = crate::model::document::Source::single("test.md");
        Document::new(source, vec![create_test_block()])
    }

    #[test]
    fn test_render_result_ok() {
        let result = RenderResult::ok();
        assert!(result.is_ok());
        assert!(!result.should_use_default());
        assert!(!result.is_error());
    }

    #[test]
    fn test_render_result_continue() {
        let result = RenderResult::continue_processing();
        assert!(result.is_ok());
        assert!(!result.should_use_default());
        assert!(!result.is_error());
    }

    #[test]
    fn test_render_result_use_default() {
        let result = RenderResult::use_default();
        assert!(!result.is_ok());
        assert!(result.should_use_default());
        assert!(!result.is_error());
    }

    #[test]
    fn test_render_result_error() {
        let result = RenderResult::error("Test error");
        assert!(!result.is_ok());
        assert!(!result.should_use_default());
        assert!(result.is_error());
    }

    #[test]
    fn test_block_renderer() {
        let renderer = TestRenderer::new(10);
        let block = create_test_block();

        assert!(renderer.supports(&block));
        assert_eq!(renderer.priority(), 10);
    }

    #[test]
    fn test_block_renderer_render() {
        let renderer = TestRenderer::new(10);
        let block = create_test_block();
        let doc = create_test_document();
        let mut ctx = TestContext {
            document: doc,
            current_block_id: BlockId::new(),
            theme: TestTheme {
                name: "default".to_string(),
                is_dark: false,
            },
            available_width: 800.0,
        };

        let result = renderer.render(&block, &mut ctx);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_context() {
        let doc = create_test_document();
        let ctx = TestContext {
            document: doc,
            current_block_id: BlockId::new(),
            theme: TestTheme {
                name: "dark".to_string(),
                is_dark: true,
            },
            available_width: 800.0,
        };

        assert_eq!(ctx.theme().name(), "dark");
        assert!(ctx.theme().is_dark());
        assert_eq!(ctx.document().blocks().len(), 1);
        assert_eq!(ctx.available_width(), 800.0);
    }

    #[test]
    fn test_rect() {
        let rect = Rect::new(0.0, 0.0, 100.0, 200.0);
        assert_eq!(rect.width(), 100.0);
        assert_eq!(rect.height(), 200.0);
        assert!(rect.is_valid());

        let zero_rect = Rect::zero();
        assert_eq!(zero_rect.width(), 0.0);
        assert_eq!(zero_rect.height(), 0.0);
        assert!(!zero_rect.is_valid());
    }

    #[test]
    fn test_is_builtin_block_type() {
        assert!(is_builtin_block_type("heading"));
        assert!(is_builtin_block_type("paragraph"));
        assert!(is_builtin_block_type("code"));
        assert!(!is_builtin_block_type("custom_type"));
        assert!(!is_builtin_block_type("my_plugin_block"));
    }
}
