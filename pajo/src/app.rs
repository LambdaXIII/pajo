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
//! │  ┌───────────────────────────────────────────────────┐  │
//! │  │              PluginSystem                         │  │
//! │  │  ┌──────────┐ ┌──────────┐ ┌──────────────────┐  │  │
//! │  │  │ Parsers  │ │Renderers │ │EventDispatcher   │  │  │
//! │  │  └──────────┘ └──────────┘ └──────────────────┘  │  │
//! │  └───────────────────────────────────────────────────┘  │
//! └─────────────────────────────────────────────────────────┘
//! ```
//!
//! # 主要职责
//! 1. **字体系统初始化**: 加载系统中文字体，确保中文正确显示
//! 2. **主题管理**: 维护当前主题状态，支持亮色/暗色切换
//! 3. **文档渲染**: 将文档模型渲染到 UI
//! 4. **插件管理**: 管理插件生命周期
//! 5. **事件处理**: 分发和处理用户交互事件

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

use pajo_core::event::EventContext;
use pajo_core::model::Document;
use pajo_core::plugin::PluginSystem;
use crate::theme::ThemeManager;
use crate::render::Canvas;

/// Pajo 应用程序主结构体
///
/// 这是整个应用程序的核心，实现了 `eframe::App` trait，
/// 负责管理应用程序的状态和渲染逻辑。
///
/// # 字段说明
/// - `theme_manager`: 主题管理器，负责主题切换和主题数据提供
/// - `document`: 当前显示的文档，使用 `Document` 模型表示
/// - `plugin_system`: 插件系统，管理插件生命周期，内含事件分发器
pub struct PajoApp {
    /// 主题管理器，负责管理亮色/暗色主题
    theme_manager: ThemeManager,
    /// 当前显示的文档内容
    document: Document,
    /// 插件系统，内含事件分发器、解析器/渲染器/资源处理器注册表
    plugin_system: PluginSystem,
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
    /// 3. 创建插件系统（内含事件分发器、各注册表）
    /// 4. 创建欢迎页面文档
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::setup_fonts(&cc.egui_ctx);

        Self {
            theme_manager: ThemeManager::new(),
            document: Document::welcome(),
            plugin_system: PluginSystem::new(),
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
    fn setup_fonts(ctx: &egui::Context) {
        let mut fonts = FontDefinitions::default();

        if let Some(font_path) = Self::find_system_chinese_font() {
            if let Ok(font_data) = std::fs::read(&font_path) {
                fonts.font_data.insert(
                    "system_chinese".to_owned(),
                    FontData::from_owned(font_data),
                );

                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "system_chinese".to_owned());

                fonts
                    .families
                    .entry(FontFamily::Monospace)
                    .or_default()
                    .insert(0, "system_chinese".to_owned());
            }
        }

        ctx.set_fonts(fonts);
    }

    /// 查找系统中文字体
    ///
    /// # 平台支持
    /// - Windows: 微软雅黑、黑体、宋体
    /// - macOS: 苹方、黑体-简、Arial Unicode
    /// - Linux: Noto Sans CJK、文泉驿等
    fn find_system_chinese_font() -> Option<std::path::PathBuf> {
        #[cfg(target_os = "windows")]
        {
            let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
            let fonts_dir = std::path::PathBuf::from(&windir).join("Fonts");
            let candidates = ["msyh.ttc", "simhei.ttf", "simsun.ttc"];
            for name in candidates {
                let path = fonts_dir.join(name);
                if path.exists() {
                    return Some(path);
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            let candidates = [
                "/System/Library/Fonts/PingFang.ttc",
                "/System/Library/Fonts/STHeiti Light.ttc",
                "/Library/Fonts/Arial Unicode.ttf",
            ];
            for path in candidates {
                let path = std::path::PathBuf::from(path);
                if path.exists() {
                    return Some(path);
                }
            }
        }

        #[cfg(target_os = "linux")]
        {
            let candidates = [
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/truetype/noto/NotoSansSC-Regular.ttf",
                "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
                "/usr/share/fonts/truetype/arphic/uming.ttc",
            ];
            for path in candidates {
                let path = std::path::PathBuf::from(path);
                if path.exists() {
                    return Some(path);
                }
            }
        }

        None
    }
}

/// 实现 eframe::App trait
impl eframe::App for PajoApp {
    /// 每帧更新方法
    ///
    /// # 执行流程
    /// 1. 根据当前主题设置 egui 视觉样式
    /// 2. 渲染顶部工具栏（主题切换按钮）
    /// 3. 渲染中央阅读区域（文档内容）
    /// 4. 处理待分发的事件
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let is_dark = self.theme_manager.is_dark();

        ctx.set_visuals(if is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        // 渲染顶部工具栏面板
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let theme_text = if is_dark { "☀ 亮色" } else { "🌙 暗色" };
                    if ui.button(theme_text).clicked() {
                        self.theme_manager.toggle_theme();
                    }
                });
            });
        });

        let theme = self.theme_manager.current_theme();

        // 渲染中央阅读区域
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut canvas = Canvas::new(ui);
            canvas.render_document(&self.document, theme);
        });

        // 处理待分发的事件队列
        self.process_pending_events();
    }
}

impl PajoApp {
    /// 处理待分发的事件
    ///
    /// 从插件系统的事件分发器中取出队列中的事件并分发。
    /// 此方法在每帧渲染完成后调用，确保 UI 交互产生的事件
    /// 能被已注册的事件处理器及时处理。
    fn process_pending_events(&mut self) {
        // 当前实现中事件由 UI 交互直接触发并分发，
        // 此方法为未来扩展预留入口（如异步事件、定时器事件等）
    }

    /// 分发用户交互事件
    ///
    /// # 参数
    /// - `event`: 用户交互事件
    ///
    /// # 设计说明
    /// 创建事件上下文并调用插件系统的事件分发器进行分发。
    /// 事件上下文包含当前文档和主题信息，供处理器访问。
    pub fn dispatch_event(&mut self, event: pajo_core::event::UserEvent) {
        let ctx = EventContext::new(&self.document);
        self.plugin_system.events_mut().dispatch(&event, &ctx);
    }
}
