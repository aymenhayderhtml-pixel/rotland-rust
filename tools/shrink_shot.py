#!/usr/bin/env python3
"""shrink_shot: make screenshots small enough to look at in one go.

  python3 -I tools/shrink_shot.py in.png out.png [maxw]       # one shot (default max width 960)
  python3 -I tools/shrink_shot.py --sheet a.png b.png ... -o sheet.png [--maxw 960]

Downscales to the max width with Pillow (never upscales). The output format
follows the output name: .png stays PNG, .jpg/.jpeg becomes JPEG. --sheet puts
up to 6 shrunk shots in one grid picture.
"""

import sys

try:
    from PIL import Image
except ImportError:
    sys.exit("shrink_shot: Pillow is missing (python3 -m pip install pillow)")

DEFAULT_MAXW = 960
try:
    RESAMPLE = Image.Resampling.LANCZOS
except AttributeError:  # older Pillow
    RESAMPLE = Image.LANCZOS

USAGE = (
    "usage: tools/shrink_shot.py in.png out.png [maxw]\n"
    "       tools/shrink_shot.py --sheet a.png b.png ... -o sheet.png [--maxw 960]"
)


def load(path):
    try:
        image = Image.open(path)
        image.load()
        return image
    except Exception as exc:  # noqa: BLE001 - one clear line for any read error
        sys.exit(f"shrink_shot: cannot read {path}: {exc}")


def shrink(image, maxw):
    if image.width <= maxw:
        return image
    height = max(1, round(image.height * maxw / image.width))
    return image.resize((maxw, height), RESAMPLE)


def save(image, path):
    ext = path.rsplit(".", 1)[-1].lower() if "." in path else ""
    if ext in ("jpg", "jpeg"):
        if image.mode in ("RGBA", "LA", "P"):
            image = image.convert("RGBA")
            background = Image.new("RGB", image.size, (255, 255, 255))
            background.paste(image, mask=image.split()[-1])
            image = background
        else:
            image = image.convert("RGB")
        image.save(path, "JPEG", quality=90)
    elif ext == "png":
        image.save(path, "PNG")
    else:
        sys.exit(f"shrink_shot: use a .png or .jpg output name: {path}")


def make_sheet(paths, out, maxw):
    shots = [shrink(load(path), maxw) for path in paths[:6]]
    count = len(shots)
    cols = 1 if count == 1 else 2 if count <= 4 else 3
    rows = (count + cols - 1) // cols
    cell_w = max(shot.width for shot in shots)
    cell_h = max(shot.height for shot in shots)
    gap = 4
    sheet = Image.new(
        "RGB",
        (cols * cell_w + (cols - 1) * gap, rows * cell_h + (rows - 1) * gap),
        (24, 24, 24),
    )
    for index, shot in enumerate(shots):
        row, col = divmod(index, cols)
        x = col * (cell_w + gap) + (cell_w - shot.width) // 2
        y = row * (cell_h + gap) + (cell_h - shot.height) // 2
        if shot.mode == "RGBA":
            sheet.paste(shot, (x, y), shot)
        else:
            sheet.paste(shot.convert("RGB"), (x, y))
    save(sheet, out)
    print(f"{out}: {sheet.width}x{sheet.height} ({count} shots)")


def main(argv):
    if argv and argv[0] == "--sheet":
        images, out, maxw = [], None, DEFAULT_MAXW
        rest = argv[1:]
        i = 0
        while i < len(rest):
            arg = rest[i]
            if arg in ("-o", "--out"):
                if i + 1 >= len(rest):
                    sys.exit(USAGE)
                out = rest[i + 1]
                i += 2
            elif arg == "--maxw":
                if i + 1 >= len(rest):
                    sys.exit(USAGE)
                maxw = int(rest[i + 1])
                i += 2
            else:
                images.append(arg)
                i += 1
        if not images or not out:
            sys.exit(USAGE)
        if len(images) > 6:
            sys.exit(f"shrink_shot: at most 6 shots in a sheet (got {len(images)})")
        make_sheet(images, out, maxw)
        return 0
    if len(argv) < 2:
        sys.exit(USAGE)
    source, out = argv[0], argv[1]
    maxw = int(argv[2]) if len(argv) > 2 else DEFAULT_MAXW
    image = shrink(load(source), maxw)
    save(image, out)
    print(f"{out}: {image.width}x{image.height}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
