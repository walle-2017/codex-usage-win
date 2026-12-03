# Changelog

## v1.0.2

### Fixed

- Fixed clipped lower borders on RGBA color-channel inputs in Settings across display DPI and scaling configurations.
- Recreated the shared Settings UI font on DPI changes and kept native edit controls inside their rounded frames.

### Improved

- Reduced Settings window stutter when dragging across monitor boundaries by coalescing nested size/layout work, batching repaint requests, and deferring nonessential cache warmup until the drag ends.
- Consolidated application branding icons under `assets/app-icons/`, with separate source, runtime, and Microsoft Store listing subdirectories.
- Added opaque RGB Store listing images in 300, 150, and 71 px sizes; retained existing approved icon content and the MSIX Search compatibility treatment.
- Unified icon generation and verification, including checks for obsolete asset paths.

### Validation

- The previous implementation passed real-machine RGBA border checks and all seven cross-monitor drag regression checks, including Preset and JSON pages.
- Application settings, package identity and GitHub/Store update channels are unchanged.

## v1.0.1

### Fixed

- Fixed blurry Start menu search result icons after installing the Microsoft Store MSIX package, including repeated searches and after restarting Windows.
- Fixed the unwanted blue background on the taskbar icon in MSIX installations.
- Unified the application executable, packaged icon resources and Microsoft Store listing artwork using the canonical icon.

### Improved

- Added high-DPI scale and target-size MSIX assets with a unified package resource index.
- Applied a targeted Windows Search compatibility workaround to the 40 px unplated and three 80 px icon resources; preserved the decoded pixels of all other packaged icons.
- Added automated validation of icon artwork, resource sizes, transparency, hashes and the extracted MSIX package.

### Validation

- The production package identity passed repeated search, taskbar, title bar, notification area, reboot and 100%, 125% and 150% display scaling checks.
- Package identity, settings behavior and GitHub/Store update channels remain unchanged.

## 简体中文

### v1.0.2

- 修复不同显示器 DPI 和缩放比例下，设置页面 RGBA 颜色通道输入框下边框截断的问题。
- 跨屏切换时更新设置界面字体，限制原生输入控件的可见区域，保持圆角边框完整。
- 合并重复布局和绘制请求，拖动结束后再进行非必要缓存预热，减轻设置窗口跨越屏幕边界时的卡顿。
- 将应用标准图标、运行时图标和 Microsoft Store 发布图标统一归档至 `assets/app-icons/`，提供 300×300、150×150、71×71 不透明 RGB 商店图标。
- 统一图标生成和校验流程，保留已验收的图片内容及 MSIX 搜索图标兼容性处理。
- 本轮功能代码已通过 RGBA 边框及七项跨屏拖动实机回归测试，覆盖预设和 JSON 页面；保持设置、包标识和更新渠道不变。

### v1.0.1

- 修复 MSIX 安装后开始菜单搜索大图标在重复搜索时变模糊的问题。
- 修复 MSIX 任务栏图标异常蓝色背景，统一应用及商店图标。
- 优化高 DPI 图标资源、统一资源索引，并增加 MSIX 图标自动化校验。
- 正式包已通过连续搜索、任务栏、标题栏、托盘、重启及 100%、125%、150% 缩放测试。
- 保持包标识、设置行为和更新渠道不变。
