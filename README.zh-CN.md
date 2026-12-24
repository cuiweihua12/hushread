<div align="center">

# hushread · 摸鱼小说阅读器

**一个伪装成普通编辑器/日志的浮动阅读器：圆角悬浮卡片、无边框、可自由拖动。**

![CI](https://github.com/cuiweihua12/hushread/actions/workflows/ci.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Platform](https://img.shields.io/badge/platform-windows%20%7C%20linux%20%7C%20macos-blue)

[English](README.md) · [更新日志](CHANGELOG.md) · [贡献指南](CONTRIBUTING.md)

</div>

---

## 效果截图

深色主界面——顶部一条极薄的工具栏，底部一条状态栏，中间安静地浮着正文：

![深色主界面](screenshots/01_深色主界面.png)

按 `Tab` 呼出侧栏，点任意一章直接跳过去；左侧可在「目录 / 书架 / 设置」之间切换：

![章节目录](screenshots/02_章节目录.png)

设置面板：按章号或章节名关键词跳转、自定义章节匹配正则、吸管取色改正文底色：

![设置面板](screenshots/03_设置面板.png)

编译日志形态，每段正文伪装成一行带时间戳的日志：

![编译日志形态](screenshots/04_编译日志形态.png)

## 操作

窗口是圆角悬浮卡片，**顶栏空白处按住即可拖动整个窗口**，右下角按住可缩放大小。

| 操作 | 按键 / 位置 |
| --- | --- |
| 滚动正文 | 鼠标滚轮 / `↑` `↓` / `W` `S` |
| 上一章 / 下一章 | `←` `→` / `PageUp` `PageDown` / `A` `D`，顶栏 `◀` `▶` |
| 跳到任意一章 | `Tab` 或 `Ctrl+L` 呼出目录点章节；也可在「设置」里填章号或章节名关键词再点跳转 |
| 换章节匹配规则 | 侧栏「设置」：选预设（第X章 / 第X节 / Chapter N / 数字. / 【标题】）或手写正则，点「应用」 |
| 改正文底色 | 侧栏「设置」：手填色值，或用「吸管」吸取屏幕上任意位置的颜色 |
| 切换书 | 侧栏「书架」标签，或把 `.txt` 拖进窗口 |
| 换伪装形态 | `F7`，顶栏「形」 |
| 换配色主题 | `Ctrl+T`，顶栏「色」 |
| 调整字号 | `Ctrl+=` / `Ctrl+-`，顶栏「A-」「A+」 |
| 沉浸模式（只留正文） | `F6`（鼠标移到窗口顶部唤出工具栏） |
| 回到本章开头 | `Home` |
| 隐藏（老板键） | `Ctrl+Alt+H` / `` Alt+` `` / `Esc` |
| 退出 | `Ctrl+Alt+Q`，顶栏叉号 |

每次拖动窗口、切换主题、调整字号、改底色都会自动写回配置，下次启动保持原样。
在「设置」的输入框里打字时，`W`/`A`/`S`/`D` 与 `Tab` 不会触发翻页，避免误操作。

## 隐蔽手段（五层）

1. **窗口形态**：无边框、半透明、始终置顶的圆角卡片，配色刻意压低对比，只让文字浮在桌面上。
2. **自由摆放**：顶栏可拖动、右下角可缩放，摆到工位上哪个角落都行，位置会被记住。
3. **系统层隐身（Windows）**：窗口创建后异步打上 `WS_EX_TOOLWINDOW`，同时清掉
   `WS_EX_APPWINDOW`，从任务栏和 `Alt+Tab` 列表里消失；改完样式再用
   `SWP_FRAMECHANGED` 通知系统刷新。
4. **老板键（全局热键）**：`Ctrl+Alt+H` 与 `` Alt+` `` 隐藏 / 唤出，`Ctrl+Alt+Q` 退出，
   `Esc` 秒隐。事件由系统层回调入队，并主动唤醒主循环，窗口藏起来后依然唤得回来。
5. **自动隐匿**：指针离开窗口超过设定毫秒数自动隐藏，默认 4 秒；`F6` 进入沉浸模式后
   连工具栏都不显示。

此外还有身份伪装：窗口标题固定为 `untitled - notepad`，release 构建不带控制台窗口，
正文可一键改写为 `//` 行注释、`/* */` 块注释或带时间戳的编译日志。

## 运行

```bash
git clone https://github.com/cuiweihua12/hushread.git
cd hushread
cargo run --release                                   # 直接跑
cargo run --release -- books/示例小说.txt              # 启动即开某本书
```

也可把 `.txt` 直接**拖进窗口**，或放进 `books/` 目录后在「书架」里挑。配置写在可执行文件
同目录的 `hushread_config.json`，是绿色免安装风格；删除它即可清空全部阅读记录，详见
[存储与卸载说明](docs/storage-and-uninstall.md)。

## 目录结构

```text
hushread/
├── Cargo.toml
├── books/示例小说.txt           # 示例小说
├── screenshots/                # 真实运行截图
└── src/
    ├── main.rs                 # 入口：窗口选项、字体、命令行开书
    ├── app.rs                  # 应用状态、拖动、目录面板、热键、自动隐匿、绘制
    ├── config.rs               # 设置项、主题配色、读写
    ├── hotkey.rs               # 全局热键注册（回调 + 队列 + 唤醒主循环）
    ├── reader/mod.rs           # 章节跳转、滚动进度、按形态重建显示行
    ├── source/
    │   ├── mod.rs              # 书籍加载入口（epub 分支已预留）
    │   └── txt.rs              # TXT 读取、编码识别、正则分章
    ├── ui/
    │   ├── mod.rs              # 主题配色、自绘图标、伪装文本生成
    │   └── fonts.rs            # 中文字体加载（按平台候选路径）
    └── platform/
        ├── mod.rs              # 平台分发
        ├── windows.rs          # 任务栏 / Alt+Tab 隐身、吸管取色
        └── linux.rs            # X11 版吸管取色
```

## 实现说明

- **图标全部自绘**：箭头、目录、拖动把手、关闭都走 `egui::Painter` 画线，不依赖任何符号
  字体，因此不会出现 emoji / 箭头渲染成方块的问题。
- **中文字体按平台探测**：Windows 找微软雅黑 / 黑体 / 宋体，macOS 找苹方，Linux 找
  Noto / 文泉驿，找不到时退回英文界面而不崩溃。
- **窗口拖动**由顶栏的拖动区触发 `ViewportCommand::StartDrag`，缩放由右下角触发
  `ViewportCommand::BeginResize`，都是系统原生拖拽，手感与普通窗口一致。

## 平台说明

- **Windows**：隐蔽最完整，任务栏与 `Alt+Tab` 都能隐身。
- **Linux / macOS**：无边框、置顶、拖动、热键、自动隐藏照常工作；任务栏隐身依赖系统的
  透明合成器，没有合成器时半透明会退化成不透明。

## 已实现 / 待接入

- 已实现：TXT 阅读（UTF-8 / GB18030 / UTF-16 自动识别）、内置默认「第X章 章节名」正则 +
  用户自定义正则分章、章节目录点击跳转、按章号 / 关键词跳转、`WASD` 与方向键翻章滚动、
  书架切换、滚动进度记忆、字号行距不透明度可调、自定义正文底色（吸管取色 + 手填色值）、
  三套配色主题、四种伪装形态、沉浸模式、窗口拖动与缩放、全局老板键（两套）、自动隐匿、
  拖拽开书、命令行开书。
- 待接入：EPUB 解析（`source/mod.rs` 已留分支并给出明确提示）、托盘图标与开机自启。

## 免责声明

本工具面向个人在休息时段的合法阅读使用。请遵守你所在单位的规章制度、所读书籍的著作权
以及当地法律。它**并非**用来规避企业监控或审计软件——屏幕截图类审计工具依然会记录下
显示的内容。

## 参与贡献

欢迎提交 Issue 与 Pull Request，请先阅读[贡献指南](CONTRIBUTING.md)与
[行为准则](CODE_OF_CONDUCT.md)。安全问题请按[安全政策](SECURITY.md)私下报告。

## 许可

本项目以 [MIT 许可证](LICENSE)发布。
