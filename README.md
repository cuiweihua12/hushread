<div align="center">

# hushread · a stealth novel reader

**A floating reader disguised as an ordinary editor/log window: rounded translucent card, no frame, freely draggable.**

![CI](https://github.com/cuiweihua12/hushread/actions/workflows/ci.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Platform](https://img.shields.io/badge/platform-windows%20%7C%20linux%20%7C%20macos-blue)

[中文](README.zh-CN.md) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Storage & uninstall](docs/storage-and-uninstall.md)

</div>

---

## Screenshots

Dark theme — a hair-thin toolbar on top, a status bar at the bottom, text floating in between:

![Dark theme](screenshots/01_深色主界面.png)

Press `Tab` to open the side panel and jump to any chapter; switch between
「目录 / 书架 / 设置」(TOC / bookshelf / settings) on the left:

![Chapter list](screenshots/02_章节目录.png)

Settings panel: jump by chapter number or title keyword, customise the chapter regex, and
pick a body background colour with the eyedropper:

![Settings](screenshots/03_设置面板.png)

Log-stream disguise — every paragraph becomes a timestamped log line:

![Log stream](screenshots/04_编译日志形态.png)

## Usage

The window is a rounded floating card. **Drag anywhere on the empty part of the top bar to
move it**, and drag the bottom-right corner to resize.

| Action | Key / control |
| --- | --- |
| Scroll the text | mouse wheel / `↑` `↓` / `W` `S` |
| Previous / next chapter | `←` `→` / `PageUp` `PageDown` / `A` `D`, top-bar `◀` `▶` |
| Jump to any chapter | `Tab` or `Ctrl+L` then click a chapter; or type a chapter number / title keyword in 「设置」 |
| Change the chapter regex | 「设置」→ pick a preset (第X章 / 第X节 / Chapter N / 数字. / 【标题】) or write your own, then Apply |
| Change the body background | 「设置」→ type a hex colour, use the eyedropper to sample any pixel on screen, or let the window auto-match the foreground app's colour |
| Switch book | the 「书架」tab in the side panel, or drop a `.txt` onto the window |
| Cycle disguise | `F7`, top-bar 「形」 |
| Cycle theme | `Ctrl+T`, top-bar 「色」 |
| Font size | `Ctrl+=` / `Ctrl+-`, top-bar 「A-」「A+」 |
| Immersive mode (text only) | `F6` (move the pointer to the top edge to reveal the toolbar) |
| Back to top of chapter | `Home` |
| Hide (boss key) | `Ctrl+Alt+H` / `` Alt+` `` / `Esc` |
| Quit | `Ctrl+Alt+Q`, top-bar close button |

Window position, theme, font size and background colour are written back to the config
automatically. While a text field in 「设置」 has focus, `W`/`A`/`S`/`D` and `Tab` do not
trigger navigation.

## How the camouflage works (five layers)

1. **Window shape** — borderless, translucent, always-on-top rounded card with deliberately
   low-contrast colours, so only the text floats above the desktop. On start-up and on every
   hotkey reveal it also samples the foreground app's dominant colour and tints the window to
   match, so it reads as part of the interface beside it.
2. **Free placement** — draggable top bar and a resizable bottom-right corner; the position is
   remembered between runs.
3. **OS-level hiding (Windows)** — after the window is created the app asynchronously adds
   `WS_EX_TOOLWINDOW` and clears `WS_EX_APPWINDOW`, removing it from the taskbar and the
   `Alt+Tab` list, then notifies the shell with `SWP_FRAMECHANGED`.
4. **Boss key (global hotkeys)** — `Ctrl+Alt+H` and `` Alt+` `` toggle visibility,
   `Ctrl+Alt+Q` quits, `Esc` hides instantly. Events are queued from the system callback and
   the main loop is woken up, so the window can always be brought back.
5. **Auto-hide** — the window hides itself a configurable number of milliseconds after the
   pointer leaves it (4 s by default), and `F6` hides even the toolbar.

As identity camouflage the window title is fixed to `untitled - notepad`, release builds carry
no console window, and the body text can be rewritten as `//` line comments, `/* */` block
comments or a timestamped log stream.

## Build & run

```bash
git clone https://github.com/cuiweihua12/hushread.git
cd hushread
cargo run --release                                   # just run
cargo run --release -- books/示例小说.txt              # open a book on start
```

You can also drop a `.txt` onto the window or put books into `books/` and pick one from the
「书架」tab. Settings live in `hushread_config.json` next to the executable — no installer needed.

## Project layout

```text
hushread/
├── Cargo.toml
├── books/示例小说.txt           # sample novel
├── screenshots/                # real run captures
└── src/
    ├── main.rs                 # entry: window options, fonts, CLI book
    ├── app.rs                  # state, dragging, chapter panel, hotkeys, auto-hide, painting
    ├── config.rs               # settings, theme palettes, persistence
    ├── hotkey.rs               # global hotkey registration
    ├── reader/mod.rs           # chapter navigation, scroll progress
    ├── source/{mod.rs,txt.rs}  # book loading, encoding detection, chapter splitting
    ├── ui/{mod.rs,fonts.rs}    # themes, hand-drawn icons, disguise text, CJK fonts
    └── platform/
        ├── windows.rs          # taskbar / Alt+Tab hiding, eyedropper
        └── linux.rs            # X11 eyedropper
```

## Notes

- **Icons are drawn by hand** with `egui::Painter` instead of relying on symbol fonts, so no
  glyph ever renders as a tofu box.
- **Window drag** uses `ViewportCommand::StartDrag` on the top bar, and resize uses
  `ViewportCommand::BeginResize` on the bottom-right corner — native gestures, same feel as an
  ordinary window.
- **Windows** hides from the taskbar and `Alt+Tab`; **Linux / macOS** support everything except
  that OS-level hiding, which depends on a compositor for translucency. Foreground colour
  auto-matching works on Windows and on Linux under X11; on Wayland, or when screen pixels
  cannot be read, the current colour is kept.

## Memory

- **Renderer is glow (OpenGL)**: eframe enables the wgpu backend by default, which pulls in
  Vulkan / DX12 and pipeline caches this tool never needs. Run a release build —
  `cargo run` (debug) uses noticeably more memory.
- **One copy of the book text**: chapters reference the whole text by byte range instead of each
  holding its own string.
- **The current chapter is laid out in a single pass**: egui is immediate-mode, so a very long
  chapter raises memory in proportion to its length. Known optimisation point.

## Roadmap

- Done: TXT reading (UTF-8 / GB18030 / UTF-16), built-in 「第X章 章节名」 default plus
  user-defined chapter regex, click-to-jump chapter list, jump by chapter number / title
  keyword, `WASD` and arrow-key navigation, bookshelf, semantic reading progress
  (chapter-local fraction, autosaved every few seconds, config written atomically with a
  backup), adjustable
  font/line-height/opacity, custom body background colour (eyedropper + hex + foreground
  auto-match), three themes, four disguises, immersive mode, window drag & resize, two boss keys,
  auto-hide, drag-and-drop and CLI book opening.
- Planned: EPUB parsing (branch reserved in `source/mod.rs`), tray icon and autostart.

## Disclaimer

This tool is meant for lawful personal reading during breaks. Please follow your employer's
rules, the copyright of any book you read, and local law. It is **not** designed to evade
corporate monitoring or auditing software — screenshot-based tools will still capture what is
on screen.

## License

Released under the [MIT License](LICENSE).
