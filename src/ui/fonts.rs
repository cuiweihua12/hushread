//! 中文字体加载。egui 自带字体不含汉字，必须手动塞一个 CJK 字体进去，
//! 否则正文全是方框。

use eframe::egui;
use std::path::Path;
use std::sync::Arc;

/// 按平台常见的字体路径依次尝试。优先单文件 ttf/otf，字体集合(ttc)放后面。
const CANDIDATES: &[&str] = &[
    // Windows：微软雅黑 / 黑体 / 宋体
    "C:/Windows/Fonts/msyh.ttc",
    "C:/Windows/Fonts/msyh.ttf",
    "C:/Windows/Fonts/simhei.ttf",
    "C:/Windows/Fonts/simsun.ttc",
    // macOS
    "/System/Library/Fonts/PingFang.ttc",
    "/System/Library/Fonts/STHeiti Light.ttc",
    // Linux
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
];

const KEY: &str = "cjk";

pub fn install_cjk_fonts(ctx: &egui::Context) {
    let Some(bytes) = load_first() else {
        // 一个都没找到时不阻断启动，界面仍能显示英文
        eprintln!("[novel-moyu] 未找到系统中文字体，正文可能显示为方框");
        return;
    };

    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert(KEY.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));

    // 作为主字体插到最前面，界面控件也一起受益
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, KEY.to_owned());
    // 等宽族（伪装成日志时用）追加在末尾，保证原本的等宽字形优先
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push(KEY.to_owned());

    ctx.set_fonts(fonts);
}

fn load_first() -> Option<Vec<u8>> {
    CANDIDATES
        .iter()
        .find(|p| Path::new(*p).is_file())
        .and_then(|p| std::fs::read(p).ok())
}
