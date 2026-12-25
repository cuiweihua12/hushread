use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 窗口标题只用于任务栏 / Alt+Tab 显示，刻意伪装成普通编辑器
pub const WINDOW_TITLE: &str = "untitled - notepad";

/// 内置默认章节匹配规则：匹配「第X章 章节名」独占一行的写法。
///
/// 覆盖「第一章 雾港的清晨」「第一百六十一章 江湖轰动！阎王聚会？（二合一！）」
/// 这类网文标题；章号后的名字可省略。因为要求整行匹配，
/// 正文里出现的「第一章」这种词不会被误当成章节头。
pub const DEFAULT_CHAPTER_REGEX: &str = r"(?m)^[ \t\x{3000}]*第[0-9零一二三四五六七八九十百千万两]+[章节回卷篇](?:[ \t\x{3000}]+\S.*)?$";

/// 配置文件与旧版配置文件名（旧版项目曾名为 novel-moyu）
const CONFIG_FILE: &str = "hushread_config.json";
const LEGACY_CONFIG_FILE: &str = "moyu_config.json";
/// 写盘时的临时文件与上一份完好配置的备份后缀
const TEMP_SUFFIX: &str = "tmp";
const BACKUP_SUFFIX: &str = "bak";

/// 正文伪装形态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Disguise {
    /// 纯正文
    #[default]
    None,
    /// 每行前面加 `// `，冒充源码行注释
    LineComment,
    /// 整段包在 `/* */` 里，冒充块注释
    BlockComment,
    /// 每行前面加时间戳与日志级别，冒充编译日志
    LogStream,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// 深色，默认
    #[default]
    Dark,
    /// 浅色，像文档
    Light,
    /// 护眼米黄
    Sepia,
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
    /// 自定义正文底色（吸管取色、手填 hex 或自动匹配），None 表示跟随主题
    pub custom_bg: Option<[u8; 3]>,
    /// 启动 / 唤出窗口时自动匹配前景窗口配色，让窗口融进旁边的界面
    pub auto_match_bg: bool,
    /// 自定义章节匹配正则，None 表示用内置默认规则
    pub chapter_regex: Option<String>,
    /// 最近打开的书
    pub last_book: Option<PathBuf>,
    pub chapter_index: usize,
    /// 章内滚动位置（像素）；语义化位置不可用时作为回退
    pub scroll_offset: f32,
    /// 章内阅读位置（0.0–1.0，按可滚动高度折算）。
    /// 用相对量而不是像素，换字号 / 行距 / 伪装形态后落点不会漂。
    pub scroll_frac: Option<f32>,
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
            custom_bg: None,
            auto_match_bg: true,
            chapter_regex: None,
            last_book: None,
            chapter_index: 0,
            scroll_offset: 0.0,
            scroll_frac: None,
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
        exe_dir().join(CONFIG_FILE)
    }

    /// 原子写时用的临时文件
    fn temp_path() -> PathBuf {
        exe_dir().join(format!("{CONFIG_FILE}.{TEMP_SUFFIX}"))
    }

    /// 上一份完好配置的备份，主文件读坏时回滚用
    fn backup_path() -> PathBuf {
        exe_dir().join(format!("{CONFIG_FILE}.{BACKUP_SUFFIX}"))
    }

    /// 旧版本（项目曾名为 novel-moyu）留下的配置文件名，仅用于兼容读取
    fn legacy_config_path() -> PathBuf {
        exe_dir().join(LEGACY_CONFIG_FILE)
    }

    /// 读配置：主文件 → 备份 → 旧文件名，都读不到才用默认值
    pub fn load() -> Self {
        read_settings(&Self::config_path())
            .or_else(|| read_settings(&Self::backup_path()))
            .or_else(|| read_settings(&Self::legacy_config_path()))
            .unwrap_or_default()
    }

    /// 保存配置：先写临时文件并落盘，再留备份，最后整份替换。
    ///
    /// 直接覆写主文件的话，若恰好写到一半断电，会留下半截 JSON，
    /// 下次启动解析失败就回退默认值、进度清零。这里改成三步：
    ///   1. 写 `.tmp` 并 fsync，确保内容真落到磁盘
    ///   2. 把现有的主文件复制成 `.bak`，保留一份可回滚的完好配置
    ///   3. 同目录 rename 覆盖主文件（同盘 rename 是原子操作）
    pub fn save(&self) {
        let Ok(text) = serde_json::to_string_pretty(self) else {
            return;
        };
        let path = Self::config_path();
        let tmp = Self::temp_path();

        if std::fs::write(&tmp, &text).is_err() {
            return;
        }
        if let Ok(f) = std::fs::OpenOptions::new().write(true).open(&tmp) {
            let _ = f.sync_all();
        }

        if path.is_file() && std::fs::copy(&path, Self::backup_path()).is_err() {
            // 备份失败不算致命，只是少一层回滚保险
        }

        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// 可执行文件所在目录；取不到时退回当前目录
fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_default()
}

/// 把 `#rrggbb` / `rrggbb` / `#rgb` 解析成颜色，手填底色用
pub fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let t = s.trim().trim_start_matches('#').trim();
    let byte = |i: usize| u8::from_str_radix(&t[i..i + 2], 16).ok();

    match t.len() {
        6 => Some([byte(0)?, byte(2)?, byte(4)?]),
        3 => {
            let one = |i: usize| {
                let v = u8::from_str_radix(&t[i..i + 1], 16).ok()?;
                Some(v * 17)
            };
            Some([one(0)?, one(1)?, one(2)?])
        }
        _ => None,
    }
}

/// 颜色转成 `#rrggbb`，显示在输入框里
pub fn to_hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// 感知亮度（0–255）：用来判断底色该配深色字还是浅色字
pub fn luminance(c: [u8; 3]) -> u8 {
    ((c[0] as u32 * 299 + c[1] as u32 * 587 + c[2] as u32 * 114) / 1000).min(255) as u8
}

/// 每个通道统一加一个偏移量，用来从底色派生出分隔线 / 悬停色
pub fn shift(c: [u8; 3], delta: i16) -> [u8; 3] {
    let f = |v: u8| (v as i16 + delta).clamp(0, 255) as u8;
    [f(c[0]), f(c[1]), f(c[2])]
}

fn read_settings(path: &Path) -> Option<Settings> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 亮度：黑 0、白 255，用来验证底色派生逻辑
    #[test]
    fn luminance_edges() {
        assert_eq!(luminance([0, 0, 0]), 0);
        assert_eq!(luminance([255, 255, 255]), 255);
    }

    /// 偏移不会越界
    #[test]
    fn shift_clamps() {
        assert_eq!(shift([10, 250, 128], 30), [40, 255, 158]);
        assert_eq!(shift([10, 20, 30], -40), [0, 0, 0]);
    }

    /// 旧配置缺新字段时要能用默认值补齐，而不是解析失败
    #[test]
    fn missing_fields_fall_back() {
        let old = r#"{"font_size":18.0,"chapter_index":3,"scroll_offset":120.0}"#;
        let s: Settings = serde_json::from_str(old).unwrap();
        assert_eq!(s.font_size, 18.0);
        assert_eq!(s.chapter_index, 3);
        assert_eq!(s.scroll_frac, None);
        assert!(s.auto_match_bg);
        assert_eq!(s.theme, Theme::Dark);
    }
}
