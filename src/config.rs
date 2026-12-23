use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 窗口标题只用于任务栏 / Alt+Tab 显示，刻意伪装成普通编辑器
pub const WINDOW_TITLE: &str = "untitled - notepad";

/// 正文伪装形态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Disguise {
    /// 纯正文
    None,
    /// 每行前面加 `// `，冒充源码行注释
    LineComment,
    /// 整段包在 `/* */` 里，冒充块注释
    BlockComment,
    /// 每行前面加时间戳与日志级别，冒充编译日志
    LogStream,
}

impl Default for Disguise {
    fn default() -> Self {
        Disguise::None
    }
}

impl Disguise {
    pub const ALL: [Disguise; 4] = [
        Disguise::None,
        Disguise::LineComment,
        Disguise::BlockComment,
        Disguise::LogStream,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Disguise::None => "纯正文",
            Disguise::LineComment => "行注释",
            Disguise::BlockComment => "块注释",
            Disguise::LogStream => "编译日志",
        }
    }

    pub fn next(self) -> Self {
        let all = Self::ALL;
        let idx = all.iter().position(|d| *d == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }
}

/// 阅读配色主题
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// 深色，默认
    Dark,
    /// 浅色，像文档
    Light,
    /// 护眼米黄
    Sepia,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Dark
    }
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Dark, Theme::Light, Theme::Sepia];

    pub fn label(self) -> &'static str {
        match self {
            Theme::Dark => "深色",
            Theme::Light => "浅色",
            Theme::Sepia => "护眼",
        }
    }

    pub fn next(self) -> Self {
        let all = Self::ALL;
        let idx = all.iter().position(|t| *t == self).unwrap_or(0);
        all[(idx + 1) % all.len()]
    }

    /// 面板底色
    pub fn bg(self) -> [u8; 3] {
        match self {
            Theme::Dark => [26, 28, 34],
            Theme::Light => [247, 247, 244],
            Theme::Sepia => [43, 42, 36],
        }
    }

    /// 正文颜色
    pub fn fg(self) -> [u8; 3] {
        match self {
            Theme::Dark => [198, 205, 216],
            Theme::Light => [46, 48, 54],
            Theme::Sepia => [196, 198, 178],
        }
    }

    /// 次要文字 / 图标
    pub fn dim(self) -> [u8; 3] {
        match self {
            Theme::Dark => [128, 136, 150],
            Theme::Light => [122, 126, 134],
            Theme::Sepia => [132, 134, 118],
        }
    }

    /// 强调色（当前章节、进度条）
    pub fn accent(self) -> [u8; 3] {
        match self {
            Theme::Dark => [110, 168, 254],
            Theme::Light => [42, 108, 214],
            Theme::Sepia => [168, 148, 92],
        }
    }

    /// 分隔线 / 描边
    pub fn line(self) -> [u8; 3] {
        match self {
            Theme::Dark => [58, 62, 72],
            Theme::Light => [214, 216, 212],
            Theme::Sepia => [74, 72, 62],
        }
    }

    /// 悬停高亮
    pub fn hover(self) -> [u8; 3] {
        match self {
            Theme::Dark => [44, 48, 58],
            Theme::Light => [228, 230, 226],
            Theme::Sepia => [60, 58, 48],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 正文字号
    pub font_size: f32,
    /// 行距倍数
    pub line_height: f32,
    /// 窗口整体不透明度
    pub opacity: f32,
    /// 配色主题
    pub theme: Theme,
    /// 正文伪装形态
    pub disguise: Disguise,
    /// 鼠标移出窗口后自动隐藏
    pub hide_on_mouse_out: bool,
    /// 自动隐藏延迟（毫秒）
    pub mouse_out_delay_ms: u64,
    /// 沉浸模式：隐藏顶部与底部条，只留正文
    pub immersive: bool,
    /// 章节目录面板是否展开
    pub show_chapter_list: bool,
    /// 目录面板宽度
    pub list_width: f32,
    /// 最近打开的书
    pub last_book: Option<PathBuf>,
    pub chapter_index: usize,
    pub scroll_offset: f32,
    /// 窗口位置与大小（拖动 / 缩放后记住）
    pub window_x: f32,
    pub window_y: f32,
    pub window_w: f32,
    pub window_h: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 15.0,
            line_height: 1.72,
            opacity: 0.94,
            theme: Theme::Dark,
            disguise: Disguise::None,
            hide_on_mouse_out: true,
            mouse_out_delay_ms: 4000,
            immersive: false,
            show_chapter_list: false,
            list_width: 200.0,
            last_book: None,
            chapter_index: 0,
            scroll_offset: 0.0,
            window_x: 240.0,
            window_y: 160.0,
            window_w: 560.0,
            window_h: 420.0,
        }
    }
}

impl Settings {
    /// 配置写在可执行文件同目录，做成绿色免安装工具
    pub fn config_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("moyu_config.json");
            }
        }
        PathBuf::from("moyu_config.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::config_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(Self::config_path(), text);
        }
    }
}
