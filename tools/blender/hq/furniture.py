"""Furniture kit (V10 W6 B7): 25 placeable home pieces, one .glb each.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/furniture.py
Exports to assets/models/furniture/<part id>.glb (furn_bed.glb, ...) with previews in
assets/models/_previews. Each piece is 200-3000 triangles, metres, +Y forward, +Z up,
origin bottom-centre (the piece sits on one 2 m build cell).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "furniture")
SHOTS = kit.PREVIEW_DIR
PI = math.pi

C = {
    "wood": "#6b4a2e", "wood_light": "#8a6440", "wood_dark": "#4a3320", "pine": "#a07a4e",
    "cloth": "#7d6f58", "cloth_red": "#8c3b35", "cloth_blue": "#3e5a73", "cloth_green": "#4f6b4a",
    "cloth_cream": "#c9bda0", "steel": "#6d7074", "steel_dark": "#34363a", "rivet": "#a3a6aa",
    "glass": "#9fc9c9", "plant": "#4f7a3a", "leaf": "#5f8f45", "clay": "#8a4f32",
    "paper": "#d9cba8", "brass": "#c9a227", "copper": "#b87333", "black": "#1d1c1b",
    "white": "#d8d6cf", "rope": "#9c8452", "bulb": "#f2d27a", "shade": "#d9c9a0",
    "book_a": "#7a2e2e", "book_b": "#2e4a6b", "book_c": "#5e6b2e", "book_d": "#8a6a2a",
    "tile": "#b9b4a8", "water": "#3b6a86",
}
BOOKS = ["book_a", "book_b", "book_c", "book_d"]


def bx(P, name, size, loc, color, bev=0.01):
    P.append(kit.box(name, size, loc=loc, color=C.get(color, color), bev=bev, tone=0.06))


def cy(P, name, r, depth, loc, color, segs=12, r2=None, rot=(0, 0, 0)):
    P.append(kit.cyl(name, r, depth, loc=loc, rot=rot, color=C.get(color, color), segs=segs, r2=r2, tone=0.05))


def legs4(P, prefix, x, y, h, size=0.05, color="wood_dark"):
    for i, (sx, sy) in enumerate([(-1, -1), (1, -1), (1, 1), (-1, 1)]):
        bx(P, f"{prefix}_leg{i}", (size, size, h), (sx * x, sy * y, h / 2), color, bev=0.004)


# ------------------------------------------------------------------ sleep
def bed():
    P = []
    bx(P, "frame", (1.0, 2.0, 0.3), (0, 0, 0.15), "wood")
    bx(P, "mattress", (0.9, 1.9, 0.18), (0, 0.03, 0.39), "cloth_cream", bev=0.04)
    bx(P, "blanket", (0.94, 1.1, 0.04), (0, -0.35, 0.49), "cloth_red", bev=0.01)
    bx(P, "pillow", (0.55, 0.3, 0.1), (0, -0.75, 0.53), "white", bev=0.04)
    bx(P, "headboard", (1.0, 0.06, 0.75), (0, -0.97, 0.375), "wood")
    bx(P, "footboard", (1.0, 0.05, 0.35), (0, 0.97, 0.175), "wood")
    return P


def bunk():
    P = []
    for i, (sx, sy) in enumerate([(-1, -1), (1, -1), (1, 1), (-1, 1)]):
        bx(P, f"post{i}", (0.07, 0.07, 1.75), (sx * 0.45, sy * 0.95, 0.875), "pine")
    for k, z in enumerate([0.2, 1.05]):
        bx(P, f"deck{k}", (0.95, 1.9, 0.08), (0, 0, z), "pine")
        bx(P, f"mat{k}", (0.85, 1.8, 0.12), (0, 0, z + 0.1), "cloth_blue", bev=0.03)
        bx(P, f"rail{k}", (0.95, 0.04, 0.18), (0, 0.93, z + 0.13), "pine")
    bx(P, "ladder_a", (0.05, 0.05, 1.9), (0.55, -0.85, 0.95), "pine")
    bx(P, "ladder_b", (0.05, 0.05, 1.9), (0.7, -0.85, 0.95), "pine")
    for k in range(6):
        bx(P, f"rung{k}", (0.2, 0.04, 0.04), (0.62, -0.85, 0.2 + k * 0.3), "pine")
    return P


# ------------------------------------------------------------------ tables and seats
def table():
    P = []
    bx(P, "top", (1.2, 0.8, 0.05), (0, 0, 0.775), "wood_light")
    legs4(P, "t", 0.52, 0.32, 0.75)
    return P


def desk():
    P = []
    bx(P, "top", (1.4, 0.7, 0.05), (0, 0, 0.75), "wood_light")
    bx(P, "panel_l", (0.05, 0.6, 0.7), (-0.6, 0, 0.35), "wood")
    bx(P, "panel_r", (0.05, 0.6, 0.7), (0.6, 0, 0.35), "wood")
    bx(P, "drawer", (0.5, 0.6, 0.25), (0.35, 0, 0.55), "wood")
    bx(P, "drawer_pull", (0.2, 0.03, 0.03), (0.35, -0.32, 0.55), "brass", bev=0.004)
    bx(P, "lamp_base", (0.12, 0.12, 0.02), (-0.45, -0.2, 0.8), "steel_dark", bev=0.004)
    return P


def workbench_deco():
    P = []
    bx(P, "top", (1.6, 0.8, 0.06), (0, 0, 0.95), "wood_dark")
    bx(P, "front_rail", (1.6, 0.06, 0.12), (0, -0.37, 0.85), "wood")
    for i, (sx, sy) in enumerate([(-1, -1), (1, -1), (1, 1), (-1, 1)]):
        bx(P, f"leg{i}", (0.07, 0.07, 0.92), (sx * 0.72, sy * 0.33, 0.46), "wood_dark", bev=0.004)
    bx(P, "toolbox", (0.5, 0.3, 0.2), (0.35, 0.05, 1.08), "steel")
    bx(P, "toolbox_lid", (0.52, 0.32, 0.03), (0.35, 0.05, 1.2), "steel_dark", bev=0.004)
    cy(P, "vice", 0.05, 0.3, (-0.5, 0.05, 1.05), "steel_dark", rot=(0, PI / 2, 0))
    bx(P, "vice_jaw", (0.05, 0.25, 0.2), (-0.62, 0.05, 1.02), "steel", bev=0.004)
    return P


def chair():
    P = []
    bx(P, "seat", (0.45, 0.45, 0.05), (0, 0, 0.45), "wood_light")
    legs4(P, "c", 0.19, 0.19, 0.45, size=0.04)
    bx(P, "back", (0.45, 0.04, 0.45), (0, -0.21, 0.725), "wood_light")
    bx(P, "back_top", (0.45, 0.06, 0.06), (0, -0.21, 0.97), "wood", bev=0.01)
    return P


def bench():
    P = []
    bx(P, "seat", (1.5, 0.4, 0.06), (0, 0, 0.47), "pine")
    bx(P, "leg_l", (0.06, 0.4, 0.44), (-0.6, 0, 0.22), "wood_dark")
    bx(P, "leg_r", (0.06, 0.4, 0.44), (0.6, 0, 0.22), "wood_dark")
    return P


def sofa():
    P = []
    bx(P, "base", (1.8, 0.8, 0.3), (0, 0, 0.15), "cloth_blue", bev=0.05)
    bx(P, "back", (1.8, 0.2, 0.4), (0, -0.3, 0.5), "cloth_blue", bev=0.05)
    for i, sx in enumerate([-0.85, 0.85]):
        bx(P, f"arm{i}", (0.16, 0.8, 0.45), (sx, 0, 0.3), "cloth_blue", bev=0.05)
    for i, sx in enumerate([-0.45, 0.45]):
        bx(P, f"cushion{i}", (0.8, 0.6, 0.12), (sx, 0.08, 0.36), "cloth", bev=0.04)
    for i, sx in enumerate([-0.8, 0.8]):
        bx(P, f"foot{i}", (0.06, 0.06, 0.06), (sx, -0.3, 0.03), "wood_dark", bev=0.003)
    return P


def couch():
    P = []
    bx(P, "base", (2.2, 0.9, 0.3), (0, 0, 0.15), "cloth_green", bev=0.05)
    bx(P, "back", (2.2, 0.2, 0.45), (0, -0.35, 0.525), "cloth_green", bev=0.05)
    bx(P, "arm_l", (0.16, 0.9, 0.5), (-1.02, 0, 0.3), "cloth_green", bev=0.05)
    bx(P, "arm_r", (0.16, 0.9, 0.5), (1.02, 0, 0.3), "cloth_green", bev=0.05)
    bx(P, "cushion", (1.7, 0.65, 0.12), (0.15, 0.12, 0.36), "cloth_cream", bev=0.04)
    bx(P, "pillow", (0.4, 0.14, 0.4), (-0.65, -0.12, 0.53), "cloth_red", bev=0.05)
    return P


def armchair():
    P = []
    bx(P, "base", (0.9, 0.9, 0.35), (0, 0, 0.175), "cloth_red", bev=0.05)
    bx(P, "back", (0.9, 0.2, 0.5), (0, -0.35, 0.6), "cloth_red", bev=0.05)
    for i, sx in enumerate([-0.375, 0.375]):
        bx(P, f"arm{i}", (0.15, 0.9, 0.4), (sx * 1.0, 0, 0.3), "cloth_red", bev=0.05)
    bx(P, "cushion", (0.65, 0.6, 0.12), (0, 0.08, 0.41), "cloth", bev=0.04)
    return P


# ------------------------------------------------------------------ storage
def shelves():
    P = []
    for i, sx in enumerate([-0.6, 0.6]):
        bx(P, f"side{i}", (0.05, 0.35, 1.9), (sx, 0, 0.95), "wood")
    bx(P, "back", (1.2, 0.02, 1.9), (0, -0.17, 0.95), "wood_dark")
    for k, z in enumerate([0.02, 0.6, 1.2, 1.85]):
        bx(P, f"board{k}", (1.2, 0.35, 0.03), (0, 0, z + 0.015), "pine")
    for k, z in enumerate([0.6, 1.2]):
        for j in range(4):
            bx(P, f"tin{k}_{j}", (0.2, 0.2, 0.22 + 0.04 * (j % 2)), (-0.4 + j * 0.27, 0.02, z + 0.13), "steel" if j % 2 else "copper", bev=0.01)
    return P


def bookcase():
    P = []
    for i, sx in enumerate([-0.45, 0.45]):
        bx(P, f"side{i}", (0.04, 0.35, 1.9), (sx, 0, 0.95), "wood")
    bx(P, "back", (0.9, 0.02, 1.9), (0, -0.17, 0.95), "wood_dark")
    for k, z in enumerate([0.02, 0.5, 0.98, 1.46, 1.88]):
        bx(P, f"shelf{k}", (0.9, 0.35, 0.03), (0, 0, z + 0.015), "wood_light")
        if k < 4:
            for j in range(7):
                h = 0.26 + 0.05 * ((j * 3 + k) % 3)
                bx(P, f"book{k}_{j}", (0.07, 0.22, h), (-0.36 + j * 0.12, 0.0, z + 0.03 + h / 2), BOOKS[(j + k) % 4], bev=0.005)
    return P


def wardrobe():
    P = []
    bx(P, "body", (1.2, 0.6, 2.1), (0, 0, 1.05), "wood_dark", bev=0.015)
    for i, sx in enumerate([-0.29, 0.29]):
        bx(P, f"door{i}", (0.55, 0.03, 1.92), (sx, -0.31, 1.05), "wood", bev=0.01)
        cy(P, f"knob{i}", 0.025, 0.04, (sx + (0.22 if i == 0 else -0.22), -0.34, 1.0), "brass", segs=8, rot=(PI / 2, 0, 0))
    bx(P, "plinth", (1.1, 0.5, 0.1), (0, 0, 0.05), "wood")
    bx(P, "cornice", (1.26, 0.64, 0.08), (0, 0, 2.14), "wood")
    return P


def locker():
    P = []
    bx(P, "body", (0.5, 0.5, 1.9), (0, 0, 0.95), "steel", bev=0.01)
    bx(P, "door_l", (0.23, 0.02, 1.8), (-0.12, -0.26, 0.95), "steel_dark", bev=0.004)
    bx(P, "door_r", (0.23, 0.02, 1.8), (0.12, -0.26, 0.95), "steel_dark", bev=0.004)
    for k in range(6):
        bx(P, f"vent{k}", (0.3, 0.02, 0.02), (0, -0.28, 1.55 + k * 0.05), "black", bev=0.002)
    bx(P, "handle_l", (0.03, 0.03, 0.14), (-0.02, -0.28, 1.0), "rivet", bev=0.003)
    bx(P, "handle_r", (0.03, 0.03, 0.14), (0.02, -0.28, 1.0), "rivet", bev=0.003)
    return P


def filing_cabinet():
    P = []
    bx(P, "body", (0.45, 0.6, 1.3), (0, 0, 0.65), "steel", bev=0.01)
    for k, z in enumerate([0.25, 0.65, 1.05]):
        bx(P, f"drawer{k}", (0.42, 0.02, 0.36), (0, -0.31, z), "steel_dark", bev=0.004)
        bx(P, f"pull{k}", (0.14, 0.03, 0.02), (0, -0.33, z + 0.12), "rivet", bev=0.003)
    return P


def crates():
    P = []
    bx(P, "crate0", (0.8, 0.8, 0.8), (-0.4, -0.2, 0.4), "pine", bev=0.02)
    bx(P, "crate1", (0.8, 0.8, 0.8), (0.45, -0.25, 0.4), "wood_light", bev=0.02)
    bx(P, "crate2", (0.8, 0.8, 0.8), (0.0, 0.5, 0.4), "pine", bev=0.02)
    bx(P, "crate3", (0.7, 0.7, 0.6), (-0.1, -0.1, 1.1), "wood_light", bev=0.02)
    for k, (x, y, z) in enumerate([(-0.4, -0.2, 0.8), (0.45, -0.25, 0.8), (0.0, 0.5, 0.8)]):
        bx(P, f"strap{k}", (0.82, 0.82, 0.03), (x, y, z), "rope", bev=0.004)
    return P


def barrels():
    P = []
    for i, (x, y, c) in enumerate([(-0.35, -0.2, "wood_light"), (0.35, -0.25, "steel"), (0.0, 0.45, "wood_light")]):
        cy(P, f"barrel{i}", 0.3, 1.0, (x, y, 0.5), c, segs=12, r2=0.27)
        for j, z in enumerate([0.2, 0.8]):
            cy(P, f"band{i}_{j}", 0.31, 0.05, (x, y, z), "steel_dark", segs=12)
    return P


def stove():
    P = []
    bx(P, "body", (0.8, 0.7, 0.9), (0, 0, 0.45), "steel_dark", bev=0.02)
    bx(P, "top", (0.82, 0.72, 0.03), (0, 0, 0.915), "steel", bev=0.004)
    for i, (x, y) in enumerate([(-0.2, -0.12), (0.2, -0.12), (-0.2, 0.14), (0.2, 0.14)]):
        cy(P, f"burner{i}", 0.08, 0.02, (x, y, 0.935), "black", segs=10)
    bx(P, "oven_glass", (0.6, 0.02, 0.45), (0, -0.36, 0.45), "black", bev=0.01)
    bx(P, "oven_handle", (0.6, 0.03, 0.03), (0, -0.39, 0.66), "rivet", bev=0.004)
    cy(P, "pipe", 0.06, 0.7, (-0.3, 0.2, 1.3), "steel", segs=10)
    return P


def sink():
    P = []
    bx(P, "counter", (1.0, 0.6, 0.9), (0, 0, 0.45), "wood_light", bev=0.02)
    bx(P, "basin", (0.5, 0.4, 0.05), (0, 0, 0.92), "steel", bev=0.01)
    bx(P, "basin_wall", (0.5, 0.02, 0.1), (0, 0.19, 0.97), "steel", bev=0.004)
    cy(P, "tap_pipe", 0.025, 0.4, (0, 0.27, 1.12), "steel", segs=8)
    bx(P, "tap_spout", (0.03, 0.16, 0.03), (0, 0.15, 1.3), "steel", bev=0.004)
    return P


def nightstand():
    P = []
    bx(P, "body", (0.5, 0.4, 0.6), (0, 0, 0.3), "wood", bev=0.015)
    bx(P, "drawer_line", (0.46, 0.02, 0.02), (0, -0.21, 0.36), "wood_dark", bev=0.002)
    bx(P, "knob", (0.06, 0.03, 0.03), (0, -0.23, 0.46), "brass", bev=0.004)
    bx(P, "lamp_base", (0.12, 0.12, 0.04), (0.1, 0, 0.62), "brass", bev=0.004)
    cy(P, "lamp_shade", 0.1, 0.14, (0.1, 0, 0.74), "shade", segs=10, r2=0.07)
    return P


def plant_pot():
    P = []
    cy(P, "pot", 0.2, 0.36, (0, 0, 0.18), "clay", segs=12, r2=0.15)
    cy(P, "soil", 0.17, 0.02, (0, 0, 0.36), "black", segs=12)
    cy(P, "stem", 0.03, 0.4, (0, 0, 0.56), "plant", segs=6)
    for i in range(6):
        a = 2 * PI * i / 6
        bx(P, f"leaf{i}", (0.06, 0.28, 0.02), (0.1 * math.cos(a), 0.1 * math.sin(a), 0.72 + 0.04 * (i % 2)),
           "leaf", bev=0.005)
    return P


def curtain():
    P = []
    cy(P, "rod", 0.015, 1.5, (0, 0, 2.15), "steel", segs=6, rot=(0, PI / 2, 0))
    for i, sx in enumerate([-0.42, 0.42]):
        bx(P, f"panel{i}", (0.6, 0.02, 2.1), (sx, 0, 1.2), "cloth_cream", bev=0.005)
        for k in range(3):
            bx(P, f"fold{i}_{k}", (0.03, 0.03, 2.05), (sx - 0.18 + k * 0.18, -0.02, 1.2), "cloth", bev=0.003)
    return P


def mirror():
    P = []
    bx(P, "frame", (0.9, 0.04, 1.4), (0, 0, 1.2), "wood")
    bx(P, "glass", (0.78, 0.02, 1.2), (0, -0.02, 1.2), "glass", bev=0.003)
    bx(P, "shelf", (0.5, 0.12, 0.03), (0, -0.07, 0.62), "wood_light")
    return P


def rug():
    P = []
    bx(P, "mat", (2.0, 1.4, 0.02), (0, 0, 0.01), "cloth_red", bev=0.004)
    bx(P, "border", (1.8, 1.2, 0.025), (0, 0, 0.02), "cloth_cream", bev=0.004)
    bx(P, "inner", (1.4, 0.9, 0.03), (0, 0, 0.03), "cloth_red", bev=0.004)
    bx(P, "stripe", (1.0, 0.06, 0.035), (0, 0, 0.04), "cloth_blue", bev=0.002)
    return P


def lamp():
    P = []
    cy(P, "base", 0.16, 0.04, (0, 0, 0.02), "brass", segs=14)
    cy(P, "pole", 0.02, 1.4, (0, 0, 0.75), "brass", segs=8)
    cy(P, "shade", 0.2, 0.3, (0, 0, 1.45), "shade", segs=14, r2=0.13)
    cy(P, "bulb", 0.05, 0.08, (0, 0, 1.38), "bulb", segs=10)
    return P


# ------------------------------------------------------------------ misc
def run(name, builder, view=(1, -1, 0.5), size=600):
    kit.reset()
    parts = builder()
    obj = kit.join(parts, name)
    kit.apply_mods(obj)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj])
    kit.render(os.path.join(SHOTS, name + ".png"), [obj], view=view, size=size, margin=1.0)
    print(f"FURNITURE {name}: {tris} tris")
    return tris


PIECES = {
    "furn_bed": bed, "furn_bunk": bunk, "furn_table": table, "furn_chair": chair,
    "furn_sofa": sofa, "furn_shelves": shelves, "furn_wardrobe": wardrobe, "furn_rug": rug,
    "furn_lamp": lamp, "furn_stove": stove, "furn_sink": sink, "furn_desk": desk,
    "furn_bookcase": bookcase, "furn_crates": crates, "furn_barrels": barrels,
    "furn_workbench_deco": workbench_deco, "furn_curtain": curtain, "furn_mirror": mirror,
    "furn_plant_pot": plant_pot, "furn_couch": couch, "furn_armchair": armchair,
    "furn_nightstand": nightstand, "furn_filing_cabinet": filing_cabinet, "furn_locker": locker,
    "furn_bench": bench,
}


def main():
    for name, builder in PIECES.items():
        run(name, builder)


if __name__ == "__main__":
    main()
