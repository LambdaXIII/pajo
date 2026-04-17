//! Pajo（一页书）应用程序入口
//!
//! 本文件是整个应用程序的启动入口点，负责初始化并启动 egui/eframe 图形界面。
//! 采用最小化设计，仅包含窗口配置和应用启动逻辑。

use eframe::egui;

/// 应用程序入口函数
///
/// # 执行流程
/// 1. 创建窗口配置（NativeOptions）
/// 2. 设置窗口属性（大小、标题、可调整大小等）
/// 3. 调用 eframe::run_native 启动应用程序
/// 4. 处理启动错误（如果发生）
///
/// # 错误处理
/// 如果应用程序启动失败，会打印错误信息到 stderr 并退出程序（退出码 1）。
/// 这比直接返回 Result 更友好，因为用户可以看到具体的错误原因。
///
/// # 设计说明
/// 使用 eframe 作为 GUI 框架，它是对 egui 的封装，提供了：
/// - 原生窗口管理
/// - 事件循环
/// - 渲染上下文
/// - 状态持久化
fn main() {
    // 配置原生窗口选项
    let options = eframe::NativeOptions {
        // 视口配置：定义窗口的基本属性
        viewport: egui::ViewportBuilder::default()
            // 设置窗口初始大小为 1024x768 像素
            // 这个尺寸适合大多数显示器，同时保证内容有足够的显示空间
            .with_inner_size([1024.0, 768.0])
            // 设置窗口标题，显示应用名称
            .with_title("Pajo - 一页书")
            // 允许用户调整窗口大小，提升用户体验
            .with_resizable(true),
        // 其他选项使用默认值
        ..Default::default()
    };

    // 启动原生应用程序
    // 参数说明：
    // - "Pajo": 应用程序标识符，用于状态持久化等
    // - options: 窗口配置
    // - Box::new(|cc| ...): 应用程序创建回调，接收 CreationContext 并返回应用实例
    //
    // 执行流程：
    // 1. eframe 初始化渲染上下文和事件循环
    // 2. 调用创建回调，传入 CreationContext
    // 3. 创建 PajoApp 实例（在 pajo 库中定义）
    // 4. 进入主事件循环，持续调用 App::update 方法
    //
    // 错误处理：
    // 如果启动失败，打印错误信息并退出程序
    // 这比直接返回 Result 更友好，因为用户可以看到具体的错误原因
    if let Err(e) = eframe::run_native(
        "Pajo",
        options,
        Box::new(|cc| Ok(Box::new(pajo::PajoApp::new(cc)))),
    ) {
        eprintln!("应用程序启动失败: {}", e);
        std::process::exit(1);
    }
}
