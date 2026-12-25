//! Windows 专属：给窗口加上 `WS_EX_TOOLWINDOW` 扩展样式，
//! 这样它既不出现在任务栏，也不出现在 Alt+Tab 列表里；
//! 另外提供吸管取色与"前景窗口主色调"采样。
//!
//! 抹样式这一步必须在窗口真正创建之后做，所以要等一小会儿再去找窗口句柄。

use crate::config::WINDOW_TITLE;
use std::thread;
use std::time::Duration;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC, CLR_INVALID};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetCursorPos, GetForegroundWindow, GetSystemMetrics, GetWindow, GetWindowLongPtrW,
    GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetWindowLongPtrW,
    SetWindowPos, GWL_EXSTYLE, GW_HWNDNEXT, SM_CXSCREEN, SM_CYSCREEN, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};

/// 采样网格：横 6 点、纵 4 点，够反映窗口主色又不至于频繁调用 GDI
const GRID_COLS: i32 = 6;
const GRID_ROWS: i32 = 4;
/// 采样时在窗口矩形内缩进的比例，避开边框、阴影与圆角
const INSET: f32 = 0.12;

/// 光标在屏幕上的位置（物理像素），吸管取色用
pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p).ok()? };
    Some((p.x, p.y))
}

/// 读屏幕上某一点的像素颜色，吸管取色用。
/// 取整个屏幕的 DC，所以吸到的是屏幕上真实显示的颜色。
pub fn screen_color(x: i32, y: i32) -> Option<[u8; 3]> {
    unsafe {
        let hdc = GetDC(None);
        if hdc.is_invalid() {
            return None;
        }
        let color = GetPixel(hdc, x, y);
        let _ = ReleaseDC(None, hdc);

        if color.0 == CLR_INVALID {
            return None;
        }
        colorref_to_rgb(color.0)
    }
}

/// 采样当前前景窗口的主色调，让本工具窗口能融进旁边那块界面。
///
/// 刚启动或刚被唤出时，前台窗口往往就是我们自己；
/// 这时沿 Z 序往下找第一个"别人的、可见的、没最小化"的窗口再采样，
/// 取不到就返回 None，界面保持原配色。
pub fn foreground_color() -> Option<[u8; 3]> {
    unsafe {
        let mut hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            hwnd = GetWindow(hwnd, GW_HWNDNEXT).unwrap_or_default();
        }

        // 至多往后找 16 个窗口，避免在极端窗口堆叠下空转
        let mut target: Option<HWND> = None;
        for _ in 0..16 {
            if hwnd.0.is_null() {
                break;
            }
            if is_usable_window(hwnd) {
                target = Some(hwnd);
                break;
            }
            hwnd = match GetWindow(hwnd, GW_HWNDNEXT) {
                Ok(h) => h,
                Err(_) => break,
            };
        }
        let hwnd = target?;
        dominant_of_window(hwnd)
    }
}

/// 别人的窗口、可见、且没有最小化，才适合作为配色的参照
unsafe fn is_usable_window(hwnd: HWND) -> bool {
    if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return false;
    }
    let mut pid = 0u32;
    let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid as *mut u32));
    pid != 0 && pid != GetCurrentProcessId()
}

unsafe fn dominant_of_window(hwnd: HWND) -> Option<[u8; 3]> {
    let mut rect = RECT::default();
    GetWindowRect(hwnd, &mut rect).ok()?;

    // 夹到屏幕范围内：窗口可能有一部分在屏幕外
    let sw = GetSystemMetrics(SM_CXSCREEN);
    let sh = GetSystemMetrics(SM_CYSCREEN);
    let x0 = rect.left.max(0);
    let y0 = rect.top.max(0);
    let x1 = rect.right.min(sw);
    let y1 = rect.bottom.min(sh);
    if x1 - x0 < 8 || y1 - y0 < 8 {
        return None;
    }

    let inset_x = ((x1 - x0) as f32 * INSET) as i32;
    let inset_y = ((y1 - y0) as f32 * INSET) as i32;
    let gx0 = x0 + inset_x;
    let gx1 = x1 - inset_x;
    let gy0 = y0 + inset_y;
    let gy1 = y1 - inset_y;

    let hdc = GetDC(None);
    if hdc.is_invalid() {
        return None;
    }

    let mut samples = Vec::with_capacity((GRID_COLS * GRID_ROWS) as usize);
    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let x = gx0 + (gx1 - gx0) * col / (GRID_COLS - 1);
            let y = gy0 + (gy1 - gy0) * row / (GRID_ROWS - 1);
            let px = GetPixel(hdc, x, y);
            if px.0 != CLR_INVALID {
                if let Some(rgb) = colorref_to_rgb(px.0) {
                    samples.push(rgb);
                }
            }
        }
    }
    let _ = ReleaseDC(None, hdc);

    super::dominant_color(&samples)
}

/// COLORREF 的字节序是 0x00BBGGRR，要翻成 RGB
fn colorref_to_rgb(v: u32) -> Option<[u8; 3]> {
    if v == CLR_INVALID {
        return None;
    }
    Some([
        (v & 0xFF) as u8,
        ((v >> 8) & 0xFF) as u8,
        ((v >> 16) & 0xFF) as u8,
    ])
}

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
