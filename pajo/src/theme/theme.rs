//! 主题定义
//!
//! 本模块定义了 [`Theme`] 结构体及其相关组件，用于控制应用程序的视觉样式。
//!
//! # 设计原则
//! 1. **分离关注点**: 颜色、排版、间距分别管理
//! 2. **语义化命名**: 使用语义化的颜色名称（如 `text_primary` 而非 `gray_900`）
//! 3. **主题一致性**: 亮色和暗色主题使用相同的结构，便于切换
//!
//! # 架构兼容性
//! 为保持与架构文档一致，提供以下类型别名：
//! - `FontScheme` = `Typography`
//! - `SpacingScheme` = `Spacing`

use egui::{Color32, FontId, Style, TextStyle, Vec2};

use pajo_core::plugin::Theme as ThemeTrait;

/// 主题配置
///
/// 包含应用程序的完整视觉样式配置。
///
/// # 字段说明
/// - `id`: 主题唯一标识符（如 "light", "dark"）
/// - `name`: 主题显示名称（如 "亮色主题"）
/// - `is_dark`: 是否为暗色主题（影响某些 UI 组件的默认行为）
/// - `colors`: 颜色方案
/// - `typography`: 排版设置
/// - `spacing`: 间距设置
#[derive(Clone, Debug)]
pub struct Theme {
    /// 主题唯一标识符
    pub id: String,
    /// 主题显示名称
    pub name: String,
    /// 是否为暗色主题
    pub is_dark: bool,
    /// 颜色方案
    pub colors: ColorScheme,
    /// 排版设置
    pub typography: Typography,
    /// 间距设置
    pub spacing: Spacing,
}

/// 颜色方案
///
/// 定义主题中使用的所有颜色。
///
/// # 设计说明
/// - 使用语义化命名，便于理解和维护
/// - 颜色值使用 `Color32::from_rgb` 定义，格式为 RGB
/// - 亮色和暗色主题使用相同的字段名，但不同的颜色值
///
/// # 架构兼容性
/// - `foreground`: 等同于 `text_primary`，为兼容架构文档而添加
/// - `accent`: 等同于 `primary`，为兼容架构文档而添加
#[derive(Clone, Debug)]
pub struct ColorScheme {
    /// 背景色（主背景）
    pub background: Color32,
    /// 前景色（主要文本颜色，等同于 text_primary）
    pub foreground: Color32,
    /// 强调色（等同于 primary）
    pub accent: Color32,
    /// 表面色（卡片、引用块等背景）
    pub surface: Color32,
    /// 主色调（强调色、链接等）
    pub primary: Color32,
    /// 主要文本颜色
    pub text_primary: Color32,
    /// 次要文本颜色（用于辅助信息）
    pub text_secondary: Color32,
    /// 标题颜色
    pub heading: Color32,
    /// 链接颜色
    pub link: Color32,
    /// 代码块背景色
    pub code_background: Color32,
    /// 代码文本颜色
    pub code_text: Color32,
    /// 列表圆点颜色
    pub list_bullet: Color32,
}

/// 排版设置
///
/// 定义字体和文本样式。
///
/// # 字段说明
/// - `font_family`: 字体族名称
/// - `base_size`: 基础字体大小（像素）
/// - `heading_scale`: 标题缩放比例数组（索引 0 对应 h1，索引 5 对应 h6）
/// - `line_height`: 行高倍数
#[derive(Clone, Debug)]
pub struct Typography {
    /// 字体族名称
    pub font_family: String,
    /// 基础字体大小（像素）
    pub base_size: f32,
    /// 标题缩放比例 [h1, h2, h3, h4, h5, h6]
    pub heading_scale: [f32; 6],
    /// 行高倍数
    pub line_height: f32,
}

/// 间距设置
///
/// 定义各种元素之间的间距。
///
/// # 单位
/// 所有间距值使用逻辑像素（与屏幕分辨率无关）。
#[derive(Clone, Debug)]
pub struct Spacing {
    /// 段落间距
    pub paragraph_gap: f32,
    /// 标题间距
    pub heading_gap: f32,
    /// 列表缩进
    pub list_indent: f32,
    /// 代码块内边距
    pub code_padding: Vec2,
}

impl Theme {
    /// 创建亮色主题
    ///
    /// # 设计说明
    /// - 背景使用纯白色，提供最大对比度
    /// - 文本使用深灰色而非纯黑，减少视觉疲劳
    /// - 主色调使用蓝色，符合常见设计规范
    /// - 代码块使用浅灰色背景，与正文区分
    ///
    /// # 返回值
    /// 配置好的亮色主题实例
    pub fn light() -> Self {
        Self {
            id: "light".to_string(),
            name: "亮色主题".to_string(),
            is_dark: false,
            colors: ColorScheme {
                // 纯白背景
                background: Color32::from_rgb(255, 255, 255),
                // 前景色（等同于 text_primary）
                foreground: Color32::from_rgb(33, 37, 41),
                // 强调色（等同于 primary）
                accent: Color32::from_rgb(0, 123, 255),
                // 浅灰表面色（用于卡片等）
                surface: Color32::from_rgb(248, 249, 250),
                // 蓝色主色调
                primary: Color32::from_rgb(0, 123, 255),
                // 深灰主文本
                text_primary: Color32::from_rgb(33, 37, 41),
                // 中灰次要文本
                text_secondary: Color32::from_rgb(108, 117, 125),
                // 标题使用主文本色
                heading: Color32::from_rgb(33, 37, 41),
                // 链接使用主色调
                link: Color32::from_rgb(0, 123, 255),
                // 代码块浅灰背景
                code_background: Color32::from_rgb(241, 243, 245),
                // 代码文本深红色
                code_text: Color32::from_rgb(201, 41, 41),
                // 列表圆点使用次要文本色
                list_bullet: Color32::from_rgb(108, 117, 125),
            },
            typography: Typography {
                font_family: "system-ui".to_string(),
                // 基础字体大小 16px，适合大多数显示器
                base_size: 16.0,
                // 标题缩放比例：h1=2x, h2=1.75x, h3=1.5x, h4=1.25x, h5=1.125x, h6=1x
                heading_scale: [2.0, 1.75, 1.5, 1.25, 1.125, 1.0],
                // 行高 1.6 倍，提供舒适的阅读体验
                line_height: 1.6,
            },
            spacing: Spacing {
                // 段落间距 12px
                paragraph_gap: 12.0,
                // 标题间距 16px
                heading_gap: 16.0,
                // 列表缩进 24px
                list_indent: 24.0,
                // 代码块内边距 12x8
                code_padding: Vec2::new(12.0, 8.0),
            },
        }
    }

    /// 创建暗色主题
    ///
    /// # 设计说明
    /// - 背景使用深灰色而非纯黑，减少对比度冲击
    /// - 文本使用浅灰色，确保可读性
    /// - 主色调使用柔和的蓝色，适合暗色环境
    /// - 代码块使用更深的背景色，与正文区分
    ///
    /// # 返回值
    /// 配置好的暗色主题实例
    pub fn dark() -> Self {
        Self {
            id: "dark".to_string(),
            name: "暗色主题".to_string(),
            is_dark: true,
            colors: ColorScheme {
                // 深灰背景（非纯黑，减少视觉疲劳）
                background: Color32::from_rgb(30, 30, 30),
                // 前景色（等同于 text_primary）
                foreground: Color32::from_rgb(232, 232, 232),
                // 强调色（等同于 primary）
                accent: Color32::from_rgb(100, 149, 237),
                // 更深的表面色
                surface: Color32::from_rgb(40, 40, 40),
                // 柔和的蓝色主色调
                primary: Color32::from_rgb(100, 149, 237),
                // 浅灰主文本
                text_primary: Color32::from_rgb(232, 232, 232),
                // 中灰次要文本
                text_secondary: Color32::from_rgb(160, 160, 160),
                // 标题使用主文本色
                heading: Color32::from_rgb(232, 232, 232),
                // 链接使用主色调
                link: Color32::from_rgb(100, 149, 237),
                // 代码块深灰背景
                code_background: Color32::from_rgb(50, 50, 50),
                // 代码文本浅红色
                code_text: Color32::from_rgb(255, 121, 121),
                // 列表圆点使用次要文本色
                list_bullet: Color32::from_rgb(160, 160, 160),
            },
            typography: Typography {
                font_family: "system-ui".to_string(),
                // 与亮色主题保持一致
                base_size: 16.0,
                heading_scale: [2.0, 1.75, 1.5, 1.25, 1.125, 1.0],
                line_height: 1.6,
            },
            spacing: Spacing {
                // 与亮色主题保持一致
                paragraph_gap: 12.0,
                heading_gap: 16.0,
                list_indent: 24.0,
                code_padding: Vec2::new(12.0, 8.0),
            },
        }
    }

    /// 转换为 egui Style
    ///
    /// 将主题配置转换为 egui 的 Style 结构体，
    /// 用于设置全局样式。
    ///
    /// # 返回值
    /// egui Style 实例
    ///
    /// # 转换说明
    /// - 背景色映射到 `window_fill` 和 `panel_fill`
    /// - 表面色映射到 `extreme_bg_color`
    /// - 文本样式映射到 `text_styles`
    pub fn style(&self) -> Style {
        let mut style = Style::default();

        // 设置窗口和面板背景色
        style.visuals.window_fill = self.colors.background;
        style.visuals.panel_fill = self.colors.background;
        style.visuals.extreme_bg_color = self.colors.surface;

        // 设置控件背景色
        style.visuals.widgets.noninteractive.bg_fill = self.colors.surface;
        style.visuals.widgets.inactive.bg_fill = self.colors.surface;

        // 设置文本样式
        // 每种文本类型使用不同的字体大小
        style.text_styles = [
            // 标题使用最大的缩放比例
            (TextStyle::Heading, FontId::proportional(self.typography.base_size * self.typography.heading_scale[0])),
            // 正文使用基础大小
            (TextStyle::Body, FontId::proportional(self.typography.base_size)),
            // 等宽字体使用基础大小
            (TextStyle::Monospace, FontId::monospace(self.typography.base_size)),
            // 按钮使用基础大小
            (TextStyle::Button, FontId::proportional(self.typography.base_size)),
            // 小字使用 0.85 倍大小
            (TextStyle::Small, FontId::proportional(self.typography.base_size * 0.85)),
        ].into();

        style
    }

    /// 将 Color32 转换为 (r, g, b, a) 元组
    ///
    /// # 参数
    /// - `color`: egui Color32 颜色值
    ///
    /// # 返回值
    /// (r, g, b, a) 元组，每个分量范围 0.0-1.0
    fn color_to_tuple(color: Color32) -> (f32, f32, f32, f32) {
        (
            color.r() as f32 / 255.0,
            color.g() as f32 / 255.0,
            color.b() as f32 / 255.0,
            color.a() as f32 / 255.0,
        )
    }
}

// ============================================================================
// pajo_core::plugin::Theme trait 实现
// ============================================================================

impl ThemeTrait for Theme {
    fn name(&self) -> &str {
        &self.name
    }

    fn is_dark(&self) -> bool {
        self.is_dark
    }

    fn text_color(&self) -> (f32, f32, f32, f32) {
        Self::color_to_tuple(self.colors.text_primary)
    }

    fn background_color(&self) -> (f32, f32, f32, f32) {
        Self::color_to_tuple(self.colors.background)
    }

    fn accent_color(&self) -> (f32, f32, f32, f32) {
        Self::color_to_tuple(self.colors.accent)
    }

    fn code_background(&self) -> (f32, f32, f32, f32) {
        Self::color_to_tuple(self.colors.code_background)
    }

    fn quote_border_color(&self) -> (f32, f32, f32, f32) {
        Self::color_to_tuple(self.colors.text_secondary)
    }

    fn link_color(&self) -> (f32, f32, f32, f32) {
        Self::color_to_tuple(self.colors.link)
    }

    fn heading_font_size(&self, level: u8) -> f32 {
        let scale = match level {
            1 => self.typography.heading_scale[0],
            2 => self.typography.heading_scale[1],
            3 => self.typography.heading_scale[2],
            4 => self.typography.heading_scale[3],
            5 => self.typography.heading_scale[4],
            6 => self.typography.heading_scale[5],
            _ => 1.0,
        };
        self.typography.base_size * scale
    }

    fn body_font_size(&self) -> f32 {
        self.typography.base_size
    }

    fn code_font_size(&self) -> f32 {
        self.typography.base_size
    }

    fn line_height(&self) -> f32 {
        self.typography.line_height
    }
}

// ============================================================================
// 类型别名（架构兼容性）
// ============================================================================

/// 字体配置方案（类型别名）
///
/// 为保持与架构文档一致，`FontScheme` 是 `Typography` 的类型别名。
pub type FontScheme = Typography;

/// 间距配置方案（类型别名）
///
/// 为保持与架构文档一致，`SpacingScheme` 是 `Spacing` 的类型别名。
pub type SpacingScheme = Spacing;

// ============================================================================
// 单元测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// 测试亮色主题创建
    #[test]
    fn test_light_theme_creation() {
        let theme = Theme::light();
        
        // 验证基本属性
        assert_eq!(theme.id, "light");
        assert_eq!(theme.name, "亮色主题");
        assert!(!theme.is_dark);
        
        // 验证架构兼容性字段
        assert_eq!(theme.colors.foreground, theme.colors.text_primary);
        assert_eq!(theme.colors.accent, theme.colors.primary);
    }

    /// 测试暗色主题创建
    #[test]
    fn test_dark_theme_creation() {
        let theme = Theme::dark();
        
        // 验证基本属性
        assert_eq!(theme.id, "dark");
        assert_eq!(theme.name, "暗色主题");
        assert!(theme.is_dark);
        
        // 验证架构兼容性字段
        assert_eq!(theme.colors.foreground, theme.colors.text_primary);
        assert_eq!(theme.colors.accent, theme.colors.primary);
    }

    /// 测试颜色方案字段一致性
    #[test]
    fn test_color_scheme_consistency() {
        let light = Theme::light();
        let dark = Theme::dark();
        
        // 亮色主题：foreground 应等于 text_primary
        assert_eq!(light.colors.foreground, light.colors.text_primary);
        // 亮色主题：accent 应等于 primary
        assert_eq!(light.colors.accent, light.colors.primary);
        
        // 暗色主题：foreground 应等于 text_primary
        assert_eq!(dark.colors.foreground, dark.colors.text_primary);
        // 暗色主题：accent 应等于 primary
        assert_eq!(dark.colors.accent, dark.colors.primary);
    }

    /// 测试排版设置默认值
    #[test]
    fn test_typography_defaults() {
        let theme = Theme::light();
        
        assert_eq!(theme.typography.font_family, "system-ui");
        assert_eq!(theme.typography.base_size, 16.0);
        assert_eq!(theme.typography.line_height, 1.6);
        
        // 验证标题缩放比例
        assert_eq!(theme.typography.heading_scale[0], 2.0);   // h1
        assert_eq!(theme.typography.heading_scale[5], 1.0);   // h6
    }

    /// 测试间距设置默认值
    #[test]
    fn test_spacing_defaults() {
        let theme = Theme::light();
        
        assert_eq!(theme.spacing.paragraph_gap, 12.0);
        assert_eq!(theme.spacing.heading_gap, 16.0);
        assert_eq!(theme.spacing.list_indent, 24.0);
        assert_eq!(theme.spacing.code_padding.x, 12.0);
        assert_eq!(theme.spacing.code_padding.y, 8.0);
    }

    /// 测试类型别名
    #[test]
    fn test_type_aliases() {
        // 验证 FontScheme 是 Typography 的别名
        let font_scheme: FontScheme = Typography {
            font_family: "test".to_string(),
            base_size: 14.0,
            heading_scale: [1.0; 6],
            line_height: 1.5,
        };
        assert_eq!(font_scheme.font_family, "test");
        
        // 验证 SpacingScheme 是 Spacing 的别名
        let spacing_scheme: SpacingScheme = Spacing {
            paragraph_gap: 10.0,
            heading_gap: 15.0,
            list_indent: 20.0,
            code_padding: Vec2::new(8.0, 4.0),
        };
        assert_eq!(spacing_scheme.paragraph_gap, 10.0);
    }

    /// 测试主题转换为 egui Style
    #[test]
    fn test_theme_to_style() {
        let theme = Theme::light();
        let style = theme.style();
        
        // 验证背景色正确映射
        assert_eq!(style.visuals.window_fill, theme.colors.background);
        assert_eq!(style.visuals.panel_fill, theme.colors.background);
    }

    /// 测试主题克隆
    #[test]
    fn test_theme_clone() {
        let theme1 = Theme::light();
        let theme2 = theme1.clone();
        
        assert_eq!(theme1.id, theme2.id);
        assert_eq!(theme1.name, theme2.name);
        assert_eq!(theme1.colors.background, theme2.colors.background);
    }
}
