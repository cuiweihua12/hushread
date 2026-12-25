//! Linux 专属：用 X11 读光标位置和屏幕像素，给吸管取色与配色匹配用。
//!
//! 走 X11 协议本身（x11rb 纯 Rust 实现），不额外链接 libxcb。
//! Wayland 会话下拿不到根窗口像素，函数会返回 None，
//! 界面会提示改用色值手输。

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, ImageFormat};
use x11rb::rust_connection::RustConnection;

/// 采样网格：横 6 点、纵 4 点
const GRID_COLS: usize = 6;
const GRID_ROWS: usize = 4;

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

/// 采样当前活动窗口的主色调，让本工具窗口融进旁边的界面。
///
/// 优先用 EWMH 的 `_NET_ACTIVE_WINDOW` 找到活动窗口；
/// 没有窗口管理器（例如裸 Xvfb）时退回屏幕四角，避开居中的本方窗口。
/// Wayland 或取不到像素时返回 None，界面保持原配色。
pub fn foreground_color() -> Option<[u8; 3]> {
    let (conn, screen_num) = connect()?;
    let root = conn.setup().roots.get(screen_num)?.root;
    let root_geo = conn.get_geometry(root).ok()?.reply().ok()?;
    let (rw, rh) = (root_geo.width as i32, root_geo.height as i32);

    let samples = match active_window_region(&conn, root) {
        Some(region) => {
            let (x, y, w, h) = clamp_region(region, rw, rh)?;
            sample_region(&conn, root, (x, y, w, h))?
        }
        None => sample_corners(&conn, root, rw, rh)?,
    };
    super::dominant_color(&samples)
}

/// 没有活动窗口信息时，采样屏幕四角的小块区域。
/// 四角一般不会被居中的本工具窗口盖住，比取屏幕中心更靠谱。
fn sample_corners(conn: &RustConnection, root: u32, rw: i32, rh: i32) -> Option<Vec<[u8; 3]>> {
    let side = 60.min(rw / 8).min(rh / 8).max(8) as u16;
    let spots = [
        (0, 0),
        (rw - side as i32, 0),
        (0, rh - side as i32),
        (rw - side as i32, rh - side as i32),
    ];

    let mut out = Vec::new();
    for (x, y) in spots {
        if let Some(v) = sample_region(conn, root, (x.max(0), y.max(0), side, side)) {
            out.extend(v);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// 活动窗口的位置与大小（相对根窗口）
fn active_window_region(conn: &RustConnection, root: u32) -> Option<(i32, i32, u16, u16)> {
    let atom = conn
        .intern_atom(false, b"_NET_ACTIVE_WINDOW")
        .ok()?
        .reply()
        .ok()?
        .atom;
    if atom == 0 {
        return None;
    }

    let prop = conn
        .get_property(false, root, atom, AtomEnum::WINDOW, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    let win = prop.value32().and_then(|mut it| it.next())?;
    if win == 0 {
        return None;
    }

    let geo = conn.get_geometry(win).ok()?.reply().ok()?;
    if geo.width < 8 || geo.height < 8 {
        return None;
    }
    Some((geo.x as i32, geo.y as i32, geo.width, geo.height))
}

/// 把区域夹进屏幕范围，避免请求越界像素
fn clamp_region(
    (x, y, w, h): (i32, i32, u16, u16),
    rw: i32,
    rh: i32,
) -> Option<(i32, i32, u16, u16)> {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w as i32).min(rw);
    let y1 = (y + h as i32).min(rh);
    if x1 - x0 < 8 || y1 - y0 < 8 {
        return None;
    }
    Some((x0, y0, (x1 - x0) as u16, (y1 - y0) as u16))
}

/// 一次性抓取整块区域，再按网格取像素点
fn sample_region(
    conn: &RustConnection,
    root: u32,
    (x, y, w, h): (i32, i32, u16, u16),
) -> Option<Vec<[u8; 3]>> {
    let reply = conn
        .get_image(
            ImageFormat::Z_PIXMAP,
            root,
            x as i16,
            y as i16,
            w,
            h,
            u32::MAX,
        )
        .ok()?
        .reply()
        .ok()?;

    let data = reply.data;
    let total = w as usize * h as usize;
    // Z_PIXMAP 一般每像素 4 字节（BGRX），个别深度下是 3 字节
    let bpp = if data.len() >= total * 4 {
        4
    } else if data.len() >= total * 3 {
        3
    } else {
        return None;
    };

    let mut out = Vec::with_capacity(GRID_COLS * GRID_ROWS);
    for row in 0..GRID_ROWS {
        for col in 0..GRID_COLS {
            let px = (w as usize - 1) * col / (GRID_COLS - 1);
            let py = (h as usize - 1) * row / (GRID_ROWS - 1);
            let off = (py * w as usize + px) * bpp;
            if off + bpp > data.len() {
                continue;
            }
            out.push(if bpp == 4 {
                [data[off + 2], data[off + 1], data[off]]
            } else {
                [data[off], data[off + 1], data[off + 2]]
            });
        }
    }
    Some(out)
}
