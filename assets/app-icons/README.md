# Application icons / 应用图标

All application branding artwork is organized here. Settings UI SVGs remain in `assets/settings-icons/`.

| Directory | Purpose |
| --- | --- |
| `source/` | Canonical 256 × 256 transparent PNG; documentation and MSIX generation source |
| `runtime/` | Runtime 256 × 256 PNG and multi-size Windows ICO embedded by build.rs |
| `store/` | Opaque RGB PNGs for manual Partner Center listing uploads only |

## Store listing / 商店发布

| File | Partner Center slot |
| --- | --- |
| `store/store-icon-300.png` | 1:1 app tile icon, 300 × 300 |
| `store/store-icon-150.png` | 1:1, 150 × 150 |
| `store/store-icon-71.png` | 1:1, 71 × 71 |

These listing PNGs use full-bleed black backgrounds without transparent rounded corners or added padding. Upload them to Microsoft Store display images. Do not use the transparent source icon instead. The client controls its external frame; verify presentation after submission.

## Generation and validation

One generator handles runtime and listing icons. Run from the repository root:

```sh
python -m pip install Pillow==11.3.0
python scripts/generate_icons.py --check
# Regenerate all derived icons only when the canonical artwork changes:
python scripts/generate_icons.py
# Generate or verify Store listing images only:
python scripts/generate_icons.py --store-only
python scripts/generate_icons.py --store-only --check
```

The existing 300px listing PNG is migrated byte-for-byte. Re-generation may change encoded bytes or small resampling details; use --check for routine verification. MSIX assets are generated under target/msix/stage/Assets at build time. The tested Bold40/opaque-80 compatibility transformations are unchanged. Do not use listing PNGs as MSIX runtime resources.
