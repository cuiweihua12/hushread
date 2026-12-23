//! 全局热键：老板键与退出键。
//!
//! 事件在系统层产生，回调里做两件事：把动作塞进队列，并唤醒 egui 主循环。
//! 唤醒这一步很关键——窗口被藏起来后主循环会睡下去，不主动叫它一声，
//! 老板键就唤不回来了。
//!
//! 老板键注册了两套，哪套顺手用哪套：`Ctrl+Alt+H` 和 `Alt+反引号`。

use eframe::egui;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    /// 老板键：隐藏 / 唤出
    Toggle,
    /// 直接退出
    Quit,
}

/// 注册失败时返回 None，此时程序仍可用界面按钮操作
pub struct Hotkeys {
    // 必须持有 manager，drop 会注销热键
    _manager: GlobalHotKeyManager,
    queue: Arc<Mutex<Vec<HotkeyAction>>>,
}

impl Hotkeys {
    pub fn new(ctx: &egui::Context) -> Option<Self> {
        let manager = GlobalHotKeyManager::new().ok()?;

        let toggle = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyH);
        let toggle_alt = HotKey::new(Some(Modifiers::ALT), Code::Backquote);
        let quit = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyQ);

        if manager.register(toggle).is_err() {
            eprintln!("[novel-moyu] 老板键 Ctrl+Alt+H 注册失败（可能被别的软件占用）");
            return None;
        }
        // 备选老板键，注册失败不影响主键
        if let Err(e) = manager.register(toggle_alt) {
            eprintln!("[novel-moyu] 备选老板键 Alt+` 注册失败: {e}");
        }
        if let Err(e) = manager.register(quit) {
            eprintln!("[novel-moyu] 退出键 Ctrl+Alt+Q 注册失败: {e}");
        }

        let queue: Arc<Mutex<Vec<HotkeyAction>>> = Arc::new(Mutex::new(Vec::new()));
        let toggle_id = toggle.id();
        let toggle_alt_id = toggle_alt.id();
        let quit_id = quit.id();

        let q = Arc::clone(&queue);
        let ctx = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |ev: GlobalHotKeyEvent| {
            if ev.state != HotKeyState::Pressed {
                return;
            }
            let action = if ev.id == toggle_id || ev.id == toggle_alt_id {
                Some(HotkeyAction::Toggle)
            } else if ev.id == quit_id {
                Some(HotkeyAction::Quit)
            } else {
                None
            };

            if let Some(a) = action {
                if let Ok(mut guard) = q.lock() {
                    guard.push(a);
                }
                // 无论窗口是否可见，都推一帧让主循环处理
                ctx.request_repaint();
            }
        }));

        Some(Self {
            _manager: manager,
            queue,
        })
    }

    /// 取出一个待处理的动作，没有就返回 None
    pub fn poll(&self) -> Option<HotkeyAction> {
        self.queue.lock().ok().and_then(|mut g| g.pop())
    }
}
