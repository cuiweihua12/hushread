//! Windows 专属：给窗口加上 `WS_EX_TOOLWINDOW` 扩展样式，
//! 这样它既不出现在任务栏，也不出现在 Alt+Tab 列表里。
//!
//! 这一步必须在窗口真正创建之后做，所以要等一小会儿再去找窗口句柄。

use crate::config::WINDOW_TITLE;
use std::thread;
use std::time::Duration;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetForegroundWindow, GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos,
    GWL_EXSTYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};

/// 窗口创建后异步抹掉任务栏痕迹。失败也不影响程序运行，
/// 只是隐蔽性少一层。
pub fn after_window_created() {
    thread::spawn(|| {
        // 等窗口真正建好、标题生效
        thread::sleep(Duration::from_millis(400));
        if let Some(hwnd) = find_our_window() {
            unsafe { strip_from_taskbar(hwnd) };
        }
    });
}

fn find_our_window() -> Option<HWND> {
    let wide: Vec<u16> = WINDOW_TITLE
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        // 先按标题找，找不到就退回当前前台窗口
        let hwnd = FindWindowW(None, PCWSTR(wide.as_ptr())).unwrap_or_default();
        if !hwnd.0.is_null() {
            return Some(hwnd);
        }
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            return Some(fg);
        }
    }
    None
}

unsafe fn strip_from_taskbar(hwnd: HWND) {
    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);

    // 清掉 APPWINDOW（会强制进任务栏），加上 TOOLWINDOW（跳过任务栏和 Alt+Tab）
    let mask = (WS_EX_APPWINDOW.0 | WS_EX_TOOLWINDOW.0) as isize;
    let new_style = (ex_style & !mask) | WS_EX_TOOLWINDOW.0 as isize;

    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);

    // 改扩展样式后要用 SWP_FRAMECHANGED 通知系统刷新
    let _ = SetWindowPos(
        hwnd,
        None,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE,
    );
}
