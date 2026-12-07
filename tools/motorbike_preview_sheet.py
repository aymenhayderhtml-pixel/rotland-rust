#!/usr/bin/env python3
"""Turns the motorbike preview renders into small JPGs, a paint-job sheet and a
comparison picture next to the owner's reference.

Run after tools/blender/vehicles/build_motorbike.py:
    python3 tools/motorbike_preview_sheet.py
Writes docs/screenshots/r98/: one <livery>.jpg per paint job, <livery>_side.jpg,
motorbike_wreck.jpg, paint_jobs.jpg and compare.jpg.
"""
import os

from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PREVIEWS = os.path.join(ROOT, "assets", "models", "_previews")
OUT = os.path.join(ROOT, "docs", "screenshots", "r98")
REFERENCE = os.path.join(ROOT, "docs", "reference", "motorbike.jpg")

LIVERIES = ["black_gold", "rust_camo", "hazard", "zombie_hunter", "white_race", "blood_red"]
TILE = 800
LABEL = 28


def small(name, out_name):
    src = os.path.join(PREVIEWS, name + ".png")
    if not os.path.exists(src):
        print("missing:", src)
        return None
    img = Image.open(src).convert("RGB")
    if img.size != (TILE, TILE):
        img = img.resize((TILE, TILE), Image.LANCZOS)
    path = os.path.join(OUT, out_name + ".jpg")
    img.save(path, quality=86)
    return img


def _grid(tiles, cols, tile_w, label, path):
    rows = (len(tiles) + cols - 1) // cols
    row_h = max(img.height for _, img in tiles) + LABEL
    sheet = Image.new("RGB", (cols * tile_w, rows * row_h), (235, 235, 235))
    draw = ImageDraw.Draw(sheet)
    for n, (name, img) in enumerate(tiles):
        x = (n % cols) * tile_w
        y = (n // cols) * row_h
        sheet.paste(img, (x, y))
        draw.text((x + 6, y + img.height + 3), name, fill=(20, 20, 20))
    sheet.save(path, quality=88)
    print("wrote", path)


def main():
    os.makedirs(OUT, exist_ok=True)
    tiles = []
    views = {}
    for livery in LIVERIES:
        img = small("motorbike_" + livery, livery)
        side = small("motorbike_" + livery + "_side", livery + "_side")
        views[livery] = (img, side)
        if img:
            tiles.append((livery.replace("_", " ").title(), img))
    small("motorbike_wreck", "motorbike_wreck")
    _grid(tiles, 3, TILE, "livery", os.path.join(OUT, "paint_jobs.jpg"))

    # Comparison: the owner's reference next to my 3/4 and side views
    ref = Image.open(REFERENCE).convert("RGB")
    ref = ref.resize((TILE, round(ref.height * TILE / ref.width)), Image.LANCZOS)
    front, side = views["black_gold"]
    compare_tiles = [("Owner reference", ref), ("Mine 3/4", front), ("Mine side", side)]
    row_h = max(img.height for _, img in compare_tiles) + LABEL
    sheet = Image.new("RGB", (3 * TILE, row_h), (235, 235, 235))
    draw = ImageDraw.Draw(sheet)
    for n, (name, img) in enumerate(compare_tiles):
        x = n * TILE
        sheet.paste(img, (x, 0))
        draw.text((x + 6, img.height + 3), name, fill=(20, 20, 20))
    path = os.path.join(OUT, "compare.jpg")
    sheet.save(path, quality=88)
    print("wrote", path)


if __name__ == "__main__":
    main()
