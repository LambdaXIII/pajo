//! 块渲染器 trait 定义
//!
//! 本模块定义了块渲染器的核心接口和抽象类型：
//! - [`Rect`]: 矩形区域，表示可用渲染空间
//! - [`Theme`]: 主题接口，提供颜色和样式信息
//! - [`RenderContext`]: 渲染上下文，提供渲染所需的全部信息
//! - [`BlockRenderer`]: 块渲染器 trait，用于将 Block 渲染到 UI
//! - [`BlockRendererFactory`]: 块渲染器工厂 trait，用于创建渲染器实例
//! - [`RenderResult`]: 渲染结果枚举
//!
//! # 设计说明
//! 由于 pajo-core 不能依赖具体的 GUI 框架（如 egui），本模块定义了抽象接口：
//! - `Theme` trait 使用 trait object (`dyn Theme`) 避免依赖具体类型
//! - `RenderContext` trait 提供渲染所需的所有操作
//! - `Rect` 是一个简单的值类型，可转换为具体的 GUI 矩形类型

use crate::model::Block;

// ============================================================================
// 渲染结果
// ============================================================================

/// 渲染结果
///
/// 表示块渲染操作的返回状态。
///
/// # 变体说明
/// - `Ok`: 渲染成功完成
/// - `UseDefault`: 使用默认渲染（渲染器无法处理此块类型）
/// - `Error`: 渲染过程中发生错误
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderResult {
    /// 渲染成功
    Ok,
    /// 使用默认渲染
    UseDefault,
    /// 渲染错误
    Error,
}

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

/// 渲染样式
///
/// 定义文本渲染时可应用的各种样式。
///
/// # 设计说明
/// 样式采用栈式管理，支持样式的嵌套和组合。渲染器通过样式栈
/// 追踪当前激活的样式，确保样式正确应用到文本片段。
///
/// # 样式优先级
/// 当多个样式同时激活时，后推送的样式会与之前的样式叠加。
/// 例如，同时激活 Bold 和 Italic 会产生粗斜体效果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    /// 粗体
    ///
    /// 增加文本字重，使其更加醒目。
    Bold,
    
    /// 斜体
    ///
    /// 文本倾斜显示，常用于强调或引用。
    Italic,
    
    /// 删除线
    ///
    /// 在文本中间绘制水平线，表示已删除或废弃。
    Strikethrough,
    
    /// 行内代码
    ///
    /// 使用等宽字体和特殊背景显示，用于代码片段。
    Code,
    
    /// 链接
    ///
    /// 表示可点击的超链接文本。
    Link,
    
    /// 自定义颜色
    ///
    /// 使用 RGBA 格式指定文本颜色。
    ///
    /// # 参数
    /// 元组包含四个 f32 值：(红, 绿, 蓝, 透明度)，范围 0.0-1.0
    Color((f32, f32, f32, f32)),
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
/// - 访问当前主题
/// - 获取当前渲染位置和可用空间
/// - 添加 UI 元素（文本、间距等）
///
/// # 线程安全
/// RenderContext trait 不要求 Send + Sync，因为渲染通常在主线程进行。
/// 但具体实现可能有自己的线程安全要求。
pub trait RenderContext {
    /// 获取当前主题
    ///
    /// 返回主题接口的引用，用于获取颜色、字体等信息。
    fn theme(&self) -> &dyn Theme;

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
    fn label(&mut self, text: &str);

    /// 获取可用宽度
    ///
    /// 返回当前可用于渲染的水平空间宽度（像素）。
    fn available_width(&self) -> f32;

    /// 获取可用矩形区域
    ///
    /// 返回当前可用于渲染的矩形区域。
    fn available_rect(&self) -> Rect;
    
    /// 推送样式到样式栈
    ///
    /// 将指定样式添加到样式栈顶部，后续渲染的文本将应用此样式。
    ///
    /// # 参数
    /// - `style`: 要推送的样式
    ///
    /// # 设计说明
    /// 样式栈支持嵌套，可以连续推送多个样式。
    /// 所有激活的样式会叠加应用到文本上。
    ///
    /// # 示例
    /// ```no_run
    /// use pajo_core::plugin::{RenderContext, Style};
    ///
    /// fn render_bold_italic(ctx: &mut dyn RenderContext) {
    ///     ctx.push_style(Style::Bold);
    ///     ctx.push_style(Style::Italic);
    ///     ctx.label("Bold and Italic");
    ///     ctx.pop_style();
    ///     ctx.pop_style();
    /// }
    /// ```
    fn push_style(&mut self, style: Style);
    
    /// 弹出样式栈顶样式
    ///
    /// 移除样式栈顶部的样式，恢复到之前的样式状态。
    ///
    /// # 设计说明
    /// 每次调用 `push_style` 后，都应该在适当的时候调用 `pop_style`
    /// 以保持样式栈的平衡。建议使用 RAII 模式管理样式生命周期。
    fn pop_style(&mut self);
    
    /// 获取当前累积样式
    ///
    /// 返回样式栈中所有激活样式的列表。
    ///
    /// # 返回值
    /// 返回当前激活的所有样式，按推送顺序排列（最早的在前）。
    ///
    /// # 设计说明
    /// 此方法用于查询当前样式状态，帮助渲染器决定如何渲染文本。
    fn current_style(&self) -> Vec<Style>;
}

// ============================================================================
// 块渲染器
// ============================================================================

/// 块渲染器 trait
///
/// 所有块渲染器必须实现此 trait，用于将 Block 渲染到 UI。
///
/// # 线程安全
/// BlockRenderer 必须实现 Send，以支持在不同线程创建和传递。
/// 但渲染操作本身通常在主线程进行。
///
/// # 设计说明
/// - `render`: 渲染块的核心方法
/// - `needs_update`: 检查是否需要更新
/// - `update`: 更新渲染器状态
/// - `estimate_height`: 预估渲染高度
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::{BlockRenderer, RenderContext};
///
/// struct CustomBlockRenderer;
///
/// impl BlockRenderer for CustomBlockRenderer {
///     fn render(&mut self, ctx: &mut dyn RenderContext) {
///         // 渲染逻辑...
///         ctx.label("Hello, World!");
///     }
///
///     fn update(&mut self) {
///         // 更新状态...
///     }
///
///     fn estimate_height(&self, _available_width: f32) -> f32 {
///         // 预估高度
///         20.0
///     }
/// }
/// ```
pub trait BlockRenderer: Send {
    /// 渲染块
    ///
    /// # 参数
    /// - `ctx`: 渲染上下文
    ///
    /// # 设计说明
    /// 此方法执行实际的渲染操作，使用提供的上下文添加 UI 元素。
    fn render(&mut self, ctx: &mut dyn RenderContext);

    /// 检查是否需要更新
    ///
    /// # 返回值
    /// 如果需要重新渲染，返回 true。
    ///
    /// # 默认实现
    /// 默认返回 false，表示不需要更新。
    fn needs_update(&self) -> bool {
        false
    }

    /// 更新渲染器状态
    ///
    /// # 设计说明
    /// 当 needs_update 返回 true 时，此方法会被调用来更新渲染器状态。
    fn update(&mut self);

    /// 预估渲染高度
    ///
    /// # 参数
    /// - `available_width`: 可用宽度（像素）
    ///
    /// # 返回值
    /// 返回预估的渲染高度（像素）。
    ///
    /// # 设计说明
    /// 用于布局计算，帮助确定滚动区域和虚拟列表的项高度。
    fn estimate_height(&self, available_width: f32) -> f32;
}

/// 块渲染器工厂 trait
///
/// 用于创建特定块类型的渲染器实例。
///
/// # 线程安全
/// BlockRendererFactory 必须实现 Send 和 Sync，以支持多线程环境。
///
/// # 设计说明
/// - `block_type_id`: 返回支持的块类型标识
/// - `priority`: 返回工厂优先级（数值越大优先级越高）
/// - `create`: 创建渲染器实例
///
/// # 示例
/// ```no_run
/// use pajo_core::plugin::{BlockRenderer, BlockRendererFactory, RenderContext};
/// use pajo_core::model::Block;
///
/// struct MyRendererFactory;
///
/// impl BlockRendererFactory for MyRendererFactory {
///     fn block_type_id(&self) -> &'static str {
///         "my_custom_block"
///     }
///
///     fn priority(&self) -> i32 {
///         10
///     }
///
///     fn create(&self, block: &dyn Block) -> Box<dyn BlockRenderer> {
///         Box::new(MyRenderer::new(block))
///     }
/// }
///
/// struct MyRenderer;
///
/// impl MyRenderer {
///     fn new(_block: &dyn Block) -> Self {
///         Self
///     }
/// }
///
/// impl BlockRenderer for MyRenderer {
///     fn render(&mut self, ctx: &mut dyn RenderContext) {
///         ctx.label("Custom Block");
///     }
///
///     fn update(&mut self) {
///         // 更新状态...
///     }
///
///     fn estimate_height(&self, _available_width: f32) -> f32 {
///         20.0
///     }
/// }
/// ```
pub trait BlockRendererFactory: Send + Sync {
    /// 返回支持的块类型标识
    ///
    /// # 返回值
    /// 返回此工厂可以创建渲染器的块类型标识符。
    fn block_type_id(&self) -> &'static str;

    /// 返回工厂优先级
    ///
    /// # 返回值
    /// 返回优先级数值，数值越大优先级越高。
    ///
    /// # 设计说明
    /// 当多个工厂支持同一块类型时，优先级高的工厂会被使用。
    fn priority(&self) -> i32;

    /// 创建渲染器实例
    ///
    /// # 参数
    /// - `block`: 要渲染的块
    ///
    /// # 返回值
    /// 返回创建的渲染器实例。
    fn create(&self, block: &dyn Block) -> Box<dyn BlockRenderer>;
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
    use crate::core::BlockId;
    use crate::model::block::SourceInfo;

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
        theme: TestTheme,
        available_width: f32,
        style_stack: Vec<Style>,
    }

    impl RenderContext for TestContext {
        fn theme(&self) -> &dyn Theme {
            &self.theme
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

        fn push_style(&mut self, style: Style) {
            self.style_stack.push(style);
        }

        fn pop_style(&mut self) {
            self.style_stack.pop();
        }

        fn current_style(&self) -> Vec<Style> {
            self.style_stack.clone()
        }
    }

    /// 测试渲染器
    struct TestRenderer {
        needs_update: bool,
        height: f32,
    }

    impl TestRenderer {
        fn new(height: f32) -> Self {
            Self {
                needs_update: false,
                height,
            }
        }

        fn with_needs_update(mut self, needs_update: bool) -> Self {
            self.needs_update = needs_update;
            self
        }
    }

    impl BlockRenderer for TestRenderer {
        fn render(&mut self, _ctx: &mut dyn RenderContext) {
            // 测试实现
        }

        fn needs_update(&self) -> bool {
            self.needs_update
        }

        fn update(&mut self) {
            self.needs_update = false;
        }

        fn estimate_height(&self, _available_width: f32) -> f32 {
            self.height
        }
    }

    /// 测试块类型
    struct TestBlock {
        id: BlockId,
        source: SourceInfo,
    }

    impl TestBlock {
        fn new() -> Self {
            Self {
                id: BlockId::new(),
                source: SourceInfo::core("test.md", 1..2),
            }
        }
    }

    impl Block for TestBlock {
        fn id(&self) -> BlockId {
            self.id.clone()
        }

        fn source(&self) -> &SourceInfo {
            &self.source
        }

        fn block_type_id(&self) -> &'static str {
            "test"
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn clone_box(&self) -> Box<dyn Block> {
            Box::new(TestBlock {
                id: self.id.clone(),
                source: self.source.clone(),
            })
        }

        fn fmt_debug(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("TestBlock")
                .field("id", &self.id)
                .field("source", &self.source)
                .finish()
        }
    }

    /// 测试渲染器工厂
    struct TestRendererFactory {
        priority: i32,
    }

    impl TestRendererFactory {
        fn new(priority: i32) -> Self {
            Self { priority }
        }
    }

    impl BlockRendererFactory for TestRendererFactory {
        fn block_type_id(&self) -> &'static str {
            "test"
        }

        fn priority(&self) -> i32 {
            self.priority
        }

        fn create(&self, _block: &dyn Block) -> Box<dyn BlockRenderer> {
            Box::new(TestRenderer::new(20.0))
        }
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
    fn test_render_context() {
        let ctx = TestContext {
            theme: TestTheme {
                name: "dark".to_string(),
                is_dark: true,
            },
            available_width: 800.0,
            style_stack: Vec::new(),
        };

        assert_eq!(ctx.theme().name(), "dark");
        assert!(ctx.theme().is_dark());
        assert_eq!(ctx.available_width(), 800.0);
    }

    #[test]
    fn test_block_renderer() {
        let renderer = TestRenderer::new(50.0);
        assert!(!renderer.needs_update());
        assert_eq!(renderer.estimate_height(800.0), 50.0);
    }

    #[test]
    fn test_block_renderer_with_update() {
        let mut renderer = TestRenderer::new(50.0).with_needs_update(true);
        assert!(renderer.needs_update());

        renderer.update();
        assert!(!renderer.needs_update());
    }

    #[test]
    fn test_block_renderer_factory() {
        let factory = TestRendererFactory::new(10);
        assert_eq!(factory.block_type_id(), "test");
        assert_eq!(factory.priority(), 10);

        let block = TestBlock::new();
        let renderer = factory.create(&block);
        assert_eq!(renderer.estimate_height(800.0), 20.0);
    }

    #[test]
    fn test_is_builtin_block_type() {
        assert!(is_builtin_block_type("heading"));
        assert!(is_builtin_block_type("paragraph"));
        assert!(is_builtin_block_type("code"));
        assert!(!is_builtin_block_type("custom_type"));
        assert!(!is_builtin_block_type("my_plugin_block"));
    }

    #[test]
    fn test_style_stack() {
        let mut ctx = TestContext {
            theme: TestTheme {
                name: "light".to_string(),
                is_dark: false,
            },
            available_width: 800.0,
            style_stack: Vec::new(),
        };

        // 初始状态：样式栈为空
        assert!(ctx.current_style().is_empty());

        // 推送样式
        ctx.push_style(Style::Bold);
        assert_eq!(ctx.current_style(), vec![Style::Bold]);

        ctx.push_style(Style::Italic);
        assert_eq!(ctx.current_style(), vec![Style::Bold, Style::Italic]);

        // 弹出样式
        ctx.pop_style();
        assert_eq!(ctx.current_style(), vec![Style::Bold]);

        ctx.pop_style();
        assert!(ctx.current_style().is_empty());
    }

    #[test]
    fn test_style_equality() {
        // 测试样式相等性
        assert_eq!(Style::Bold, Style::Bold);
        assert_ne!(Style::Bold, Style::Italic);
        
        // 测试颜色样式
        let color1 = Style::Color((1.0, 0.0, 0.0, 1.0));
        let color2 = Style::Color((1.0, 0.0, 0.0, 1.0));
        let color3 = Style::Color((0.0, 1.0, 0.0, 1.0));
        
        assert_eq!(color1, color2);
        assert_ne!(color1, color3);
    }
}
