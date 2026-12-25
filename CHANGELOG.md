# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **默认 README 改为中文**：`README.md` 现为中文文档，仓库首页默认展示中文说明；英文版
  移至 `README.en.md`，原先与中文重复的 `README.zh-CN.md` 已移除，两份文档顶部保留
  中英文互切链接。CI 与 Release 的打包文件名同步更新。

## [0.4.0] - 2026-12-25

### Added

- 阅读位置改为**语义化保存**：除章号外，同时按可滚动高度存「章内百分比」（`scroll_frac`），
  换字号 / 行距 / 伪装形态后落点不再漂移；老配置里只有像素位置时，会沿旧路径恢复一次，
  升级不丢进度。
- **运行中节流自动保存**：阅读位置或设置一变就打标记，最多隔 3 秒落一次盘。
  直接关机、断电或强制结束进程，丢的只是最后几秒，而不再是「上次正常退出」那一下。
- **配置原子写 + 备份**：先写 `hushread_config.json.tmp` 并 fsync，再把上一份完好配置留成
  `hushread_config.json.bak`，最后同目录 `rename` 覆盖主文件；主文件读坏时自动回滚到备份。
- **前景配色自动匹配**：启动与每次热键唤出窗口时，采样当前前景窗口的主色调，把窗口底色
  换成同一色系，并按底色明暗自动推导可读的正文色与分隔色，让它看起来就是屏幕上那片界面
  的一部分。设置面板可开关，也可点「立即匹配一次」。

### Changed

- **渲染后端由 wgpu 换成 glow(OpenGL)**：eframe 0.36 默认启用的是 wgpu，会连带拉起
  Vulkan / DX12 及其驱动、管线缓存与命令池，而这个桌面小工具用不上那一层。换掉之后
  Windows 发行包从约 13.3 MB 降到约 10.4 MB，常驻内存与启动开销同步下降。
- **整本书只留一份正文**：章节不再各自持有一份字符串，改为在全书文本上记「起止区间」，
  正文按区间切片取用；UTF-8 解码直接复用读到的缓冲区，共享包装也不再复制整本内容。
  实测一本 24 MB 的小说，内存增量从文件大小的约 1.7 倍降到约 1.0 倍。
- **字体图集不再留 CPU 副本**：开启 egui 的 `reduce_texture_memory`，
  纹理上传 GPU 后释放 CPU 侧的那一份。
- 吸管取色 / 手填色值 / 色块 / 跟随主题统一走「用户选色」路径：一旦自己选过底色，
  自动匹配就自动停用，不会在下次唤出时把选择覆盖掉。
- 打开同一本书不再强制回到章首，而是沿用配置里记下的阅读位置。

### Fixed

- 修复重新打开同一本书、拖拽换书时阅读位置被强制归零的问题。
- 修复启动时只恢复章号、章内位置从未应用到滚动区域的问题。
- 修复直接覆写配置文件时，写盘瞬间断电会留下半截 JSON、导致下次启动进度清零的问题。

## [0.3.0] - 2026-12-23

### Added

- 项目更名：`novel-moyu` → `hushread`；配置文件名改为 `hushread_config.json`，
  仍可回读旧的 `moyu_config.json`，老用户不丢进度。
- `WASD` 快捷键：`W`/`S` 滚动正文，`A`/`D` 切换章节，与方向键、`PageUp`/`PageDown` 等效。
- 章节跳转：侧栏「设置」里可按章号跳转，或按章节名关键词搜索跳转。
- 章节匹配规则可配置：内置默认规则匹配「第X章 章节名」独占一行的写法
  （如「第一百六十一章 江湖轰动！阎王聚会？（二合一！）」），另提供第X节 / 第X回、
  `Chapter N`、数字编号、【标题】等预设，也可手写正则；非法正则会被拒绝且不影响原规则。
- 正文底色自定义：可手填 `#rrggbb` 色值，或用内置吸管直接吸取屏幕上任意位置的颜色
  （Windows 用 GDI 取像素，Linux 走 X11，Wayland 下回退为手填）。

### Changed

- 侧栏由「目录 / 书架」两页扩展为「目录 / 书架 / 设置」三页。
- 输入框聚焦时不再响应 `W`/`A`/`S`/`D` 与 `Tab`，避免在设置里打字时误翻页。
- 状态栏提示更新为 `W/S`、`A/D` 双键位说明。

### Fixed

- 修复 `Pal::resolve`、默认章节正则常量与设置面板动作函数缺失导致整份代码无法编译的问题。
- 修复 `Settings` 默认值缺少 `custom_bg`、`chapter_regex` 字段导致初始化失败的问题。
- 修复 Windows 吸管取色的类型错误：`GetPixel` 返回 `COLORREF`，不能直接与 `u32` 的
  `CLR_INVALID` 比较；该代码只在 Windows 目标下编译，Linux 本地构建与 Clippy 均无法发现。

## [0.2.0] - 2026-12-23

### Added

- 窗口拖动与缩放：顶栏空白处按住即可移动窗口，右下角按住可改大小，位置与尺寸写回配置。
- 章节目录面板：`Tab` / `Ctrl+L` 呼出，点击任意一章直接跳转；左侧可在「目录 / 书架」
  之间切换，并从 `books/` 目录挑书。
- 界面重做：圆角悬浮卡片、极简顶栏、底部状态栏（进度条 + 章节进度 + 快捷键提示）。
- 自绘图标：箭头、目录、拖动把手、关闭全部用 `egui::Painter` 画线，不再依赖符号字体。
- 三套配色主题：深色 / 浅色 / 护眼，`Ctrl+T` 或顶栏「色」循环切换。
- 沉浸模式 `F6`：隐藏顶栏与状态栏只留正文，鼠标移到窗口顶部临时唤出工具栏。

### Changed

- 键盘操作重排：`←` `→` 换章、`↑` `↓` 滚动、`Home` 回到本章开头、
  `Ctrl+=` / `Ctrl+-` 调整字号。
- 新增备选老板键 `` Alt+` ``，与 `Ctrl+Alt+H` 同时可用。
- 配色改由主题统一驱动，配置项不再单独保存前景色与底色。

### Fixed

- 修复无边框窗口无法移动的问题。
- 修复状态栏提示里的箭头字符渲染成方块的问题。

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
- 绿色免安装：配置写在可执行文件同目录的 `hushread_config.json`，release 构建不带控制台窗口。

### Known limitations

- EPUB 解析尚未实现，`src/source/mod.rs` 已预留分支并给出明确提示。
- 任务栏隐身仅在 Windows 生效；Linux / macOS 的隐身效果受系统透明合成器影响。
- 托盘图标与开机自启尚未实现。

[Unreleased]: https://github.com/cuiweihua12/hushread/compare/v0.4.0...HEAD
[0.4.0]: https://github.com/cuiweihua12/hushread/releases/tag/v0.4.0
[0.3.0]: https://github.com/cuiweihua12/hushread/releases/tag/v0.3.0
[0.2.0]: https://github.com/cuiweihua12/hushread/releases/tag/v0.2.0
[0.1.0]: https://github.com/cuiweihua12/hushread/releases/tag/v0.1.0
