<div align="center">

# novel-moyu

**A stealthy floating novel reader for the desktop — hides in plain sight.**

A tiny Rust reader that turns your novel into something nobody would look twice at:
a low-contrast overlay, a block of source-code comments, or a stream of build logs.

![CI](https://github.com/cuiweihua12/novel-moyu/actions/workflows/ci.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Platform](https://img.shields.io/badge/platform-windows%20%7C%20linux%20%7C%20macos-blue)

[中文说明](README.zh-CN.md) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

</div>

---

## Screenshots

Plain-text mode — a faint, low-contrast overlay that sits quietly on the desktop:

![Plain-text mode](screenshots/运行效果_纯正文形态.png)

Build-log mode — every paragraph becomes a timestamped log line:

![Build-log mode](screenshots/运行效果_编译日志伪装形态.png)

## Features

- **Frameless, translucent, always-on-top window.** Deliberately low-contrast text,
  no decorations, no title bar chrome.
- **Windows taskbar stealth.** After the window is created it asynchronously gains the
  `WS_EX_TOOLWINDOW` extended style and loses `WS_EX_APPWINDOW`, so it disappears from
  both the taskbar and the `Alt+Tab` switcher (`SWP_FRAMECHANGED` refreshes the frame).
- **Global boss key.** `Ctrl+Alt+H` toggles visibility, `Ctrl+Alt+Q` quits. Hotkey events
  are queued from the OS callback and wake the main loop, so the window can be summoned
  back even while hidden.
- **Auto-hide.** The window hides itself once the pointer has left it for a while
  (4 seconds by default, configurable).
- **Four disguise modes.** Plain text, `//` line comments, `/* */` block comments, or a
  timestamped build-log stream — switch with `F7`.
- **TXT reading.** Automatic UTF-8 / GB18030 / UTF-16 detection, regex chapter splitting,
  and chapter navigation.
- **Progress memory.** Chapter index and scroll offset are stored per book.
- **Portable.** Release builds ship without a console window; settings live in
  `moyu_config.json` next to the executable.

## Getting started

### Build from source

```bash
git clone https://github.com/cuiweihua12/novel-moyu.git
cd novel-moyu
cargo build --release --locked
```

The binary is produced at `target/release/novel-moyu` (or `novel-moyu.exe` on Windows).

### Run

```bash
cargo run --release                                   # start empty
cargo run --release -- books/sample_novel.txt         # open a book on launch
```

You can also drag a `.txt` file into the window, or drop books into the `books/` folder
and pick one from the panel.

## Controls

| Action | Key / control |
| --- | --- |
| Previous chapter | `PageUp` / `←` / `Ctrl+↑`, toolbar `⏮` |
| Next chapter | `PageDown` / `→` / `Ctrl+↓`, toolbar `⏭` |
| Cycle disguise mode | `F7`, toolbar `🎭` |
| Toggle toolbar | `F6` |
| Hide (boss key) | `Ctrl+Alt+H`, `Esc`, toolbar `✕` |
| Quit | `Ctrl+Alt+Q` |

## Configuration

Settings are written to `moyu_config.json` next to the executable. The file covers font
size, line height, foreground and background colors, opacity, the auto-hide delay, the
active disguise mode and the last opened book. Edits take effect on the next launch.

## Project layout

```text
novel-moyu/
├── Cargo.toml
├── books/sample_novel.txt      # bundled sample book
├── screenshots/                # real run screenshots
└── src/
    ├── main.rs                 # entry: window options, fonts, book from CLI
    ├── app.rs                  # app state, hotkeys, auto-hide, painting
    ├── config.rs               # settings and (de)serialization
    ├── hotkey.rs               # global hotkey registration (callback + queue + wake)
    ├── reader/mod.rs           # chapter navigation, scroll progress, display lines
    ├── source/
    │   ├── mod.rs              # book loading entry (EPUB branch reserved)
    │   └── txt.rs              # TXT reading, encoding detection, chapter splitting
    ├── ui/
    │   ├── mod.rs              # disguise text, transparent fill, quiet buttons
    │   └── fonts.rs            # CJK font loading (candidate paths per platform)
    └── platform/
        ├── mod.rs
        └── windows.rs          # taskbar / Alt+Tab stealth
```

## Platform support

| Platform | Status |
| --- | --- |
| **Windows** | Full stealth — taskbar and `Alt+Tab` hiding work. |
| **Linux / macOS** | Frameless, always-on-top, hotkeys and auto-hide work; taskbar hiding depends on the system's transparency compositor. |

## Status and roadmap

Implemented: TXT reading, regex chapter splitting, chapter navigation, scroll progress
memory, adjustable font/line-height/color/opacity, four disguise modes, global boss key,
auto-hide, drag-and-drop and CLI opening.

Not yet implemented: EPUB parsing (the branch exists in `src/source/mod.rs` and reports a
clear message), tray icon, and launch-at-login.

## Disclaimer

This tool is meant for personal, legitimate reading during breaks. Please respect your
employer's policies, the copyright of the books you read, and local law. It is **not**
designed to evade corporate monitoring or audit software — screen-capture auditing tools
can still record what is displayed.

## Contributing

Issues and pull requests are welcome. See [`CONTRIBUTING.md`](CONTRIBUTING.md) and our
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). For security reports, follow
[`SECURITY.md`](SECURITY.md).

## License

Released under the [MIT License](LICENSE).
