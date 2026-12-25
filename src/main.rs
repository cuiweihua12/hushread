#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod hotkey;
mod platform;
mod reader;
mod source;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let mut settings = config::Settings::load();
    // 支持 `hushread.exe D:\book\海边旧事.txt` 直接开书
    if let Some(path) = app::book_from_args() {
        settings.last_book = Some(path);
        settings.chapter_index = 0;
        settings.scroll_offset = 0.0;
        settings.scroll_frac = None;
    }

    let options = eframe::NativeOptions {
        // glow(OpenGL) 后端：不再拉起 wgpu 的 Vulkan/DX12 与管线缓存，
        // 常驻内存、启动时间和二进制体积都更小
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title(config::WINDOW_TITLE)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_resizable(true)
            .with_inner_size([settings.window_w, settings.window_h])
            .with_min_inner_size([320.0, 180.0])
            .with_position([settings.window_x, settings.window_y]),
        ..Default::default()
    };

    eframe::run_native(
        config::WINDOW_TITLE,
        options,
        Box::new(move |cc| {
            ui::fonts::install_cjk_fonts(&cc.egui_ctx);
            platform::after_window_created();
            Ok(Box::new(app::HushreadApp::new(cc, settings)) as Box<dyn eframe::App>)
        }),
    )
}
