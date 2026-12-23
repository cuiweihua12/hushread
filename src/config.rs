use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 窗口标题只用于任务栏 / Alt+Tab 显示，刻意伪装成普通编辑器
pub const WINDOW_TITLE: &str = "untitled - notepad";

/// 正文伪装形态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_size: f32,
    pub line_height: f32,
    pub opacity: f32,
    pub bg: [u8; 3],
    pub fg: [u8; 3],
    pub hide_on_mouse_out: bool,
    pub mouse_out_delay_ms: u64,
    pub disguise: Disguise,
    pub show_toolbar: bool,
    pub last_book: Option<PathBuf>,
    pub chapter_index: usize,
    pub scroll_offset: f32,
    pub window_w: f32,
    pub window_h: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            line_height: 1.5,
            opacity: 0.90,
            bg: [18, 18, 20],
            // 刻意使用低对比度的浅灰，远看只是一片细密的灰字
            fg: [150, 150, 155],
            hide_on_mouse_out: true,
            mouse_out_delay_ms: 4000,
            disguise: Disguise::None,
            show_toolbar: true,
            last_book: None,
            chapter_index: 0,
            scroll_offset: 0.0,
            window_w: 520.0,
            window_h: 360.0,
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
