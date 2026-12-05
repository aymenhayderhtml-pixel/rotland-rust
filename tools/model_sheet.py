#!/usr/bin/env python3
"""Packs the model pictures from tools/blender/model_sheet.py into sheets (R72).

Usage: python3 -I tools/model_sheet.py <group folder with *.json + *.png> <out_dir> <group name>
Each row is one model: its name, triangle count, height in metres, then the 4 angles.
A sheet holds up to ROWS_PER_SHEET models; long groups get <group>_1.jpg, <group>_2.jpg, ...
"""
import glob
import json
import os
import sys

from PIL import Image, ImageDraw

ROWS_PER_SHEET = 12
ANGLES = ["front", "right", "back", "left"]
CELL = 192  # each angle is shown at this size
LABEL_W = 260
PAD = 6
BG = (245, 245, 245)


def load_rows(group_dir):
    rows = []
    for json_path in sorted(glob.glob(os.path.join(group_dir, "*.json"))):
        with open(json_path, encoding="utf-8") as f:
            info = json.load(f)
        name = info["name"]
        pics = [os.path.join(group_dir, f"{name}_{a}.png") for a in ANGLES]
        if all(os.path.exists(p) for p in pics):
            rows.append((info, pics))
    return rows


def draw_row(sheet, draw, y, info, pics):
    label = info["name"]
    tris = info.get("triangles", 0)
    height = info.get("height_m", 0.0)
    draw.text((PAD, y + PAD), label[:40], fill=(0, 0, 0))
    draw.text((PAD, y + PAD + 16), f"{tris} triangles", fill=(40, 40, 40))
    draw.text((PAD, y + PAD + 32), f"height {height:.2f} m", fill=(40, 40, 40))
    x = LABEL_W
    for angle, pic in zip(ANGLES, pics):
        im = Image.open(pic).convert("RGB").resize((CELL, CELL))
        sheet.paste(im, (x, y))
        draw.text((x + 4, y + 4), angle, fill=(255, 255, 255))
        x += CELL + PAD


def write_sheets(group_dir, out_dir, group):
    rows = load_rows(group_dir)
    if not rows:
        return 0
    os.makedirs(out_dir, exist_ok=True)
    row_h = CELL + PAD
    pages = 0
    for start in range(0, len(rows), ROWS_PER_SHEET):
        chunk = rows[start : start + ROWS_PER_SHEET]
        width = LABEL_W + len(ANGLES) * (CELL + PAD)
        sheet = Image.new("RGB", (width, len(chunk) * row_h + PAD), BG)
        draw = ImageDraw.Draw(sheet)
        for i, (info, pics) in enumerate(chunk):
            draw_row(sheet, draw, PAD + i * row_h, info, pics)
        pages += 1
        name = f"{group}.jpg" if len(rows) <= ROWS_PER_SHEET else f"{group}_{pages}.jpg"
        sheet.save(os.path.join(out_dir, name), quality=85)
    return pages


def main():
    if len(sys.argv) != 4:
        print("usage: model_sheet.py <group_dir> <out_dir> <group>", file=sys.stderr)
        return 2
    pages = write_sheets(sys.argv[1], sys.argv[2], sys.argv[3])
    print(f"{sys.argv[3]}: {pages} sheet(s)")
    return 0 if pages else 1


if __name__ == "__main__":
    sys.exit(main())
