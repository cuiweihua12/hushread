# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-23

### Added

- 浮动阅读窗口：无边框、半透明、始终置顶，配色刻意压低对比度。
- Windows 平台隐身：窗口创建后异步附加 `WS_EX_TOOLWINDOW` 扩展样式并清除
  `WS_EX_APPWINDOW`，从任务栏与 `Alt+Tab` 列表中消失，改完样式以
  `SWP_FRAMECHANGED` 通知系统刷新。
- 全局老板键：`Ctrl+Alt+H` 隐藏 / 唤出，`Ctrl+Alt+Q` 退出；热键事件由系统层
  回调入队并主动唤醒主循环，窗口隐藏后依然唤得回来。
- 自动隐匿：指针离开窗口超过设定毫秒数后自动隐藏，默认 4 秒，可在配置中调节。
- 四种伪装形态：纯正文、`//` 行注释、`/* */` 块注释、带时间戳的编译日志流。
- TXT 阅读：UTF-8 / GB18030 / UTF-16 编码自动识别，正则分章与章节导航。
- 阅读进度记忆：按书保存章号与滚动偏移，退出或重启后接着读。
- 外观可调：字号、行距、前景色、底色与不透明度均写入配置文件。
- 开书方式：命令行参数指定 `.txt`、拖拽文件进窗口，或放入 `books/` 目录后在面板中切换。
- 绿色免安装：配置写在可执行文件同目录的 `moyu_config.json`，release 构建不带控制台窗口。

### Known limitations

- EPUB 解析尚未实现，`src/source/mod.rs` 已预留分支并给出明确提示。
- 任务栏隐身仅在 Windows 生效；Linux / macOS 的隐身效果受系统透明合成器影响。
- 托盘图标与开机自启尚未实现。

[Unreleased]: https://github.com/cuiweihua12/novel-moyu/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/cuiweihua12/novel-moyu/releases/tag/v0.1.0
