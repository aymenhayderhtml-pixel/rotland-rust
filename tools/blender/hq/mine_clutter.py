"""Mine clutter (MINE-4B): crate, crates stack, barrel, tool rack, drill rig, rubble, danger sign, table.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/mine_clutter.py
Outputs: assets/models/mine/mine_<name>.glb, previews assets/models/_previews/mine_<name>_front.png (+ _q34).
Origin bottom-centre on the floor, +Y forward (fronts face +Y). Clutter has no colliders.
"""
import math
import os
import random
import sys

import bmesh
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402
import mine_kit as mk  # noqa: E402
import mine_ores as mo  # noqa: E402
import pickaxe  # noqa: E402
from mine_kit import C, PI  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "mine")
SHOTS = kit.PREVIEW_DIR
IRON, IRON_L, RUST = "#3b3936", "#5a554e", "#7a4428"
WOOD, WOOD_D, WOOD_L = "#6b4a2e", "#4a3320", "#8a6440"

# 5x7 glyphs for "DANGER" (D, A, G, R); the others come from mine_kit
GLYPH = {
    "D": ["11110", "10001", "10001", "10001", "10001", "10001", "11110"],
    "A": ["01110", "10001", "10001", "11111", "10001", "10001", "10001"],
    "G": ["01110", "10001", "10000", "10111", "10001", "10001", "01111"],
    "R": ["11110", "10001", "10001", "11110", "10100", "10010", "10001"],
    "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
    "E": mk.FONT["E"], "N": mk.FONT["N"],
}


def letters(text, y, z_mid, px, color):
    """Raised pixel letters centred on x = 0, readable from +Y (mirrored x like mine_kit)."""
    out = []
    total = (len(text) * 6 - 1) * px
    x = -total / 2
    for ch in text:
        for r, row in enumerate(GLYPH[ch]):
            for c, bit in enumerate(row):
                if bit == "1":
                    loc = (-(x + (c + 0.5) * px), y, z_mid + (3 - r) * px)
                    out.append(kit.box("letter", (px * 0.9, 0.02, px * 0.9), loc=loc, color=color, tone=0.03))
        x += 6 * px
    return out


def nails(points, color, r=0.009):
    return [kit.cyl("nail", r, 0.01, loc=p, rot=(PI / 2, 0, 0), color=color, segs=8, tone=0.0) for p in points]


def lathe(name, profile, segs, color, a0, a1, tone=0.06):
    """Strip of a surface of revolution from angle a0 to a1; profile = [(z, radius)] bottom to top."""
    verts, faces = [], []
    for z, r in profile:
        for k in range(2):
            a = a0 + (a1 - a0) * k
            verts.append((r * math.cos(a), r * math.sin(a), z))
    n = len(profile)
    for i in range(n - 1):
        b = 2 * i
        faces.append((b, b + 1, b + 3, b + 2))
    return kit.mesh_obj(name, verts, faces, color, tone=tone)


def ring(name, z, r, color, segs=24, thick=0.012):
    """Flat iron hoop as a closed tube of square-ish section."""
    pts = [Vector((r * math.cos(2 * PI * i / segs), r * math.sin(2 * PI * i / segs), z)) for i in range(segs + 1)]
    return kit.pipe(name, pts, thick, color, segs=6, tone=0.03)


def crate(dx=0.0, dy=0.0, dz=0.0, stencil=True):
    """Plank crate, 0.8 x 0.6 x 0.6 m, metal corners, stencilled ORE on the front (+Y)."""
    P = []
    P.append(kit.box("core", (0.76, 0.56, 0.56), loc=(dx, dy, dz + 0.3), color=WOOD_D, tone=0.06))
    for i in range(4):  # four planks on the front and back, five on the sides
        z = dz + 0.075 + i * 0.14
        for sy in (-1, 1):
            P.append(kit.box("plank", (0.8, 0.03, 0.12), loc=(dx, dy + sy * 0.29, z), color=WOOD,
                             bev=0.005, segs=2, tone=0.09))
            P.append(kit.box("plank_s", (0.03, 0.56, 0.12), loc=(dx + sy * 0.385, dy, z), color=WOOD_L,
                             bev=0.005, segs=2, tone=0.09))
        P += nails([(dx - 0.33 + k * 0.22, dy + 0.305, z + 0.0) for k in range(3)], IRON_L)
    for sx in (-1, 1):  # corner brackets
        for sy in (-1, 1):
            for z in (dz + 0.02, dz + 0.58):
                P.append(kit.box("corner", (0.06, 0.06, 0.06), loc=(dx + sx * 0.38, dy + sy * 0.29, z),
                                 color=IRON, bev=0.006, segs=2, tone=0.03))
    P.append(kit.box("lid_batten", (0.84, 0.05, 0.03), loc=(dx, dy + 0.2, dz + 0.615), color=WOOD_D, tone=0.06))
    P.append(kit.box("lid_batten", (0.84, 0.05, 0.03), loc=(dx, dy - 0.2, dz + 0.615), color=WOOD_D, tone=0.06))
    if stencil:
        P += letters("ORE", dy + 0.315, dz + 0.4, 0.025, C["letter"])
    return P


def crate_model():
    return crate()


def crates_stack():
    return crate(-0.42, 0.0, 0.0) + crate(0.42, 0.04, 0.0, stencil=False) + crate(0.0, -0.02, 0.6, stencil=False)


def barrel():
    P = []
    prof = [(0.0, 0.2), (0.05, 0.24), (0.25, 0.27), (0.5, 0.285), (0.75, 0.27), (0.95, 0.24), (1.0, 0.2)]
    segs = 24
    for i in range(segs):  # one stave strip per segment: shades vary
        a0 = 2 * PI * i / segs
        col = (WOOD, WOOD_L, WOOD_D)[i % 3]
        P.append(lathe(f"stave{i}", [(z, r * 0.995) for z, r in prof], 1, col,
                       a0, a0 + 2 * PI / segs * 0.97, tone=0.1))
    for z, r in ((0.12, 0.25), (0.5, 0.28), (0.88, 0.25)):
        P.append(ring(f"hoop{z}", z, r + 0.03, IRON, segs=24, thick=0.014))
        for k in range(12):
            a = 2 * PI * k / 12
            P.append(kit.cyl("rivet", 0.011, 0.02, loc=((r + 0.035) * math.cos(a), (r + 0.035) * math.sin(a), z),
                             rot=(0, 0, a), color=IRON_L, segs=8, tone=0.0))
    P.append(kit.cyl("bung", 0.035, 0.03, loc=(0, 0.0, 1.0), color=WOOD_D, segs=8, tone=0.0))
    return P


def tool_rack():
    P = []
    for x in (-0.7, 0.7):  # posts and rails
        P.append(kit.box("post", (0.07, 0.07, 1.7), loc=(x, 0, 0.85), color=WOOD_D, bev=0.006, segs=2, tone=0.07))
    for z in (0.4, 1.0, 1.6):
        P.append(kit.box("rail", (1.5, 0.06, 0.06), loc=(0, 0, z), color=WOOD, bev=0.005, segs=2, tone=0.07))
    P.append(kit.box("base", (1.5, 0.6, 0.06), loc=(0, 0, 0.03), color=WOOD_D, tone=0.07))
    for x in (-0.45, -0.15, 0.15, 0.45):  # wooden pegs
        P.append(kit.cyl("peg", 0.018, 0.1, loc=(x, 0.06, 1.3), rot=(PI / 2, 0, 0), color=WOOD_L, segs=10, tone=0.05))
    # shovel (handle + blade) hanging on the left, pickaxe in the middle, hammer on the right
    P.append(kit.cyl("shovel_h", 0.02, 1.1, loc=(-0.45, 0.1, 0.9), color=WOOD_L, segs=10, tone=0.05))
    P.append(kit.box("shovel_b", (0.2, 0.02, 0.26), loc=(-0.45, 0.1, 0.25), color=IRON_L, bev=0.01, segs=2, tone=0.03))
    P.append(kit.box("shovel_neck", (0.1, 0.03, 0.08), loc=(-0.45, 0.1, 0.45), color=IRON, tone=0.03))
    P.append(kit.cyl("hammer_h", 0.022, 0.8, loc=(0.45, 0.1, 0.95), color=WOOD, segs=10, tone=0.05))
    P.append(kit.box("hammer_head", (0.2, 0.09, 0.12), loc=(0.45, 0.1, 1.36), color=IRON_L, bev=0.012, segs=2, tone=0.03))
    for o in pickaxe.build():  # the real pickaxe, stood upright (handle +Y -> +Z), hung in the middle
        o.rotation_euler = (PI / 2, 0, 0)
        o.location = (0.0, 0.1, 0.5)
        P.append(o)
    P.append(kit.cyl("bucket", 0.13, 0.26, loc=(0.9, 0.0, 0.13), color=IRON, segs=20, tone=0.04))
    P.append(kit.cyl("bucket_in", 0.12, 0.26, loc=(0.9, 0.0, 0.14), color="#2b2a28", segs=20, tone=0.0))
    P.append(kit.cyl("bucket_rim", 0.14, 0.02, loc=(0.9, 0.0, 0.26), color=IRON_L, segs=20, tone=0.03))
    return P


def drill():
    """Pneumatic rock drill on a tripod: dense hardware, hoses and gauges (25k-35k triangles)."""
    rnd = random.Random(7)
    P = []
    for k in range(3):  # tripod legs
        a = 2 * PI * k / 3 + 0.4
        foot = Vector((0.6 * math.cos(a), 0.6 * math.sin(a), 0.0))
        P.append(kit.tube(f"leg{k}", foot, Vector((0.0, 0.0, 1.5)), 0.035, IRON, segs=16, tone=0.04))
        P.append(kit.cyl("foot", 0.06, 0.04, loc=foot + Vector((0, 0, 0.02)), color=IRON_L, segs=20, tone=0.03))
    P.append(kit.box("column", (0.14, 0.14, 1.5), loc=(0, 0, 0.75), color=IRON, bev=0.01, segs=2, tone=0.04))
    P.append(kit.box("feed", (0.05, 0.12, 1.45), loc=(0.13, 0, 0.78), color=IRON_L, bev=0.01, segs=2, tone=0.04))
    P.append(kit.box("plate", (0.9, 0.9, 0.05), loc=(0, 0, 0.025), color=IRON_L, bev=0.01, segs=2, tone=0.03))
    body_c = Vector((0, 0.22, 1.25))
    P.append(kit.cyl("motor", 0.16, 0.7, loc=body_c, rot=(PI / 2, 0, 0), color=IRON, segs=28, tone=0.04))
    for i in range(40):  # cooling fins
        y = body_c.y - 0.3 + i * 0.015
        P.append(kit.cyl("fin", 0.18, 0.008, loc=(0, y, body_c.z), rot=(PI / 2, 0, 0), color=IRON_L,
                         segs=28, tone=0.03))
    P.append(kit.cyl("rear_cap", 0.17, 0.04, loc=(0, body_c.y - 0.36, body_c.z), rot=(PI / 2, 0, 0),
                     color=RUST, segs=28, tone=0.04))
    P.append(kit.cyl("nose", 0.07, 0.22, loc=(0, body_c.y + 0.46, body_c.z), rot=(PI / 2, 0, 0), color=IRON,
                     segs=20, tone=0.04))
    P.append(kit.cyl("bit", 0.028, 0.9, loc=(0, body_c.y + 0.95, body_c.z), rot=(PI / 2, 0, 0), color=IRON_L,
                     segs=12, tone=0.03))
    P.append(kit.cyl("chuck", 0.05, 0.1, loc=(0, body_c.y + 0.6, body_c.z), rot=(PI / 2, 0, 0), color=IRON_L,
                     segs=20, tone=0.03))
    for k in range(3):  # hoses: curved tubes from the motor back to the base
        pts = [Vector((0.06 * k - 0.06, -0.12 - 0.02 * k, 1.1 - 0.9 * t)) for t in (0, 0.3, 0.6, 1.0)]
        pts = [Vector((p.x, p.y + 0.4 * math.sin(math.pi * i / 3), p.z)) for i, p in enumerate(pts)]
        P.append(kit.pipe(f"hose{k}", pts, 0.022, "#1d1c1b", segs=12, tone=0.02))
    for i in range(3):  # gauges on the rear cap
        P.append(kit.cyl("gauge", 0.045, 0.02, loc=(0.12 - 0.12 * i, body_c.y - 0.4, body_c.z + 0.12),
                         rot=(PI / 2, 0, 0), color="#e9e2c8", segs=24, tone=0.02))
        P.append(kit.cyl("gauge_rim", 0.052, 0.012, loc=(0.12 - 0.12 * i, body_c.y - 0.4, body_c.z + 0.12),
                         rot=(PI / 2, 0, 0), color=IRON_L, segs=24, tone=0.02))
    for _ in range(620):  # bolts and rivets on the plate, column and motor
        k = rnd.random()
        if k < 0.4:
            x, y, z = rnd.uniform(-0.4, 0.4), rnd.uniform(-0.4, 0.4), 0.05
            axis = (0, 0, 0)
        elif k < 0.7:
            x, y, z = 0.072, rnd.uniform(-0.05, 0.05), rnd.uniform(0.2, 1.4)
            axis = (0, PI / 2, 0)
        else:
            a = rnd.uniform(0, 2 * PI)
            x, y, z = 0.165 * math.cos(a), body_c.y + rnd.uniform(-0.3, 0.3), body_c.z + 0.165 * math.sin(a)
            axis = (0, 0, 0)
        P.append(kit.cyl("bolt", 0.012, 0.012, loc=(x, y, z), rot=(PI / 2, 0, 0) if not axis[1] else (0, PI / 2, 0),
                         color=IRON_L, segs=12, tone=0.0))
    return P


def rubble():
    P = []
    rnd = random.Random(21)
    for i in range(7):  # broken rock pieces (same rock as the ore rocks, smaller)
        a = rnd.uniform(0, 2 * PI)
        d = rnd.uniform(0.0, 0.6)
        s = rnd.uniform(0.35, 0.65)
        bm = mo.rock_body(300 + i, 0.8, subdiv=4)
        obj = mo.paint(f"rock{i}", bm, lambda c: mo.base_color("coal", c))
        kit.place(obj, (d * math.cos(a), d * math.sin(a), 0.0), (0, 0, rnd.uniform(0, 6.28)), (s, s, s))
        P.append(obj)
    for i in range(14):  # chips
        a = rnd.uniform(0, 2 * PI)
        r = rnd.uniform(0.2, 0.8)
        pos = Vector((r * math.cos(a), r * math.sin(a), 0.03))
        P.append(mo.blob(f"chip{i}", pos, rnd.uniform(0.03, 0.07), "#5f5a53", rnd, 0.5, sub=2))
    plank = kit.box("broken_plank", (1.0, 0.12, 0.03), loc=(0.2, -0.15, 0.22), rot=(0.1, 0.2, 0.5),
                    color=WOOD, bev=0.004, segs=2, tone=0.08)
    P.append(plank)
    P += nails([(0.5, -0.15, 0.24), (0.1, -0.15, 0.2)], IRON_L)
    return P


def danger_sign():
    P = []
    for x in (-0.36, 0.36):  # two posts that go into the ground
        P.append(kit.box("stake", (0.07, 0.07, 1.1), loc=(x, -0.08, 0.55), color=WOOD_D, bev=0.006, segs=2, tone=0.07))
    for i, z in enumerate((0.65, 0.82, 0.99)):  # three planks, nailed
        P.append(kit.box("board", (1.0, 0.04, 0.16), loc=(0, 0.0, z), color=WOOD if i % 2 else WOOD_L,
                         bev=0.006, segs=2, tone=0.08))
    P.append(kit.box("batten", (0.9, 0.03, 0.05), loc=(0, -0.04, 0.72), color=WOOD_D, tone=0.07))
    P.append(kit.box("batten", (0.9, 0.03, 0.05), loc=(0, -0.04, 0.93), color=WOOD_D, tone=0.07))
    P += nails([(x, 0.025, z) for x in (-0.44, 0.44) for z in (0.6, 0.76, 0.93, 1.06)], IRON_L, r=0.011)
    P += letters("DANGER", 0.03, 0.8, 0.024, "#c83a2a")
    return P


def table():
    P = []
    P.append(kit.box("top", (1.3, 0.7, 0.05), loc=(0, 0, 0.9), color=WOOD_L, bev=0.01, segs=2, tone=0.07))
    for x in (-0.6, 0.6):
        for y in (-0.3, 0.3):
            P.append(kit.box("leg", (0.06, 0.06, 0.88), loc=(x, y, 0.44), color=WOOD_D, bev=0.006, segs=2, tone=0.07))
    P.append(kit.box("shelf", (1.2, 0.6, 0.03), loc=(0, 0, 0.25), color=WOOD, tone=0.07))
    P.append(kit.box("drawer", (0.5, 0.02, 0.12), loc=(0, 0.36, 0.8), color=WOOD, bev=0.004, segs=2, tone=0.07))
    P.append(kit.cyl("knob", 0.015, 0.03, loc=(0, 0.38, 0.8), rot=(PI / 2, 0, 0), color=IRON_L, segs=10, tone=0.0))
    P += nails([(x, y, 0.93) for x in (-0.55, 0.55) for y in (-0.3, 0.3)], IRON_L, r=0.01)
    # lantern (glass + cage + ring)
    P.append(kit.cyl("lantern_glass", 0.06, 0.2, loc=(0.42, 0.0, 1.03), color="#f2d27a", segs=12, tone=0.0))
    P.append(kit.cyl("lantern_cage", 0.072, 0.22, loc=(0.42, 0.0, 1.03), color=IRON, segs=8, tone=0.03))
    P.append(kit.cyl("lantern_top", 0.03, 0.04, loc=(0.42, 0.0, 1.16), color=IRON, segs=8, tone=0.03))
    # papers (thin sheets, slightly turned)
    for i, (x, y, a) in enumerate(((-0.3, 0.1, 0.1), (-0.25, 0.12, -0.2), (-0.35, -0.05, 0.4))):
        P.append(kit.box("paper", (0.22, 0.3, 0.005), loc=(x, y, 0.93 + i * 0.006), rot=(0, 0, a),
                         color="#d9cba8", tone=0.03))
    # helmet on the shelf corner: dome from an 80-face sphere plus brim
    rnd = random.Random(3)
    P.append(mo.blob("helmet", Vector((0.2, -0.15, 0.35)), 0.15, "#c9a23c", rnd, 0.8))
    P.append(kit.box("brim", (0.36, 0.3, 0.02), loc=(0.2, -0.15, 0.3), color="#c9a23c", tone=0.03))
    return P


def run(name, parts, views):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj])
    for suffix, view, kw in views:
        kit.render(os.path.join(SHOTS, f"{name}_{suffix}.png"), [obj], view=view, **kw)
    print(f"MINE {name}: {tris} tris")
    return tris


FRONT = ("front", (0.2, 1, 0.25), dict(size=900, lens=50, margin=1.0))
Q34 = ("q34", (0.8, 1, 0.5), dict(size=900, lens=50, margin=1.0))

MODELS = [
    ("mine_crate", crate_model, [FRONT, Q34]),
    ("mine_crates_stack", crates_stack, [FRONT, Q34]),
    ("mine_barrel", barrel, [FRONT, Q34]),
    ("mine_toolrack", tool_rack, [FRONT, Q34]),
    ("mine_drill", drill, [FRONT, Q34]),
    ("mine_rubble", rubble, [FRONT, Q34]),
    ("mine_sign_danger", danger_sign, [FRONT, Q34]),
    ("mine_table", table, [FRONT, Q34]),
]


def main():
    only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for name, fn, views in MODELS:
        if only and name not in only:
            continue
        kit.reset()
        run(name, fn(), views)


if __name__ == "__main__":
    main()
