//! Linux 专属：用 X11 读光标位置和屏幕像素，给吸管取色用。
//!
//! 走 X11 协议本身（x11rb 纯 Rust 实现），不额外链接 libxcb。
//! Wayland 会话下拿不到根窗口像素，函数会返回 None，
//! 界面会提示改用色值手输。

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};
use x11rb::rust_connection::RustConnection;

fn connect() -> Option<(RustConnection, usize)> {
    x11rb::connect(None).ok()
}

/// 光标在屏幕上的位置（根窗口坐标）
pub fn cursor_pos() -> Option<(i32, i32)> {
    let (conn, screen_num) = connect()?;
    let root = conn.setup().roots.get(screen_num)?.root;
    let reply = conn.query_pointer(root).ok()?.reply().ok()?;
    Some((reply.root_x as i32, reply.root_y as i32))
}

/// 读屏幕上某一点的像素颜色
pub fn screen_color(x: i32, y: i32) -> Option<[u8; 3]> {
    let (conn, screen_num) = connect()?;
    let root = conn.setup().roots.get(screen_num)?.root;

    let reply = conn
        .get_image(
            ImageFormat::Z_PIXMAP,
            root,
            x as i16,
            y as i16,
            1,
            1,
            u32::MAX,
        )
        .ok()?
        .reply()
        .ok()?;

    // 24/32 位深度下是 BGRX 字节序
    match reply.data.len() {
        n if n >= 4 => Some([reply.data[2], reply.data[1], reply.data[0]]),
        n if n >= 3 => Some([reply.data[0], reply.data[1], reply.data[2]]),
        _ => None,
    }
}
