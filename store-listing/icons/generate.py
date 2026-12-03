"""Generate Partner Center listing icons only; never touch runtime/MSIX assets."""
from pathlib import Path
import argparse
from PIL import Image, ImageChops, ImageStat

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SIZES = (300, 150, 71)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    with Image.open(ROOT / "docs/assets/icon.png") as image:
        source = image.convert("RGBA")
    for size in SIZES:
        canvas = Image.new("RGBA", (size, size), (0, 0, 0, 255))
        canvas.alpha_composite(source.resize((size, size), Image.Resampling.LANCZOS))
        expected = canvas.convert("RGB")
        path = HERE / f"store-icon-{size}.png"
        if size == 300:
            approved = ROOT / "docs/assets/store-icon.png"
            if not args.check:
                path.write_bytes(approved.read_bytes())
            assert path.read_bytes() == approved.read_bytes()
        elif not args.check:
            expected.save(path, optimize=True)
        with Image.open(path) as actual:
            assert actual.format == "PNG" and actual.mode == "RGB"
            assert actual.size == (size, size)
            assert all(actual.getpixel(p) == (0, 0, 0) for p in
                       [(0, 0), (0, size-1), (size-1, 0), (size-1, size-1)])
            difference = ImageChops.difference(actual, expected)
            if size == 300:
                # Existing canonical Store PNG is preserved byte-for-byte.
                assert max(ImageStat.Stat(difference).mean) <= 3
            else:
                assert difference.getbbox() is None
        assert path.stat().st_size < 5_000_000
        print(f"PASS {path.name}: {size}x{size}, opaque RGB, {path.stat().st_size} bytes")

if __name__ == "__main__":
    main()
