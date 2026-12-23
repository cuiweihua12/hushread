//! 主程序逻辑：热键、自动隐匿、拖动、章节目录、绘制。
//!
//! 隐蔽手段一共四层：
//!   1. 平台层：窗口从任务栏 / Alt+Tab 抹掉（见 platform 模块）
//!   2. 窗口形态：无边框 + 半透明 + 圆角卡片 + 置顶
//!   3. 逃生：Ctrl+Alt+H / Alt+` 老板键一键隐藏，Ctrl+Alt+Q 退出，Esc 秒隐
//!   4. 自动隐匿：鼠标离开窗口一段时间自动隐藏
//!
//! 逻辑与绘制分在两个回调里：`logic` 负责热键与隐匿判断（窗口藏起来时它照样会被调用），
//! `ui` 只负责画。

use crate::config::{self, parse_hex, to_hex, Disguise, Settings, Theme};
use crate::hotkey::{HotkeyAction, Hotkeys};
use crate::platform;
use crate::reader::Reader;
use crate::source::{self, Book};
use crate::ui::{self, Icon, Pal};
use eframe::egui;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const TITLEBAR_H: f32 = 28.0;
const STATUSBAR_H: f32 = 22.0;
const BTN: f32 = 22.0;
/// 鼠标藏在这个高度以内时，沉浸模式临时把顶栏露出来
const REVEAL_ZONE: f32 = 12.0;

/// 设置面板里的常用底色：深色系 + 文档色系各备几个
const BG_SWATCHES: [[u8; 3]; 8] = [
    [26, 28, 34],
    [0, 0, 0],
    [30, 30, 32],
    [40, 44, 52],
    [43, 42, 36],
    [222, 226, 230],
    [247, 247, 244],
    [255, 255, 255],
];

/// 章节匹配预设：给不想手写正则的用户一个下拉可选
struct ChapterPreset {
    name: &'static str,
    pattern: &'static str,
}

const CHAPTER_PRESETS: &[ChapterPreset] = &[
    ChapterPreset {
        name: "第X章 章节名（默认）",
        pattern: config::DEFAULT_CHAPTER_REGEX,
    },
    ChapterPreset {
        name: "第X节 / 第X回",
        pattern: r"(?m)^[ \t\x{3000}]*第[0-9零一二三四五六七八九十百千万两]+[节回](?:[ \t\x{3000}]+\S.*)?$",
    },
    ChapterPreset {
        name: "Chapter N",
        pattern: r"(?m)^[ \t]*[Cc]hapter\s+\d+\b.*$",
    },
    ChapterPreset {
        name: "数字. 标题",
        pattern: r"(?m)^[ \t]*\d+[.、]\s*\S.*$",
    },
    ChapterPreset {
        name: "【标题】单行",
        pattern: r"(?m)^[ \t]*[【\[（(].{1,30}[】\]）)][ \t]*$",
    },
];

pub struct HushreadApp {
    settings: Settings,
    book: Option<Book>,
    reader: Reader,
    hotkeys: Option<Hotkeys>,

    /// 窗口当前是否可见，老板键切换
    visible: bool,
    /// 指针离开窗口的起始时刻，用于延时自动隐藏
    mouse_out_since: Option<Instant>,
    /// 沉浸模式：只留正文（F6）
    immersive: bool,
    /// 章节目录面板是否展开
    list_open: bool,
    /// 目录面板当前显示的是章节目录还是书架
    list_tab: ListTab,
    /// 待应用的正文滚动位置，由跳章 / 键盘滚动写入
    pending_offset: Option<f32>,
    /// 书架缓存的候选文件
    shelf: Vec<PathBuf>,
    /// 状态提示
    status: String,
    /// 跳转输入：章号
    jump_no: String,
    /// 跳转输入：章节名关键词
    find_text: String,
    /// 章节匹配正则的编辑缓冲（改完点「应用」才生效）
    regex_input: String,
    /// 正则不合法时的提示
    regex_err: Option<String>,
    /// 底色 hex 编辑缓冲
    hex_input: String,
    /// 吸管取色模式是否开启
    eyedropper: bool,
    /// 吸管实时读到的颜色
    picked: Option<[u8; 3]>,
    /// 配色 / 底色变了，下一帧重建 egui 视觉样式
    restyle: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListTab {
    Chapters,
    Shelf,
    Settings,
}

impl HushreadApp {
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
            "把小说 txt 拖进窗口，或从书架里挑一本".to_string()
        } else {
            String::new()
        };

        // 正则编辑框的初值：用户自定义优先，否则填内置默认规则
        let regex_input = settings
            .chapter_regex
            .clone()
            .unwrap_or_else(|| config::DEFAULT_CHAPTER_REGEX.to_string());
        // 色值框的初值：吸管取过的底色优先，否则显示主题底色
        let hex_input = to_hex(settings.custom_bg.unwrap_or_else(|| settings.theme.bg()));

        Self {
            immersive: settings.immersive,
            list_open: settings.show_chapter_list,
            settings,
            book,
            reader,
            hotkeys,
            visible: true,
            mouse_out_since: None,
            list_tab: ListTab::Chapters,
            pending_offset: None,
            shelf: scan_books(),
            status,
            jump_no: String::new(),
            find_text: String::new(),
            regex_input,
            regex_err: None,
            hex_input,
            eyedropper: false,
            picked: None,
            restyle: false,
        }
    }

    fn pal(&self) -> Pal {
        Pal::from(self.settings.theme)
    }

    // ---------- 状态动作 ----------

    fn toggle_visible(&mut self, ctx: &egui::Context) {
        self.set_visible(ctx, !self.visible);
    }

    fn set_visible(&mut self, ctx: &egui::Context, v: bool) {
        self.visible = v;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(v));
        eprintln!(
            "[hushread] 窗口已{}",
            if v {
                "唤出"
            } else {
                "隐藏（按 Ctrl+Alt+H 或 Alt+` 唤回）"
            }
        );
        if v {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.mouse_out_since = None;
        }
    }

    fn attach_book(&mut self, path: PathBuf) {
        match source::load_book(&path) {
            Ok(b) => {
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
                self.pending_offset = Some(0.0);
                self.list_tab = ListTab::Chapters;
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

    fn cycle_theme(&mut self) {
        self.settings.theme = self.settings.theme.next();
        // 换主题就回到主题自带底色，否则自定义底色会一直盖着它
        self.settings.custom_bg = None;
        self.hex_input = to_hex(self.settings.theme.bg());
        self.restyle = true;
        self.status = format!("配色：{}（已回到主题底色）", self.settings.theme.label());
    }

    fn bump_font(&mut self, delta: f32) {
        let v = (self.settings.font_size + delta).clamp(10.0, 34.0);
        self.settings.font_size = v;
        self.status = format!("字号：{v:.0}");
    }

    fn goto_chapter(&mut self, index: usize) {
        if let Some(b) = self.book.as_ref() {
            if self.reader.goto(b, index) {
                self.pending_offset = Some(0.0);
                self.status = format!("跳到第 {}/{} 章", self.reader.chapter + 1, b.chapters.len());
            }
        }
    }

    fn jump_chapter(&mut self, delta: isize) {
        if let Some(b) = self.book.as_ref() {
            if self.reader.jump(b, delta) {
                self.pending_offset = Some(0.0);
            }
        }
    }

    fn persist(&mut self, ctx: &egui::Context) {
        if let Some(size) = ctx.input(|i| i.viewport().inner_rect).map(|r| r.size()) {
            self.settings.window_w = size.x;
            self.settings.window_h = size.y;
        }
        if let Some(pos) = ctx.input(|i| i.viewport().outer_rect).map(|r| r.min) {
            self.settings.window_x = pos.x;
            self.settings.window_y = pos.y;
        }
        self.reader.persist(&mut self.settings);
        self.settings.immersive = self.immersive;
        self.settings.show_chapter_list = self.list_open;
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
        if !self.visible || !self.settings.hide_on_mouse_out || self.eyedropper {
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
        // 输入框（章号 / 正则 / 色值）聚焦时不认单键，
        // 否则在里面打 wsad 会顺带翻页、打 tab 会跳目录
        let typing = ctx.memory(|m| m.focused()).is_some();

        let (prev, next, up, down, esc, f6, f7, tab, bigger, smaller, home, theme) =
            ctx.input(|i| {
                let ctrl = i.modifiers.ctrl;
                let t = typing;
                (
                    !t && (i.key_pressed(egui::Key::ArrowLeft)
                        || i.key_pressed(egui::Key::PageUp)
                        || i.key_pressed(egui::Key::A)),
                    !t && (i.key_pressed(egui::Key::ArrowRight)
                        || i.key_pressed(egui::Key::PageDown)
                        || i.key_pressed(egui::Key::D)),
                    !t && (i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::W)),
                    !t && (i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::S)),
                    i.key_pressed(egui::Key::Escape),
                    i.key_pressed(egui::Key::F6),
                    i.key_pressed(egui::Key::F7),
                    !t && (i.key_pressed(egui::Key::Tab) || (ctrl && i.key_pressed(egui::Key::L))),
                    ctrl && (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus)),
                    ctrl && i.key_pressed(egui::Key::Minus),
                    !t && i.key_pressed(egui::Key::Home),
                    ctrl && i.key_pressed(egui::Key::T),
                )
            });

        if esc && !self.eyedropper {
            self.set_visible(ctx, false);
        }
        if f6 {
            self.immersive = !self.immersive;
            self.status = if self.immersive {
                "沉浸模式：只留正文，鼠标移到顶部唤出工具栏".to_string()
            } else {
                "已显示工具栏".to_string()
            };
        }
        if f7 {
            self.cycle_disguise();
        }
        if theme {
            self.cycle_theme();
        }
        if tab {
            self.list_open = !self.list_open;
        }
        if bigger {
            self.bump_font(1.0);
        }
        if smaller {
            self.bump_font(-1.0);
        }
        if home {
            self.pending_offset = Some(0.0);
        }

        if next {
            self.jump_chapter(1);
        } else if prev {
            self.jump_chapter(-1);
        }

        let step = 64.0;
        if up {
            let base = self.pending_offset.unwrap_or(self.reader.scroll);
            self.pending_offset = Some((base - step).max(0.0));
        } else if down {
            let base = self.pending_offset.unwrap_or(self.reader.scroll);
            self.pending_offset = Some(base + step);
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

    fn draw_titlebar(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        let h = TITLEBAR_H;
        let ctx = ui.ctx().clone();

        // 按钮总宽：目录 / A- / A+ / 色 / 形 / 最小化 / 关闭
        let btn_count = 7.0;
        let drag_w = (ui.available_width() - btn_count * BTN - 12.0).max(40.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;

            // ---- 拖动区 ----
            let (rect, resp) =
                ui.allocate_exact_size(egui::vec2(drag_w, h), egui::Sense::click_and_drag());
            if resp.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }

            // 拖动把手
            let grip_rect = egui::Rect::from_center_size(
                egui::pos2(rect.left() + 12.0, rect.center().y),
                egui::vec2(14.0, 14.0),
            );
            ui::draw_icon(
                ui.painter(),
                grip_rect,
                Icon::Grip,
                ui::rgba(pal.dim, 150),
                1.4,
            );

            // 书名 + 章节
            let text = match self.book.as_ref() {
                Some(b) => {
                    let (i, n) = self.reader.progress(b);
                    format!("{}   {}/{}", self.reader.current_title(b), i, n)
                }
                None => "untitled".to_string(),
            };
            ui.painter()
                .with_clip_rect(egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 24.0, rect.top()),
                    egui::pos2(rect.right() - 6.0, rect.bottom()),
                ))
                .text(
                    egui::pos2(rect.left() + 24.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    text,
                    egui::FontId::proportional(12.0),
                    ui::rgb(pal.dim),
                );

            // ---- 按钮 ----
            if ui::icon_button(ui, pal, Icon::List, BTN)
                .on_hover_text("章节目录 / 书架（Tab 或 Ctrl+L）")
                .clicked()
            {
                self.list_open = !self.list_open;
            }
            if ui::icon_button(ui, pal, Icon::ChevronLeft, BTN)
                .on_hover_text("上一章（左方向键）")
                .clicked()
            {
                self.jump_chapter(-1);
            }
            if ui::icon_button(ui, pal, Icon::ChevronRight, BTN)
                .on_hover_text("下一章（右方向键）")
                .clicked()
            {
                self.jump_chapter(1);
            }
            if ui::text_button(ui, pal, "A-", BTN, BTN)
                .on_hover_text("缩小字号（Ctrl+-）")
                .clicked()
            {
                self.bump_font(-1.0);
            }
            if ui::text_button(ui, pal, "A+", BTN, BTN)
                .on_hover_text("放大字号（Ctrl+=）")
                .clicked()
            {
                self.bump_font(1.0);
            }
            if ui::text_button(ui, pal, "色", BTN, BTN)
                .on_hover_text("换配色（Ctrl+T）")
                .clicked()
            {
                self.cycle_theme();
            }
            if ui::text_button(ui, pal, "形", BTN, BTN)
                .on_hover_text("换伪装形态（F7）")
                .clicked()
            {
                self.cycle_disguise();
            }
            if ui::icon_button(ui, pal, Icon::Minus, BTN)
                .on_hover_text("最小化")
                .clicked()
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            if ui::icon_button(ui, pal, Icon::Close, BTN)
                .on_hover_text("退出（Ctrl+Alt+Q）")
                .clicked()
            {
                self.persist(&ctx);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
    }

    fn draw_statusbar(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        let ctx = ui.ctx().clone();
        let (progress, pct) = match self.book.as_ref() {
            Some(b) => {
                let (i, n) = self.reader.progress(b);
                (
                    format!("{i}/{n} 章"),
                    (i as f32 / n.max(1) as f32 * 100.0) as i32,
                )
            }
            None => ("—".to_string(), 0),
        };

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // 进度条
            let (rect, _) = ui.allocate_exact_size(egui::vec2(72.0, 4.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::same(2), ui::rgba(pal.line, 180));
            let filled = egui::Rect::from_min_size(
                rect.min,
                egui::vec2(rect.width() * pct as f32 / 100.0, rect.height()),
            );
            ui.painter()
                .rect_filled(filled, egui::CornerRadius::same(2), ui::rgb(pal.accent));

            ui.label(
                egui::RichText::new(format!("{progress}  {pct}%"))
                    .size(11.0)
                    .color(ui::rgb(pal.dim)),
            );

            let hint = if self.status.is_empty() {
                "W/S·上下键滚动  A/D·左右键换章  Tab 目录  F6 沉浸".to_string()
            } else {
                self.status.clone()
            };
            ui.label(
                egui::RichText::new(hint)
                    .size(11.0)
                    .color(ui::rgba(pal.dim, 190)),
            );
        });

        let _ = ctx;
    }

    fn draw_chapter_list(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        // 顶部两个小标签：目录 / 书架
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = (ui.available_width() - 8.0) / 3.0;
            let (r1, resp1) = ui.allocate_exact_size(egui::vec2(w, 20.0), egui::Sense::click());
            let (r2, resp2) = ui.allocate_exact_size(egui::vec2(w, 20.0), egui::Sense::click());
            let (r3, resp3) = ui.allocate_exact_size(egui::vec2(w, 20.0), egui::Sense::click());

            let tab = |ui: &egui::Ui,
                       rect: egui::Rect,
                       resp: &egui::Response,
                       text: &str,
                       active: bool| {
                if active || resp.hovered() {
                    ui.painter().rect_filled(
                        rect.shrink(1.0),
                        egui::CornerRadius::same(4),
                        ui::rgba(pal.hover, if active { 200 } else { 120 }),
                    );
                }
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    text,
                    egui::FontId::proportional(12.0),
                    if active {
                        ui::rgb(pal.fg)
                    } else {
                        ui::rgb(pal.dim)
                    },
                );
            };
            tab(ui, r1, &resp1, "目录", self.list_tab == ListTab::Chapters);
            tab(ui, r2, &resp2, "书架", self.list_tab == ListTab::Shelf);
            tab(ui, r3, &resp3, "设置", self.list_tab == ListTab::Settings);
            if resp1.clicked() {
                self.list_tab = ListTab::Chapters;
            }
            if resp2.clicked() {
                self.list_tab = ListTab::Shelf;
            }
            if resp3.clicked() {
                self.list_tab = ListTab::Settings;
            }
        });
        ui.add_space(4.0);

        match self.list_tab {
            ListTab::Chapters => self.draw_toc(ui, pal),
            ListTab::Shelf => self.draw_shelf(ui, pal),
            ListTab::Settings => self.draw_settings(ui, pal),
        }
    }

    fn draw_toc(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        let Some(book) = self.book.as_ref() else {
            ui.label(
                egui::RichText::new("还没有打开任何书")
                    .size(12.0)
                    .color(ui::rgb(pal.dim)),
            );
            return;
        };

        // 先把要画的数据抠出来，避免借用冲突
        let items: Vec<(usize, String)> = book
            .chapters
            .iter()
            .enumerate()
            .map(|(i, c)| (i, c.title.clone()))
            .collect();
        let current = self.reader.chapter;
        let mut clicked: Option<usize> = None;

        egui::ScrollArea::vertical()
            .id_salt("toc_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for (i, title) in &items {
                    let active = *i == current;
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 20.0),
                        egui::Sense::click(),
                    );
                    if active || resp.hovered() {
                        ui.painter().rect_filled(
                            rect.shrink2(egui::vec2(0.0, 0.5)),
                            egui::CornerRadius::same(4),
                            ui::rgba(
                                if active { pal.accent } else { pal.hover },
                                if active { 46 } else { 120 },
                            ),
                        );
                    }
                    if active {
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(rect.min, egui::vec2(2.5, rect.height())),
                            egui::CornerRadius::same(1),
                            ui::rgb(pal.accent),
                        );
                    }
                    ui.painter().with_clip_rect(rect).text(
                        egui::pos2(rect.left() + 8.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        title,
                        egui::FontId::proportional(12.0),
                        if active {
                            ui::rgb(pal.fg)
                        } else {
                            ui::rgb(pal.dim)
                        },
                    );
                    if resp.clicked() {
                        clicked = Some(*i);
                    }
                }
            });

        if let Some(i) = clicked {
            self.goto_chapter(i);
        }
    }

    fn draw_shelf(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        let mut open: Option<PathBuf> = None;
        let current = self.settings.last_book.clone();
        let mut refresh = false;

        egui::ScrollArea::vertical()
            .id_salt("shelf_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                if self.shelf.is_empty() {
                    ui.label(
                        egui::RichText::new("把 .txt 拖进窗口，\n或放进程序旁的 books/ 目录")
                            .size(11.0)
                            .color(ui::rgb(pal.dim)),
                    );
                }
                for path in &self.shelf {
                    let name = path
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let active = current.as_deref() == Some(path.as_path());
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 20.0),
                        egui::Sense::click(),
                    );
                    if active || resp.hovered() {
                        ui.painter().rect_filled(
                            rect.shrink2(egui::vec2(0.0, 0.5)),
                            egui::CornerRadius::same(4),
                            ui::rgba(
                                if active { pal.accent } else { pal.hover },
                                if active { 46 } else { 120 },
                            ),
                        );
                    }
                    ui.painter().with_clip_rect(rect).text(
                        egui::pos2(rect.left() + 8.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        &name,
                        egui::FontId::proportional(12.0),
                        if active {
                            ui::rgb(pal.fg)
                        } else {
                            ui::rgb(pal.dim)
                        },
                    );
                    if resp.clicked() {
                        open = Some(path.clone());
                    }
                }
            });

        ui.add_space(4.0);
        if ui
            .add(egui::Button::new(
                egui::RichText::new("重新扫描").size(11.0),
            ))
            .clicked()
        {
            refresh = true;
        }
        if refresh {
            self.shelf = scan_books();
        }
        if let Some(p) = open {
            self.attach_book(p);
        }
    }

    /// 设置面板：章节跳转、章节匹配正则、正文底色（含吸管取色）
    fn draw_settings(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        let dim = ui::rgb(pal.dim);
        let err_color = egui::Color32::from_rgb(226, 122, 122);
        let radius = egui::CornerRadius::same(3);

        egui::ScrollArea::vertical()
            .id_salt("settings_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;

                // ---------- 跳转 ----------
                ui.label(egui::RichText::new("跳转").size(11.0).color(dim));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.jump_no)
                            .desired_width(52.0)
                            .hint_text("章号"),
                    );
                    if ui.button("跳").clicked() {
                        self.goto_by_input();
                    }
                });
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.find_text)
                            .desired_width(96.0)
                            .hint_text("章节名关键词"),
                    );
                    if ui.button("找").clicked() {
                        self.goto_by_input();
                    }
                });

                ui.add_space(6.0);

                // ---------- 章节匹配 ----------
                ui.label(egui::RichText::new("章节匹配正则").size(11.0).color(dim));
                egui::ComboBox::from_id_salt("regex_preset")
                    .selected_text("选一个预设")
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for p in CHAPTER_PRESETS.iter() {
                            if ui.selectable_label(false, p.name).clicked() {
                                self.regex_input = p.pattern.to_string();
                                self.apply_regex();
                            }
                        }
                    });
                ui.add(
                    egui::TextEdit::multiline(&mut self.regex_input)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .code_editor(),
                );
                ui.horizontal(|ui| {
                    if ui.button("应用").clicked() {
                        self.apply_regex();
                    }
                    if ui.button("恢复默认").clicked() {
                        self.regex_input = config::DEFAULT_CHAPTER_REGEX.to_string();
                        self.settings.chapter_regex = None;
                        self.regex_err = None;
                        self.reload_book();
                    }
                });
                if let Some(err) = self.regex_err.clone() {
                    ui.label(egui::RichText::new(err).size(10.0).color(err_color));
                }

                ui.add_space(6.0);

                // ---------- 正文底色 ----------
                ui.label(egui::RichText::new("正文底色").size(11.0).color(dim));
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(26.0, 18.0), egui::Sense::hover());
                    ui.painter().rect_filled(rect, radius, ui::rgb(pal.bg));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.hex_input)
                            .desired_width(72.0)
                            .hint_text("#1a1c22"),
                    );
                    if ui.button("应用").clicked() {
                        self.apply_hex();
                    }
                });
                ui.horizontal(|ui| {
                    let label = if self.eyedropper {
                        "取色中"
                    } else {
                        "吸管"
                    };
                    if ui.button(label).clicked() {
                        self.eyedropper = !self.eyedropper;
                        self.picked = None;
                        self.status = if self.eyedropper {
                            "鼠标移到目标颜色上，按 Enter 确认，Esc 取消".to_string()
                        } else {
                            "已取消取色".to_string()
                        };
                    }
                    if self.eyedropper && ui.button("确认").clicked() {
                        self.confirm_pick();
                    }
                    if ui.button("跟随主题").clicked() {
                        self.set_bg(None);
                    }
                });
                if self.eyedropper {
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(26.0, 18.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            radius,
                            ui::rgb(self.picked.unwrap_or([0, 0, 0])),
                        );
                        let text = match self.picked {
                            Some(c) => format!("{}    Enter 确认", to_hex(c)),
                            None => "读不到屏幕像素，请直接填色值".to_string(),
                        };
                        ui.label(egui::RichText::new(text).size(10.0).color(dim));
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    for c in BG_SWATCHES.iter() {
                        let (rect, resp) =
                            ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                        ui.painter().rect_filled(rect, radius, ui::rgb(*c));
                        if resp.hovered() {
                            ui.painter().rect_stroke(
                                rect,
                                radius,
                                egui::Stroke::new(1.0, ui::rgb(pal.fg)),
                                egui::StrokeKind::Inside,
                            );
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() {
                            self.set_bg(Some(*c));
                        }
                    }
                });
            });
    }

    // ---------- 设置面板里的动作 ----------

    /// 按「章号」或「章节名关键词」跳转。两者都填时章号优先。
    fn goto_by_input(&mut self) {
        let (n, titles) = match self.book.as_ref() {
            Some(b) => (
                b.chapters.len(),
                b.chapters
                    .iter()
                    .map(|c| c.title.clone())
                    .collect::<Vec<_>>(),
            ),
            None => {
                self.status = "还没打开书".to_string();
                return;
            }
        };

        let no = self.jump_no.trim().to_string();
        let kw = self.find_text.trim().to_string();

        if !no.is_empty() {
            match no.parse::<usize>() {
                Ok(k) if k >= 1 && k <= n => {
                    self.goto_chapter(k - 1);
                    self.status = format!("跳到第 {k} 章");
                }
                Ok(k) => self.status = format!("章号 {k} 超出范围（1–{n}）"),
                Err(_) => self.status = "章号请填阿拉伯数字".to_string(),
            }
            return;
        }

        if kw.is_empty() {
            self.status = "填章号或章节名关键词".to_string();
            return;
        }
        match titles.iter().position(|t| t.contains(&kw)) {
            Some(i) => {
                let hit = titles[i].clone();
                self.goto_chapter(i);
                self.status = format!("匹配到「{hit}」");
            }
            None => self.status = format!("没有含「{kw}」的章节"),
        }
    }

    /// 应用正则编辑框里的规则：合法就落盘并重新分章，非法只提示、不动原规则
    fn apply_regex(&mut self) {
        let pat = self.regex_input.trim().to_string();
        let arg = if pat.is_empty() {
            None
        } else {
            Some(pat.as_str())
        };
        match source::txt::compile_pattern(arg) {
            Ok(_) => {
                self.regex_err = None;
                self.settings.chapter_regex = if pat.is_empty() { None } else { Some(pat) };
                self.reload_book();
            }
            Err(e) => {
                self.regex_err = Some(e.to_string());
                self.status = "正则没生效，仍用原规则".to_string();
            }
        }
    }

    /// 用最新设置重新读当前这本书（换正则、恢复默认后调用）
    fn reload_book(&mut self) {
        let Some(path) = self.settings.last_book.clone() else {
            return;
        };
        // 记住当前读到的位置，重新分章后尽量停在原处
        self.settings.chapter_index = self.reader.chapter;

        match source::load_book_with(&path, self.settings.chapter_regex.as_deref()) {
            Ok(b) => {
                let (title, enc, n) = (b.title.clone(), b.encoding.clone(), b.chapters.len());
                self.reader = Reader::from_settings(&b, &self.settings);
                self.settings.chapter_index = self.reader.chapter;
                self.book = Some(b);
                self.pending_offset = Some(0.0);
                self.status = format!("{title} · {enc} · {n} 章");
            }
            Err(e) => self.status = format!("重新分章失败：{e}"),
        }
    }

    /// 应用手填的色值
    fn apply_hex(&mut self) {
        match parse_hex(&self.hex_input) {
            Some(c) => self.set_bg(Some(c)),
            None => self.status = "色值格式不对，示例 #1a1c22 或 #abc".to_string(),
        }
    }

    /// 设置正文底色；None 表示回到主题自带底色
    fn set_bg(&mut self, c: Option<[u8; 3]>) {
        self.settings.custom_bg = c;
        self.restyle = true;
        match c {
            Some(v) => {
                self.hex_input = to_hex(v);
                self.status = format!("底色 {}", to_hex(v));
            }
            None => {
                self.hex_input = to_hex(self.settings.theme.bg());
                self.status = "底色跟随主题".to_string();
            }
        }
    }

    /// 确认吸管取到的颜色
    fn confirm_pick(&mut self) {
        match self.picked {
            Some(c) => {
                self.set_bg(Some(c));
                self.status = format!("底色已取色 {}", to_hex(c));
            }
            None => {
                self.status = "没读到屏幕颜色（Wayland 下不支持吸管），请手填色值".to_string();
            }
        }
        self.eyedropper = false;
        self.picked = None;
    }

    /// 吸管取色：实时读光标下的屏幕像素，Enter 确认、Esc 取消
    fn poll_eyedropper(&mut self, ctx: &egui::Context) {
        if !self.eyedropper {
            return;
        }
        let (enter, esc) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if esc {
            self.eyedropper = false;
            self.picked = None;
            self.status = "已取消取色".to_string();
            return;
        }
        if enter {
            self.confirm_pick();
            return;
        }
        if let Some((x, y)) = platform::cursor_pos() {
            self.picked = platform::screen_color(x, y);
        }
    }

    fn draw_body(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        if self.book.is_none() {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                ui.label(
                    egui::RichText::new("拖入一本 .txt")
                        .size(14.0)
                        .color(ui::rgb(pal.dim)),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Tab 打开目录 / 书架")
                        .size(11.0)
                        .color(ui::rgba(pal.dim, 180)),
                );
            });
            return;
        }

        let fg = ui::rgb(pal.fg);
        let px = self.settings.font_size;
        let family = if self.settings.disguise == Disguise::LogStream {
            egui::FontFamily::Monospace
        } else {
            egui::FontFamily::Proportional
        };
        let gap = (px * (self.settings.line_height - 1.0)).max(0.0);

        let mut area = egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt("novel_body")
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);

        if let Some(off) = self.pending_offset.take() {
            area = area.vertical_scroll_offset(off);
        }

        let out = area.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = gap;
            let lines = &self.reader.lines;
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
        });

        self.reader.scroll = out.state.offset.y;

        if let Some(b) = self.book.as_ref() {
            self.reader.sync(b, self.settings.disguise);
        }
    }

    /// 右下角的缩放手柄
    fn draw_resize_corner(&mut self, ui: &mut egui::Ui, pal: &Pal) {
        let full = ui.max_rect();
        let corner = egui::Rect::from_min_size(
            full.right_bottom() - egui::vec2(16.0, 16.0),
            egui::vec2(16.0, 16.0),
        );
        let resp = ui.interact(
            corner,
            egui::Id::new("resize_corner"),
            egui::Sense::click_and_drag(),
        );
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
        }
        if resp.drag_started() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::BeginResize(
                    egui::ResizeDirection::SouthEast,
                ));
        }
        // 三条斜线作为可缩放提示
        let p = ui.painter();
        for k in 0..3 {
            let d = 4.0 + k as f32 * 4.0;
            let a = corner.right_bottom() - egui::vec2(d, 2.0);
            let b = corner.right_bottom() - egui::vec2(2.0, d);
            p.line_segment([a, b], egui::Stroke::new(1.0, ui::rgba(pal.dim, 110)));
        }
    }
}

impl eframe::App for HushreadApp {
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

        // 换配色 / 底色后重建一次 egui 视觉样式
        if self.restyle {
            ui::apply_visuals(&ctx, &self.settings);
            self.restyle = false;
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            self.persist(&ctx);
            return;
        }

        self.handle_keys(&ctx);
        self.poll_eyedropper(&ctx);
        self.handle_dropped(&ctx);

        let pal = self.pal();
        // 沉浸模式下鼠标贴近顶部时临时露出工具栏
        let reveal = ctx.input(|i| {
            i.pointer
                .hover_pos()
                .map(|p| p.y <= REVEAL_ZONE)
                .unwrap_or(false)
        });
        let show_chrome = !self.immersive || reveal;

        let fill = ui::window_fill(&pal, self.settings.opacity);
        let outer = egui::Frame::NONE
            .fill(fill)
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(egui::Margin::same(0));

        egui::CentralPanel::default().frame(outer).show(ui, |ui| {
            ui.set_clip_rect(ui.max_rect());

            if show_chrome {
                let bar = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 3));
                egui::Panel::top("titlebar")
                    .frame(bar)
                    .show_separator_line(false)
                    .exact_size(TITLEBAR_H)
                    .show(ui, |ui| {
                        self.draw_titlebar(ui, &pal);
                    });
            }

            if show_chrome {
                let bar = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 3));
                egui::Panel::bottom("statusbar")
                    .frame(bar)
                    .show_separator_line(false)
                    .exact_size(STATUSBAR_H)
                    .show(ui, |ui| {
                        self.draw_statusbar(ui, &pal);
                    });
            }

            if self.list_open && show_chrome {
                let panel = egui::Frame::NONE
                    .fill(ui::rgba(pal.bg, 60))
                    .inner_margin(egui::Margin::symmetric(6, 6));
                egui::Panel::left("chapter_list")
                    .resizable(false)
                    .frame(panel)
                    .show_separator_line(false)
                    .exact_size(self.settings.list_width)
                    .show(ui, |ui| {
                        self.draw_chapter_list(ui, &pal);
                    });
            }

            let body = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 8));
            egui::CentralPanel::default().frame(body).show(ui, |ui| {
                self.draw_body(ui, &pal);
            });

            self.draw_resize_corner(ui, &pal);
        });
    }
}

/// 打开启动参数里给的 txt，方便 `hushread.exe D:\book\1.txt` 这样直接开书
pub fn book_from_args() -> Option<PathBuf> {
    std::env::args().skip(1).map(PathBuf::from).find(|p| {
        matches!(
            p.extension().and_then(|e| e.to_str()),
            Some("txt") | Some("epub")
        ) && Path::new(p).is_file()
    })
}

/// 扫描几个常见的 books 目录，汇总可读的书
fn scan_books() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.join("books"));
            if let Some(p) = d.parent() {
                dirs.push(p.join("books"));
                if let Some(pp) = p.parent() {
                    dirs.push(pp.join("books"));
                }
            }
        }
    }
    dirs.push(PathBuf::from("books"));

    let mut out: Vec<PathBuf> = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let ok = matches!(
                p.extension().and_then(|x| x.to_str()),
                Some("txt") | Some("epub")
            );
            if ok && !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

#[allow(dead_code)]
fn theme_name(t: Theme) -> &'static str {
    t.label()
}
