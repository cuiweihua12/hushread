//! 平台相关代码集中在这里，便于以后往 mac / Linux 扩。
//!
//! 对外提供三件事：窗口创建后的系统层伪装、光标位置、屏幕取色，
//! 以及"当前前景窗口的主色调"（给窗口自动匹配配色用）。

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{after_window_created, cursor_pos, foreground_color, screen_color};

#[cfg(target_os = "linux")]
pub use linux::{cursor_pos, foreground_color, screen_color};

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

/// 其他平台取不到前景窗口配色，自动匹配会静默跳过。
#[cfg(not(any(windows, target_os = "linux")))]
pub fn foreground_color() -> Option<[u8; 3]> {
    None
}

/// 从采样点里挑主色调：每通道量化到 5 位后统计出现次数，
/// 取最多的那一档，再对该档内的点求平均。
///
/// 用众数而不是全体平均，是为了让"大面积的窗口背景色"胜出，
/// 不至于被标题栏、按钮、文字这些小面积高对比像素带偏。
#[cfg(any(windows, target_os = "linux"))]
pub(crate) fn dominant_color(samples: &[[u8; 3]]) -> Option<[u8; 3]> {
    if samples.is_empty() {
        return None;
    }

    let key =
        |c: &[u8; 3]| ((c[0] as u16 >> 3) << 10) | ((c[1] as u16 >> 3) << 5) | (c[2] as u16 >> 3);

    let mut buckets: std::collections::HashMap<u16, (usize, [u32; 3])> =
        std::collections::HashMap::new();
    for s in samples {
        let e = buckets.entry(key(s)).or_insert((0, [0, 0, 0]));
        e.0 += 1;
        e.1[0] += s[0] as u32;
        e.1[1] += s[1] as u32;
        e.1[2] += s[2] as u32;
    }

    let (count, sum) = *buckets.values().max_by_key(|(n, _)| *n)?;
    let n = count as u32;
    if n == 0 {
        return None;
    }

    Some([(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8])
}

#[cfg(all(test, any(windows, target_os = "linux")))]
mod tests {
    use super::*;

    /// 大面积背景色要压过小面积高对比像素
    #[test]
    fn dominant_prefers_background() {
        let mut samples = vec![[32, 34, 40]; 30];
        samples.extend_from_slice(&[[255, 255, 255]; 3]);
        let c = dominant_color(&samples).unwrap();
        assert!(c[0] < 45 && c[2] < 55, "应取深色背景，实得 {c:?}");
    }

    /// 空采样返回 None，不 panic
    #[test]
    fn dominant_empty() {
        assert!(dominant_color(&[]).is_none());
    }
}
