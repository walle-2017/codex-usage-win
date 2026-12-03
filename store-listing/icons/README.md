# Microsoft Store listing icons / 商店发布图标

These files are for manual upload to Partner Center **Store listings → Microsoft Store display images** only, not for MSIX packaging, Windows Search, taskbar or runtime icons.

| File | Partner Center slot |
| --- | --- |
| `store-icon-300.png` | 1:1 app tile icon, 300 × 300 |
| `store-icon-150.png` | 1:1, 150 × 150 |
| `store-icon-71.png` | 1:1, 71 × 71 |

All three are opaque RGB PNGs, with full-bleed black backgrounds and no transparent rounded corners or additional padding. The original white artwork and proportions are preserved. The 300 px image follows the existing corrected `docs/assets/store-icon.png` design. This avoids an extra transparent margin inside the Store's own icon container; the actual Store presentation depends on the client and must be checked after submission.

## 上传说明

在 Partner Center 的 Microsoft Store 显示图像区域，删除旧的透明圆角版 300×300 图标，分别上传对应尺寸的三个 PNG。不要上传 `docs/assets/icon.png` 或 MSIX 内部的 Logo 资源替代它们。若商店页面提供仅使用上传图像的选项，可按实际需要启用。

生成和校验：

```sh
python -m pip install Pillow==11.3.0
python store-listing/icons/generate.py
python store-listing/icons/generate.py --check
```

Reference: https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/screenshots-and-images
