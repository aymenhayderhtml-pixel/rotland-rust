#!/usr/bin/env python3
"""Pack many game screenshots into ONE small contact sheet (cheap for an AI to look at).

Usage:
  tools/pic_sheet.py OUT.jpg PIC [PIC ...]        # PICs may be files or folders (*.png inside)
  tools/pic_sheet.py OUT.jpg /tmp/r46 --cols 3 --width 480

Each picture is shrunk to --width (default 640) wide, laid out in --cols columns (default 2),
with its file name written in the corner. Look at OUT.jpg instead of each picture.
"""
import argparse
import glob
import os
import sys

from PIL import Image, ImageDraw


def collect(paths):
    out = []
    for p in paths:
        if os.path.isdir(p):
            out += sorted(glob.glob(os.path.join(p, "*.png")))
        elif os.path.exists(p):
            out.append(p)
        else:
            print(f"skip (missing): {p}", file=sys.stderr)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("pics", nargs="+")
    ap.add_argument("--cols", type=int, default=2)
    ap.add_argument("--width", type=int, default=640)
    a = ap.parse_args()

    files = collect(a.pics)
    if not files:
        sys.exit("no pictures found")
    thumbs = []
    for f in files:
        im = Image.open(f).convert("RGB")
        h = round(im.height * a.width / im.width)
        im = im.resize((a.width, h))
        ImageDraw.Draw(im).text((6, 6), os.path.basename(f), fill=(255, 255, 0))
        thumbs.append(im)
    cell_h = max(t.height for t in thumbs)
    rows = (len(thumbs) + a.cols - 1) // a.cols
    sheet = Image.new("RGB", (a.width * a.cols, cell_h * rows), "black")
    for i, t in enumerate(thumbs):
        sheet.paste(t, ((i % a.cols) * a.width, (i // a.cols) * cell_h))
    sheet.save(a.out, quality=82)
    print(f"{a.out}: {len(thumbs)} pictures, {sheet.width}x{sheet.height}")


if __name__ == "__main__":
    main()
