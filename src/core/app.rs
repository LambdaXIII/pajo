//! 应用程序主结构体
//!
//! 本文件定义了 Pajo 的核心应用程序结构体 [`PajoApp`]，它是整个应用程序的入口点。
//!
//! # 设计架构
//! ```text
//! ┌─────────────────────────────────────────────────────────┐
//! │                      PajoApp                            │
//! │  ┌─────────────────┐  ┌─────────────────────────────┐  │
//! │  │  ThemeManager   │  │        Document             │  │
//! │  │  (主题管理)      │  │    (当前显示的文档)          │  │
//! │  └─────────────────┘  └─────────────────────────────┘  │
//! └─────────────────────────────────────────────────────────┘
//! ```
//!
//! # 主要职责
//! 1. **字体系统初始化**: 加载系统中文字体，确保中文正确显示
//! 2. **主题管理**: 维护当前主题状态，支持亮色/暗色切换
//! 3. **文档渲染**: 将文档模型渲染到 UI
//! 4. **UI 布局**: 管理顶部工具栏和中央阅读区域

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

use crate::model::Document;
use crate::theme::ThemeManager;

/// Pajo 应用程序主结构体
///
/// 这是整个应用程序的核心，实现了 `eframe::App` trait，
/// 负责管理应用程序的状态和渲染逻辑。
///
/// # 字段说明
/// - `theme_manager`: 主题管理器，负责主题切换和主题数据提供
/// - `document`: 当前显示的文档，使用 `Document` 模型表示
///
/// # 生命周期
/// 1. `new()`: 应用程序创建时调用，初始化字体和状态
/// 2. `update()`: 每帧调用，处理 UI 渲染和交互
pub struct PajoApp {
    /// 主题管理器，负责管理亮色/暗色主题
    theme_manager: ThemeManager,
    /// 当前显示的文档内容
    document: Document,
}

impl PajoApp {
    /// 创建新的应用程序实例
    ///
    /// # 参数
    /// - `cc`: eframe 创建上下文，提供 egui 上下文访问
    ///
    /// # 初始化流程
    /// 1. 设置字体系统（加载中文字体）
    /// 2. 创建主题管理器（默认亮色主题）
    /// 3. 创建欢迎页面文档
    ///
    /// # 示例
    /// ```no_run
    /// // 在 main.rs 中
    /// eframe::run_native(
    ///     "Pajo",
    ///     options,
    ///     Box::new(|cc| Ok(Box::new(PajoApp::new(cc)))),
    /// ).unwrap();
    /// ```
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 初始化字体系统，确保中文字符正确显示
        Self::setup_fonts(&cc.egui_ctx);

        Self {
            theme_manager: ThemeManager::new(),
            document: Document::welcome(),
        }
    }

    /// 设置字体系统
    ///
    /// # 设计说明
    /// egui 默认字体不包含中文字符，需要手动加载系统中文字体。
    /// 本方法会：
    /// 1. 查找系统中文字体（优先级：微软雅黑 > 黑体 > 宋体）
    /// 2. 将字体注册到 egui 字体系统
    /// 3. 设置为 Proportional 和 Monospace 字体族的首选字体
    ///
    /// # 字体加载策略
    /// - Windows: 优先使用微软雅黑 (msyh.ttc)
    /// - macOS: 优先使用苹方字体
    /// - Linux: 优先使用 Noto Sans CJK
    ///
    /// # 为什么使用系统字体
    /// 1. 避免嵌入字体文件，减小应用体积
    /// 2. 用户可能有自己的字体偏好设置
    /// 3. 系统字体通常针对屏幕显示优化
    fn setup_fonts(ctx: &egui::Context) {
        // 获取默认字体定义
        let mut fonts = FontDefinitions::default();

        // 尝试查找并加载系统中文字体
        if let Some(font_path) = Self::find_system_chinese_font() {
            // 读取字体文件数据
            if let Ok(font_data) = std::fs::read(&font_path) {
                // 注册字体到 egui 字体系统
                // "system_chinese" 是自定义的字体名称标识
                fonts.font_data.insert(
                    "system_chinese".to_owned(),
                    FontData::from_owned(font_data),
                );

                // 将字体添加到 Proportional（比例字体）字体族
                // insert(0, ...) 确保中文字体优先于默认字体
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "system_chinese".to_owned());

                // 将字体添加到 Monospace（等宽字体）字体族
                // 用于代码块等需要等宽显示的内容
                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, "system_chinese".to_owned());
            }
        }

        // 应用字体配置到 egui 上下文
        ctx.set_fonts(fonts);
    }

    /// 查找系统中文字体
    ///
    /// # 返回值
    /// - `Some(PathBuf)`: 找到的字体文件路径
    /// - `None`: 未找到任何中文字体
    ///
    /// # 平台支持
    /// - Windows: 微软雅黑、黑体、宋体
    /// - macOS: 苹方、黑体-简、Arial Unicode
    /// - Linux: Noto Sans CJK、文泉驿等
    ///
    /// # 字体选择优先级
    /// 按照数组顺序依次尝试，返回第一个存在的字体文件。
    /// 这种设计确保在不同系统上都能找到合适的字体。
    fn find_system_chinese_font() -> Option<std::path::PathBuf> {
        // Windows 平台字体查找
        #[cfg(target_os = "windows")]
        {
            // 获取 Windows 系统目录（通常是 C:\Windows）
            let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
            let fonts_dir = std::path::PathBuf::from(&windir).join("Fonts");

            // 按优先级尝试字体文件
            // msyh.ttc: 微软雅黑（推荐，显示效果最好）
            // simhei.ttf: 黑体（备选）
            // simsun.ttc: 宋体（最后备选）
            let candidates = ["msyh.ttc", "simhei.ttf", "simsun.ttc"];
            for name in candidates {
                let path = fonts_dir.join(name);
                if path.exists() {
                    return Some(path);
                }
            }
        }

        // macOS 平台字体查找
        #[cfg(target_os = "macos")]
        {
            // 系统字体目录中的中文字体
            let candidates = [
                "/System/Library/Fonts/PingFang.ttc",      // 苹方（推荐）
                "/System/Library/Fonts/STHeiti Light.ttc", // 黑体-简
                "/Library/Fonts/Arial Unicode.ttf",        // Arial Unicode（备选）
            ];
            for path in candidates {
                let path = std::path::PathBuf::from(path);
                if path.exists() {
                    return Some(path);
                }
            }
        }

        // Linux 平台字体查找
        #[cfg(target_os = "linux")]
        {
            // 常见 Linux 发行版的中文字体路径
            let candidates = [
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",   // Noto Sans CJK
                "/usr/share/fonts/truetype/noto/NotoSansSC-Regular.ttf",    // Noto Sans 简体中文
                "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",             // 文泉驿正黑
                "/usr/share/fonts/truetype/arphic/uming.ttc",               // AR PL UMing
            ];
            for path in candidates {
                let path = std::path::PathBuf::from(path);
                if path.exists() {
                    return Some(path);
                }
            }
        }

        // 未找到任何中文字体
        None
    }
}

/// 实现 eframe::App trait
///
/// 这是 egui/eframe 应用程序的核心接口，定义了应用程序的行为。
/// `update` 方法在每帧被调用，负责：
/// 1. 设置主题视觉样式
/// 2. 渲染 UI 组件
/// 3. 处理用户交互
impl eframe::App for PajoApp {
    /// 每帧更新方法
    ///
    /// # 执行流程
    /// 1. 根据当前主题设置 egui 视觉样式
    /// 2. 渲染顶部工具栏（主题切换按钮）
    /// 3. 渲染中央阅读区域（文档内容）
    ///
    /// # 参数
    /// - `ctx`: egui 上下文，用于设置样式和创建 UI
    /// - `_frame`: eframe 框架引用（当前未使用）
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 获取当前是否为暗色主题
        let is_dark = self.theme_manager.is_dark();

        // 设置 egui 视觉样式
        // 根据主题类型选择 dark() 或 light() 预设
        ctx.set_visuals(if is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        // 渲染顶部工具栏面板
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                // 使用从右到左的布局，使主题切换按钮靠右
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // 主题切换按钮
                    // 显示当前可切换到的主题名称
                    let theme_text = if is_dark { "☀ 亮色" } else { "🌙 暗色" };
                    if ui.button(theme_text).clicked() {
                        // 点击时切换主题
                        self.theme_manager.toggle_theme();
                    }
                });
            });
        });

        // 获取当前主题引用，用于渲染
        let theme = self.theme_manager.current_theme();

        // 渲染中央阅读区域
        // CentralPanel 是主要的显示区域，占据窗口剩余空间
        egui::CentralPanel::default().show(ctx, |ui| {
            // 将文档渲染到 UI
            self.document.render(ui, theme);
        });
    }
}
