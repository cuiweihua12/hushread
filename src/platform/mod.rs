//! 平台相关代码集中在这里，便于以后往 mac / Linux 扩。

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{after_window_created, cursor_pos, screen_color};

#[cfg(target_os = "linux")]
pub use linux::{cursor_pos, screen_color};

/// 非 Windows 平台没有"从任务栏抹掉"这一步，
/// 只能靠透明 + 无边框 + 热键隐蔽。
#[cfg(not(windows))]
pub fn after_window_created() {}

/// 其他平台（如 macOS）暂时拿不到屏幕像素，吸管会返回 None，
/// 界面上会提示改用色值输入。
#[cfg(not(any(windows, target_os = "linux")))]
pub fn cursor_pos() -> Option<(i32, i32)> {
    None
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn screen_color(_x: i32, _y: i32) -> Option<[u8; 3]> {
    None
}
