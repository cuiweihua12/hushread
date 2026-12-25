//! 界面外观层：字体、透明底、主题配色、自绘图标，以及把正文改写成"伪装文本"。
//!
//! 图标一律用 painter 画出来，不依赖任何符号字体，
//! 这样就不会出现 emoji / 箭头字符渲染成方块的问题。

pub mod fonts;

use crate::config::{Disguise, Settings, Theme};
use eframe::egui;

/// 当前主题展开后的调色板
#[derive(Debug, Clone, Copy)]
pub struct Pal {
    pub bg: [u8; 3],
    pub fg: [u8; 3],
    pub dim: [u8; 3],
    pub accent: [u8; 3],
    pub line: [u8; 3],
    pub hover: [u8; 3],
}

impl From<Theme> for Pal {
    fn from(t: Theme) -> Self {
        Self {
            bg: t.bg(),
            fg: t.fg(),
            dim: t.dim(),
            accent: t.accent(),
            line: t.line(),
            hover: t.hover(),
        }
    }
}

impl Pal {
    /// 按当前设置展开调色板：有自定义底色（吸管取色或自动匹配来的）时，
    /// 整块调色板都按这个底色重新推导，保证任何底色下正文都看得清。
    pub fn resolve(s: &Settings) -> Self {
        match s.custom_bg {
            Some(bg) => Self::adaptive(bg, s.theme),
            None => Pal::from(s.theme),
        }
    }

    /// 底色由吸管或自动匹配决定时，按底色明暗重新推导文字与分隔色。
    ///
    /// 只覆盖底色、不调文字色的话，把窗口配成浅色前景时正文会浅到看不见；
    /// 这里按亮度二分：暗底配浅字，亮底配深字，强调色也跟着二分。
    pub fn adaptive(bg: [u8; 3], theme: Theme) -> Self {
        let dark_bg = crate::config::luminance(bg) < 128;
        let mut p = Pal::from(theme);
        p.bg = bg;
        if dark_bg {
            p.fg = [202, 208, 218];
            p.dim = [136, 142, 154];
            p.accent = [110, 168, 254];
            p.line = crate::config::shift(bg, 26);
            p.hover = crate::config::shift(bg, 14);
        } else {
            p.fg = [44, 46, 52];
            p.dim = [118, 122, 130];
            p.accent = [42, 96, 204];
            p.line = crate::config::shift(bg, -22);
            p.hover = crate::config::shift(bg, -12);
        }
        p
    }
}

pub fn rgb(c: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(c[0], c[1], c[2])
}

pub fn rgba(c: [u8; 3], a: u8) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], a)
}

/// 面板底色：主题色 + 不透明度
pub fn window_fill(pal: &Pal, opacity: f32) -> egui::Color32 {
    let a = (opacity.clamp(0.0, 1.0) * 255.0) as u8;
    rgba(pal.bg, a)
}

/// 全局视觉：窗口底色彻底透明，去掉阴影与描边
pub fn apply_visuals(ctx: &egui::Context, s: &Settings) {
    let pal = Pal::resolve(s);
    // 底色偏暗就用深色控件、偏亮就用浅色控件，吸管取到什么底色都能配
    let lum = crate::config::luminance(pal.bg);
    let mut v = if lum < 128 {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = egui::Color32::TRANSPARENT;
    v.window_fill = egui::Color32::TRANSPARENT;
    v.extreme_bg_color = egui::Color32::TRANSPARENT;
    v.window_shadow = egui::epaint::Shadow::NONE;
    v.popup_shadow = egui::epaint::Shadow::NONE;
    v.window_stroke = egui::Stroke::NONE;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    v.override_text_color = Some(rgb(pal.fg));
    ctx.set_visuals(v);
}

// ---------------------------------------------------------------------------
// 自绘图标
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    /// 拖动把手
    Grip,
    /// 章节目录（三横）
    List,
    /// 上一章
    ChevronLeft,
    /// 下一章
    ChevronRight,
    /// 最小化
    Minus,
    /// 关闭
    Close,
}

/// 在给定矩形内画一个线性图标
pub fn draw_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    icon: Icon,
    color: egui::Color32,
    w: f32,
) {
    let stroke = egui::Stroke::new(w, color);
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.5;

    match icon {
        Icon::Grip => {
            // 两列各三个点
            let r = (s * 0.16).max(1.0);
            for dy in [-1.0f32, 0.0, 1.0] {
                for dx in [-1.0f32, 1.0] {
                    painter.circle_filled(
                        egui::pos2(c.x + dx * s * 0.36, c.y + dy * s * 0.5),
                        r,
                        color,
                    );
                }
            }
        }
        Icon::List => {
            for dy in [-1.0f32, 0.0, 1.0] {
                let y = c.y + dy * s * 0.58;
                painter.line_segment([egui::pos2(c.x - s, y), egui::pos2(c.x + s, y)], stroke);
            }
        }
        Icon::ChevronLeft => {
            let pts = vec![
                egui::pos2(c.x + s * 0.5, c.y - s * 0.85),
                egui::pos2(c.x + s * 0.5, c.y + s * 0.85),
                egui::pos2(c.x - s * 0.7, c.y),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
        }
        Icon::ChevronRight => {
            let pts = vec![
                egui::pos2(c.x - s * 0.5, c.y - s * 0.85),
                egui::pos2(c.x - s * 0.5, c.y + s * 0.85),
                egui::pos2(c.x + s * 0.7, c.y),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
        }
        Icon::Minus => {
            painter.line_segment(
                [
                    egui::pos2(c.x - s * 0.8, c.y),
                    egui::pos2(c.x + s * 0.8, c.y),
                ],
                stroke,
            );
        }
        Icon::Close => {
            let d = s * 0.75;
            painter.line_segment(
                [egui::pos2(c.x - d, c.y - d), egui::pos2(c.x + d, c.y + d)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(c.x + d, c.y - d), egui::pos2(c.x - d, c.y + d)],
                stroke,
            );
        }
    }
}

/// 一个图标按钮：悬停时给一层柔和高亮
pub fn icon_button(ui: &mut egui::Ui, pal: &Pal, icon: Icon, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect.shrink(1.0),
            egui::CornerRadius::same(5),
            rgba(pal.hover, 170),
        );
    }
    let color = if resp.hovered() {
        rgb(pal.fg)
    } else {
        rgb(pal.dim)
    };
    draw_icon(ui.painter(), rect.shrink(size * 0.3), icon, color, 1.5);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// 文字型小按钮（字号、主题、形态这几个不适合画图标）
pub fn text_button(
    ui: &mut egui::Ui,
    pal: &Pal,
    text: &str,
    width: f32,
    size: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, size), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect.shrink(1.0),
            egui::CornerRadius::same(5),
            rgba(pal.hover, 170),
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let color = if resp.hovered() {
        rgb(pal.fg)
    } else {
        rgb(pal.dim)
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(size * 0.72),
        color,
    );
    resp
}

// ---------------------------------------------------------------------------
// 正文伪装
// ---------------------------------------------------------------------------

/// 把一段正文按当前伪装形态改写成显示用的多行文本。
/// 注意：同一章节、同一形态下输出必须稳定（不能每帧变化），
/// 所以伪日志的时间戳由行号派生，而不是取当前时间。
pub fn disguise_lines(body: &str, mode: Disguise) -> Vec<String> {
    let raw: Vec<&str> = body.lines().collect();

    match mode {
        Disguise::None => raw.iter().map(|s| s.trim_start().to_string()).collect(),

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
