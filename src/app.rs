//! 主程序逻辑：热键、自动隐匿、绘制。
//!
//! 隐蔽手段一共四层：
//!   1. 平台层：窗口从任务栏 / Alt+Tab 抹掉（见 platform 模块）
//!   2. 窗口形态：无边框 + 半透明 + 置顶
//!   3. 逃生：Ctrl+Alt+H 老板键一键隐藏，Ctrl+Alt+Q 直接退出
//!   4. 自动隐匿：鼠标离开窗口一段时间自动隐藏
//!
//! 逻辑与绘制分在两个回调里：`logic` 负责热键与隐匿判断（窗口藏起来时它照样会被调用），
//! `ui` 只负责画。

use crate::config::{Disguise, Settings};
use crate::hotkey::{HotkeyAction, Hotkeys};
use crate::reader::Reader;
use crate::source::{self, Book};
use crate::ui;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub struct MoyuApp {
    settings: Settings,
    book: Option<Book>,
    reader: Reader,
    hotkeys: Option<Hotkeys>,
    /// 窗口当前是否可见，老板键切换
    visible: bool,
    /// 指针离开窗口的起始时刻，用于延时自动隐藏
    mouse_out_since: Option<Instant>,
    /// 顶部那条朴素工具栏是否展开（伪装形态下建议收起）
    toolbar_open: bool,
    /// 状态提示，只在工具栏展开时显示
    status: String,
}

impl MoyuApp {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: Settings) -> Self {
        ui::apply_visuals(&cc.egui_ctx, &settings);

        let book = settings
            .last_book
            .as_deref()
            .and_then(|p| source::load_book(p).ok());

        let reader = match &book {
            Some(b) => Reader::from_settings(b, &settings),
            None => Reader::default(),
        };

        let hotkeys = Hotkeys::new(&cc.egui_ctx);
        let status = if hotkeys.is_none() {
            "全局热键注册失败，请用界面按钮操作".to_string()
        } else if book.is_none() {
            "把小说 txt 拖进窗口，或放到 books/ 目录后重启".to_string()
        } else {
            String::new()
        };

        Self {
            settings,
            book,
            reader,
            hotkeys,
            visible: true,
            mouse_out_since: None,
            toolbar_open: true,
            status,
        }
    }

    // ---------- 状态动作 ----------

    fn toggle_visible(&mut self, ctx: &egui::Context) {
        self.set_visible(ctx, !self.visible);
    }

    fn set_visible(&mut self, ctx: &egui::Context, v: bool) {
        self.visible = v;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(v));
        // 打一行日志，方便确认老板键 / 自动隐匿是否真的生效
        eprintln!(
            "[novel-moyu] 窗口已{}",
            if v { "唤出" } else { "隐藏（再按 Ctrl+Alt+H 唤回）" }
        );
        if v {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.mouse_out_since = None;
        }
    }

    fn attach_book(&mut self, path: PathBuf) {
        match source::load_book(&path) {
            Ok(b) => {
                // 换书重置进度，重开同一本书则恢复进度
                let mut restore = self.settings.clone();
                if self.settings.last_book.as_deref() != Some(path.as_path()) {
                    restore.chapter_index = 0;
                    restore.scroll_offset = 0.0;
                }
                self.reader = Reader::from_settings(&b, &restore);
                self.status = format!(
                    "{} · {} 编码 · {} 章",
                    b.title,
                    b.encoding,
                    b.chapters.len()
                );
                self.settings.last_book = Some(path);
                self.book = Some(b);
            }
            Err(e) => {
                self.status = format!("打开失败：{e}");
            }
        }
    }

    fn cycle_disguise(&mut self) {
        self.settings.disguise = self.settings.disguise.next();
        self.status = format!("伪装形态：{}", self.settings.disguise.label());
    }

    fn persist(&mut self, ctx: &egui::Context) {
        if let Some(size) = ctx.input(|i| i.viewport().inner_rect).map(|r| r.size()) {
            self.settings.window_w = size.x;
            self.settings.window_h = size.y;
        }
        self.reader.persist(&mut self.settings);
        self.settings.save();
    }

    // ---------- 每帧逻辑（窗口隐藏时也会被调用） ----------

    fn handle_hotkey(&mut self, ctx: &egui::Context) {
        let mut actions = Vec::new();
        if let Some(hk) = &self.hotkeys {
            while let Some(a) = hk.poll() {
                actions.push(a);
            }
        }
        for a in actions {
            match a {
                HotkeyAction::Toggle => self.toggle_visible(ctx),
                HotkeyAction::Quit => {
                    self.persist(ctx);
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn handle_auto_hide(&mut self, ctx: &egui::Context) {
        if !self.visible || !self.settings.hide_on_mouse_out {
            self.mouse_out_since = None;
            return;
        }

        let pointer_inside = ctx.input(|i| i.pointer.hover_pos().is_some());
        if pointer_inside {
            self.mouse_out_since = None;
            return;
        }

        let start = *self.mouse_out_since.get_or_insert_with(Instant::now);
        if start.elapsed() >= Duration::from_millis(self.settings.mouse_out_delay_ms) {
            self.set_visible(ctx, false);
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let (prev, next, esc, f6, f7) = ctx.input(|i| {
            let ctrl = i.modifiers.ctrl;
            (
                i.key_pressed(egui::Key::PageUp)
                    || i.key_pressed(egui::Key::ArrowLeft)
                    || (ctrl && i.key_pressed(egui::Key::ArrowUp)),
                i.key_pressed(egui::Key::PageDown)
                    || i.key_pressed(egui::Key::ArrowRight)
                    || (ctrl && i.key_pressed(egui::Key::ArrowDown)),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::F6),
                i.key_pressed(egui::Key::F7),
            )
        });

        if f6 {
            self.toolbar_open = !self.toolbar_open;
        }
        if f7 {
            self.cycle_disguise();
        }
        if esc {
            self.set_visible(ctx, false);
        }

        if let Some(b) = self.book.as_ref() {
            if next {
                self.reader.next_chapter(b);
            } else if prev {
                self.reader.prev_chapter();
            }
        }
    }

    fn handle_dropped(&mut self, ctx: &egui::Context) {
        let dropped: Option<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .next()
        });
        if let Some(p) = dropped {
            self.attach_book(p);
        }
    }

    // ---------- 绘制 ----------

    fn draw_toolbar(&mut self, ui: &mut egui::Ui) {
        let title = self
            .book
            .as_ref()
            .map(|b| self.reader.current_title(b).to_string())
            .unwrap_or_else(|| "(未载入)".to_string());
        let progress = self
            .book
            .as_ref()
            .map(|b| self.reader.progress(b))
            .unwrap_or((0, 0));

        let mut prev = false;
        let mut next = false;
        let mut cycle = false;
        let mut hide = false;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            prev = ui.add(ui::quiet_button("⏮")).clicked();
            next = ui.add(ui::quiet_button("⏭")).clicked();
            cycle = ui.add(ui::quiet_button("🎭")).clicked();
            hide = ui.add(ui::quiet_button("✕")).clicked();

            ui.label(
                egui::RichText::new(format!("{title}  {}/{}", progress.0, progress.1))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(120, 120, 126)),
            );

            if !self.status.is_empty() {
                ui.label(
                    egui::RichText::new(self.status.clone())
                        .size(11.0)
                        .color(egui::Color32::from_rgb(140, 130, 96)),
                );
            }
        });

        if let Some(b) = self.book.as_ref() {
            if next {
                self.reader.next_chapter(b);
            } else if prev {
                self.reader.prev_chapter();
            }
        }
        if cycle {
            self.cycle_disguise();
        }
        if hide {
            self.toolbar_open = false;
        }
    }

    fn draw_body(&mut self, ui: &mut egui::Ui) {
        if self.book.is_none() {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("把 .txt 小说拖进窗口\n（F6 显示工具栏，F7 换伪装形态）")
                        .size(13.0)
                        .color(egui::Color32::from_rgb(130, 130, 136)),
                )
                .wrap(),
            );
            return;
        }

        let fg = ui::rgb(self.settings.fg);
        let px = self.settings.font_size;
        let family = if self.settings.disguise == Disguise::LogStream {
            egui::FontFamily::Monospace
        } else {
            egui::FontFamily::Proportional
        };
        let gap = (px * (self.settings.line_height - 1.0)).max(0.0);

        let out = {
            let lines = &self.reader.lines;
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt("novel_body")
                .vertical_scroll_offset(self.reader.scroll)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = gap;
                    for line in lines {
                        if line.is_empty() {
                            ui.add_space(px * 0.6);
                            continue;
                        }
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(line)
                                    .font(egui::FontId::new(px, family.clone()))
                                    .color(fg),
                            )
                            .wrap(),
                        );
                    }
                })
        };

        // 记下滚动位置，退出或下次启动时接着读
        self.reader.scroll = out.state.offset.y;

        if let Some(b) = self.book.as_ref() {
            self.reader.sync(b, self.settings.disguise);
        }
    }
}

impl eframe::App for MoyuApp {
    /// 窗口隐藏后 eframe 不再跑绘制，但每帧仍会调用 logic，
    /// 所以老板键必须放在这里，隐藏状态才唤得回来。
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(200));
        self.handle_hotkey(ctx);

        if !self.visible {
            return;
        }
        self.handle_auto_hide(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if ctx.input(|i| i.viewport().close_requested()) {
            self.persist(&ctx);
            return;
        }

        self.handle_keys(&ctx);
        self.handle_dropped(&ctx);

        let fill = ui::window_fill(&self.settings);
        let frame = egui::Frame::NONE
            .fill(fill)
            .inner_margin(egui::Margin::same(8));

        egui::CentralPanel::default()
            .frame(frame)
            .show(ui, |ui| {
                if self.settings.show_toolbar && self.toolbar_open {
                    self.draw_toolbar(ui);
                    ui.add_space(4.0);
                }
                self.draw_body(ui);
            });
    }
}

/// 打开启动参数里给的 txt，方便 `novel-moyu.exe D:\book\1.txt` 这样直接开书
pub fn book_from_args() -> Option<PathBuf> {
    std::env::args()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| {
            matches!(
                p.extension().and_then(|e| e.to_str()),
                Some("txt") | Some("epub")
            ) && Path::new(p).is_file()
        })
}
