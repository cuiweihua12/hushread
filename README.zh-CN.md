<div align="center">

# novel-moyu · 摸鱼小说阅读器

**一个伪装成普通编辑器/日志的浮动阅读器，隐蔽性来自窗口层伪装与低对比度排版。**

![CI](https://github.com/cuiweihua12/novel-moyu/actions/workflows/ci.yml/badge.svg)
![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Platform](https://img.shields.io/badge/platform-windows%20%7C%20linux%20%7C%20macos-blue)

[English](README.md) · [更新日志](CHANGELOG.md) · [贡献指南](CONTRIBUTING.md)

</div>

---

## 效果截图

纯正文形态——低对比度浅灰字，安静地浮在桌面上：

![纯正文形态](screenshots/运行效果_纯正文形态.png)

编译日志形态——每段正文伪装成一行带时间戳的日志：

![编译日志伪装形态](screenshots/运行效果_编译日志伪装形态.png)

## 隐蔽手段（四层）

1. **窗口形态**：无边框 + 半透明 + 始终置顶，只让文字浮在桌面上，配色刻意压低对比。
2. **系统层隐身（Windows）**：窗口创建后异步打上 `WS_EX_TOOLWINDOW`，同时清掉
   `WS_EX_APPWINDOW`，从任务栏和 `Alt+Tab` 列表里消失；改完样式再用
   `SWP_FRAMECHANGED` 通知系统刷新。
3. **老板键（全局热键）**：`Ctrl+Alt+H` 隐藏 / 唤出，`Ctrl+Alt+Q` 退出。事件由系统层
   回调入队，并主动唤醒主循环，窗口藏起来后依然唤得回来。
4. **自动隐匿**：指针离开窗口超过设定毫秒数自动隐藏，默认 4 秒；`Esc` 立即隐藏。

此外还有身份伪装：窗口标题固定为 `untitled - notepad`，release 构建不带控制台窗口，
正文可一键改写为 `//` 行注释、`/* */` 块注释或带时间戳的编译日志。

## 运行

```bash
git clone https://github.com/cuiweihua12/novel-moyu.git
cd novel-moyu
cargo run --release                                   # 直接跑
cargo run --release -- books/sample_novel.txt         # 启动即开某本书
```

也可把 `.txt` 直接**拖进窗口**，或放进 `books/` 目录在设置面板里挑。配置写在可执行文件
同目录的 `moyu_config.json`，是绿色免安装风格。

## 操作

| 操作 | 按键 / 位置 |
| --- | --- |
| 上一章 | `PageUp` / `←` / `Ctrl+↑`，工具栏 `⏮` |
| 下一章 | `PageDown` / `→` / `Ctrl+↓`，工具栏 `⏭` |
| 切换伪装形态 | `F7`，工具栏 `🎭` |
| 显隐工具栏 | `F6` |
| 隐藏（老板键） | `Ctrl+Alt+H`、`Esc`、工具栏 `✕` |
| 退出 | `Ctrl+Alt+Q` |

## 目录结构

```text
novel-moyu/
├── Cargo.toml
├── books/sample_novel.txt      # 示例小说
├── screenshots/                # 真实运行截图
└── src/
    ├── main.rs                 # 入口：窗口选项、字体、命令行开书
    ├── app.rs                  # 应用状态、热键、自动隐匿、绘制
    ├── config.rs               # 设置项与读写
    ├── hotkey.rs               # 全局热键注册（回调 + 队列 + 唤醒主循环）
    ├── reader/mod.rs           # 章节导航、滚动进度、按形态重建显示行
    ├── source/
    │   ├── mod.rs              # 书籍加载入口（epub 分支已预留）
    │   └── txt.rs              # TXT 读取、编码识别、正则分章
    ├── ui/
    │   ├── mod.rs              # 伪装文本生成、透明底、朴素按钮
    │   └── fonts.rs            # 中文字体加载（按平台候选路径）
    └── platform/
        ├── mod.rs
        └── windows.rs          # 任务栏 / Alt+Tab 隐身
```

## 平台说明

- **Windows**：隐蔽最完整，任务栏与 `Alt+Tab` 都能隐身。
- **Linux / macOS**：无边框、置顶、热键、自动隐藏照常工作；任务栏隐身依赖系统的透明
  合成器，没有合成器时半透明会退化成不透明。

## 已实现 / 待接入

- 已实现：TXT 阅读（UTF-8 / GB18030 / UTF-16 自动识别）、正则分章、章节导航、滚动进度
  记忆、字号行距配色不透明度可调、四种伪装形态、全局老板键、自动隐匿、拖拽开书、
  命令行开书。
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
