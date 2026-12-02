# Changelog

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

### v1.0.1

- 修复 MSIX 安装后开始菜单搜索大图标在重复搜索时变模糊的问题。
- 修复 MSIX 任务栏图标异常蓝色背景，统一应用及商店图标。
- 优化高 DPI 图标资源、统一资源索引，并增加 MSIX 图标自动化校验。
- 正式包已通过连续搜索、任务栏、标题栏、托盘、重启及 100%、125%、150% 缩放测试。
- 保持包标识、设置行为和更新渠道不变。
