//! 平台相关代码集中在这里，便于以后往 mac / Linux 扩。

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::after_window_created;

/// 非 Windows 平台没有"从任务栏抹掉"这一步，
/// 只能靠透明 + 无边框 + 热键隐蔽。
#[cfg(not(windows))]
pub fn after_window_created() {}
