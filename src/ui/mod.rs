//! 界面外观层：字体、透明底、以及把正文改写成"伪装文本"。
//!
//! 隐蔽的核心全在这里：窗口没有边框、底色半透明、正文颜色刻意压低对比，
//! 远看就是一片细密的灰字。

pub mod fonts;

use crate::config::{Disguise, Settings};
use eframe::egui;

/// 把一段正文按当前伪装形态改写成显示用的多行文本。
/// 注意：同一章节、同一形态下输出必须稳定（不能每帧变化），
/// 所以伪日志的时间戳由行号派生，而不是取当前时间。
pub fn disguise_lines(body: &str, mode: Disguise) -> Vec<String> {
    let raw: Vec<&str> = body.lines().collect();

    match mode {
        Disguise::None => raw
            .iter()
            .map(|s| s.trim_start().to_string())
            .collect(),

        Disguise::LineComment => raw
            .iter()
            .map(|s| {
                if s.trim().is_empty() {
                    String::new()
                } else {
                    format!("    // {}", s.trim())
                }
            })
            .collect(),

        Disguise::BlockComment => {
            let mut out = vec!["    /*".to_string()];
            for s in &raw {
                if s.trim().is_empty() {
                    out.push("     *".to_string());
                } else {
                    out.push(format!("     * {}", s.trim()));
                }
            }
            out.push("     */".to_string());
            out
        }

        Disguise::LogStream => raw
            .iter()
            .enumerate()
            .map(|(i, s)| {
                // 时间戳必须单调递增，一出现回绕就露馅了
                let t = 12 * 3600 + 4 * 60 + 3 + i as u64 * 5;
                let hh = t / 3600 % 24;
                let mm = t / 60 % 60;
                let ss = t % 60;
                let level = ["INFO ", "DEBUG", "TRACE", "WARN "][(i + 1) % 4];
                if s.trim().is_empty() {
                    String::new()
                } else {
                    format!("[{:02}:{:02}:{:02}] {} {}", hh, mm, ss, level, s.trim())
                }
            })
            .collect(),
    }
}

/// 全局视觉：把窗口底色彻底抹成透明，并去掉阴影与描边。
pub fn apply_visuals(ctx: &egui::Context, s: &Settings) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = egui::Color32::TRANSPARENT;
    v.window_fill = egui::Color32::TRANSPARENT;
    v.extreme_bg_color = egui::Color32::TRANSPARENT;
    v.window_shadow = egui::epaint::Shadow::NONE;
    v.popup_shadow = egui::epaint::Shadow::NONE;
    v.window_stroke = egui::Stroke::NONE;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    v.override_text_color = Some(rgb(s.fg));
    ctx.set_visuals(v);
}

/// 窗口自身的半透明底：让下方的桌面 / 代码能透出来一点。
pub fn window_fill(s: &Settings) -> egui::Color32 {
    let a = (s.opacity.clamp(0.0, 1.0) * 255.0) as u8;
    egui::Color32::from_rgba_unmultiplied(s.bg[0], s.bg[1], s.bg[2], a)
}

pub fn rgb(c: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(c[0], c[1], c[2])
}

/// 工具栏那几个小按钮的朴素样式，别做得比真实软件精致。
pub fn quiet_button(text: &str) -> egui::Button<'static> {
    egui::Button::new(text.to_owned())
        .fill(egui::Color32::from_rgba_unmultiplied(255, 255, 255, 12))
        .stroke(egui::Stroke::new(
            0.5,
            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 24),
        ))
        .min_size(egui::vec2(0.0, 18.0))
}
