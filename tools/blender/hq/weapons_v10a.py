"""Five HQ melee weapons (V10 D1): machete, sledgehammer, trench_shovel, combat_knife, pipe_wrench.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/weapons_v10a.py
     (add `-- machete` after the script path to build only one)
Output per weapon: assets/models/weapons/<id>.glb (origin = grip centre, +Y toward the business
end), icon assets/icons/<id>.png (128 px), previews assets/models/_previews/<id>_*.png.

Conventions copied from pickaxe.py: flat-shaded faceted kit parts, muted survival colours,
weapons point +Y in Blender. Each weapon is 2-6k triangles.
"""
import math
import os
import sys

import bpy  # noqa: E402,F401
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

PI = math.pi
SHOTS = kit.PREVIEW_DIR

# Palette (muted survival colours).
WOOD, WOOD_DARK, WOOD_LIGHT = "#8a6440", "#6b4a2e", "#a07a50"
LEATHER, LEATHER_DARK, LEATHER_LIGHT = "#5a3a24", "#3c2618", "#7a5236"
STEEL, STEEL_DARK, STEEL_LIGHT, EDGE = "#8d9296", "#5f6368", "#c3c7cb", "#eef1f3"
IRON, IRON_DARK = "#4a4640", "#2e2b27"
RUST, RUST_DARK = "#8a4a2c", "#5e3220"
RED_PAINT, RED_DARK = "#8e2f26", "#5c1f1a"
BRASS = "#b08d3e"


# ---------------------------------------------------------------- helpers
def interp(points, s):
    """Piecewise-linear value at s from [(s, value), ...]."""
    if s <= points[0][0]:
        return points[0][1]
    for (s0, v0), (s1, v1) in zip(points, points[1:]):
        if s <= s1:
            t = (s - s0) / (s1 - s0) if s1 > s0 else 0.0
            return v0 + (v1 - v0) * t
    return points[-1][1]


def grain(name, half, y0, y1, strips=5):
    """Thin darker/lighter strips along a wooden shaft (faceted grain)."""
    parts = []
    for i in range(strips):
        a = i * 2 * PI / strips + 0.3
        parts.append(kit.box(name, (half * 0.2, y1 - y0, half * 0.2),
                             loc=(half * math.cos(a), (y0 + y1) / 2, half * math.sin(a)),
                             color=WOOD_DARK if i % 2 else WOOD_LIGHT, tone=0.0))
    return parts


def rings(name, y0, dy, n, r, colors, segs=14, depth=0.012):
    """A stack of raised grip wraps."""
    return [kit.cyl(name, r, depth, loc=(0, y0 + i * dy, 0), rot=(PI / 2, 0, 0),
                    color=colors[i % len(colors)], segs=segs, tone=0.05) for i in range(n)]


def bolts(name, ys, r=0.0045, depth=0.05, color=BRASS, segs=8):
    """Rivets going through a handle across X."""
    return [kit.cyl(name, r, depth, loc=(0, y, 0), rot=(0, PI / 2, 0), color=color, segs=segs,
                    tone=0.0) for y in ys]


def blade_sections(n, y0, y1, edge, spine, curve, thick):
    secs = []
    for i in range(n + 1):
        s = i / n
        secs.append((y0 + (y1 - y0) * s, interp(edge, s), interp(spine, s),
                     interp(curve, s), interp(thick, s)))
    return secs


def blade(name, sections, edge_c=EDGE, body_c=STEEL, spine_c=STEEL_DARK, tone=0.04):
    """Flat blade along +Y: a closed 8-point section per step, coloured in 8 bands.

    Section points: honed edge, bevel, face, spine (both sides), so the bright edge and the
    dark spine read as separate bevels like the double_spear blade.
    """
    rings_ = []
    for y, we, ws, zc, th in sections:
        rings_.append([
            Vector((0.0, y, zc + we)),
            Vector((th * 0.5, y, zc + we * 0.62)),
            Vector((th, y, zc + we * 0.2)),
            Vector((th * 0.8, y, zc - ws)),
            Vector((0.0, y, zc - ws * 1.06)),
            Vector((-th * 0.8, y, zc - ws)),
            Vector((-th, y, zc + we * 0.2)),
            Vector((-th * 0.5, y, zc + we * 0.62)),
        ])
    cols = [edge_c, body_c, body_c, spine_c, spine_c, body_c, body_c, edge_c]
    objs = []
    for k in range(8):
        k2 = (k + 1) % 8
        v, f = [], []
        for i in range(len(rings_) - 1):
            a, b = rings_[i], rings_[i + 1]
            base = len(v)
            v += [a[k], a[k2], b[k2], b[k]]
            f.append((base, base + 1, base + 2, base + 3))
        objs.append(kit.mesh_obj(f"{name}_b{k}", v, f, cols[k], tone=tone))
    objs.append(kit.mesh_obj(name + "_tip", rings_[-1], [tuple(range(8))], body_c, tone=0.0))
    objs.append(kit.mesh_obj(name + "_base", rings_[0], [tuple(reversed(range(8)))], body_c, tone=0.0))
    return objs


def grid_mesh(name, pts, color, tone=0.04):
    """Open surface from a rows x cols grid of Vectors."""
    rows, cols = len(pts) - 1, len(pts[0]) - 1
    v = [p for row in pts for p in row]
    f = []
    for j in range(rows):
        for i in range(cols):
            a = j * (cols + 1) + i
            f.append((a, a + 1, a + cols + 2, a + cols + 1))
    return kit.mesh_obj(name, v, f, color, tone=tone)


def scoop(name, rows, cols, y0, y1, half_w, bowl, lean, thick,
          front_c=STEEL, back_c=STEEL_DARK, rim_c=EDGE):
    """Concave shovel blade: front and back grids plus a bright rim around the sides and tip."""
    front, back = [], []
    for j in range(rows + 1):
        v = j / rows
        w, z0, bwl = interp(half_w, v), interp(lean, v), interp(bowl, v)
        y = y0 + (y1 - y0) * v
        rf, rb = [], []
        for i in range(cols + 1):
            u = i / cols * 2 - 1
            z = z0 - bwl * (1 - u * u)
            rf.append(Vector((u * w, y, z)))
            rb.append(Vector((u * w, y, z - thick)))
        front.append(rf)
        back.append(rb)
    objs = [grid_mesh(name + "_front", front, front_c), grid_mesh(name + "_back", back, back_c)]
    for side in (0, cols):
        v, f = [], []
        for j in range(rows):
            base = len(v)
            v += [front[j][side], front[j + 1][side], back[j + 1][side], back[j][side]]
            f.append((base, base + 1, base + 2, base + 3))
        objs.append(kit.mesh_obj(name + "_rim", v, f, rim_c, tone=0.03))
    v, f = [], []
    for i in range(cols):
        base = len(v)
        v += [front[rows][i], front[rows][i + 1], back[rows][i + 1], back[rows][i]]
        f.append((base, base + 1, base + 2, base + 3))
    objs.append(kit.mesh_obj(name + "_tip", v, f, rim_c, tone=0.03))
    return objs


def taper_bar(name, y0, y1, w0, w1, t0, t1, color, n=10, seg=8):
    """Forged bar along Y with an elliptical cross-section that changes size."""
    sections = []
    for i in range(n + 1):
        s = i / n
        y = y0 + (y1 - y0) * s
        w = w0 + (w1 - w0) * s
        t = t0 + (t1 - t0) * s
        sections.append([(w * math.cos(2 * PI * k / seg), y, t * math.sin(2 * PI * k / seg))
                         for k in range(seg)])
    return kit.loft(name, sections, color)


def finalize(name, parts, icon_view, icon_rot=(0, 0, 0), margin=0.75):
    """Join, bake the face atlas, export the .glb, render previews + the 128 px icon."""
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(kit.MODELS_DIR, "weapons", name + ".glb"), [obj])
    kit.render(os.path.join(SHOTS, name + "_front.png"), [obj], view=icon_view, size=1000, lens=50,
               margin=1.05)
    kit.render(os.path.join(SHOTS, name + "_detail.png"), [obj], view=(1.0, 0.45, 0.35), size=900,
               lens=70, margin=0.95)
    obj.rotation_euler = icon_rot
    bpy.context.view_layer.update()
    bpy.context.scene.render.film_transparent = True
    kit.render(os.path.join(kit.ROOT, "assets", "icons", name + ".png"), [obj], view=icon_view,
               size=128, lens=60, margin=margin)
    bpy.context.scene.render.film_transparent = False
    obj.rotation_euler = (0, 0, 0)
    dims = obj.dimensions
    print(f"{name.upper()}: {tris} tris  size=({dims.x:.3f}, {dims.y:.3f}, {dims.z:.3f}) m")
    return tris


# ---------------------------------------------------------------- machete
def machete():
    P = []
    # riveted wooden handle, leather wraps, steel pommel and guard.
    P.append(kit.cyl("handle", 0.016, 0.17, loc=(0, -0.065, 0), rot=(PI / 2, 0, 0), color=WOOD,
                     segs=14, tone=0.08))
    P += grain("grain", 0.0165, -0.14, 0.01, strips=5)
    P += rings("wrap", -0.145, 0.0155, 10, 0.0185, [LEATHER_DARK, LEATHER], depth=0.011)
    P += bolts("rivet", [-0.12, -0.08, -0.04], r=0.0045, depth=0.04)
    P.append(kit.cyl("pommel", 0.019, 0.024, loc=(0, -0.158, 0), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=12, bev=0.003, tone=0.03))
    P.append(kit.cyl("pommel_ring", 0.0175, 0.008, loc=(0, -0.145, 0), rot=(PI / 2, 0, 0),
                     color=BRASS, segs=12))
    P.append(kit.cyl("lanyard", 0.004, 0.045, loc=(0, -0.165, 0), rot=(0, PI / 2, 0),
                     color=IRON_DARK, segs=8))
    P.append(kit.box("guard", (0.036, 0.018, 0.06), loc=(0, 0.012, 0), color=STEEL_DARK,
                     bev=0.003, tone=0.04))
    P.append(kit.box("guard_edge", (0.022, 0.008, 0.066), loc=(0, 0.022, 0), color=STEEL_LIGHT,
                     bev=0.002, tone=0.02))
    # broad, slightly upswept blade with a bright edge and a dark spine.
    secs = blade_sections(
        40, 0.03, 0.44,
        edge=[(0.0, 0.030), (0.12, 0.038), (0.35, 0.046), (0.6, 0.046), (0.8, 0.036), (0.92, 0.024), (1.0, 0.004)],
        spine=[(0.0, 0.020), (0.3, 0.020), (0.6, 0.017), (0.85, 0.012), (1.0, 0.003)],
        curve=[(0.0, 0.0), (0.5, 0.004), (0.8, 0.014), (1.0, 0.030)],
        thick=[(0.0, 0.0055), (0.5, 0.004), (1.0, 0.0012)])
    P += blade("blade", secs)
    # fuller grooves on both faces and the dark spine ridge.
    for side in (-1, 1):
        pts = []
        for i in range(8):
            s = 0.12 + i * 0.075
            pts.append((side * (interp([(0.0, 0.0055), (0.5, 0.004), (1.0, 0.0012)], s) - 0.0005),
                        0.03 + s * 0.41, interp([(0.0, 0.0), (0.5, 0.004), (0.8, 0.014), (1.0, 0.030)], s)
                        + interp([(0.0, 0.030), (0.35, 0.046), (0.6, 0.046), (1.0, 0.004)], s) * 0.12))
        P.append(kit.pipe("fuller", pts, 0.0016, STEEL_DARK, segs=5, tone=0.0))
    pts = [(0, 0.06 + 0.055 * i, interp([(0.0, 0.020), (0.3, 0.020), (0.6, 0.017), (0.85, 0.012), (1.0, 0.003)],
                                      (0.06 + 0.055 * i - 0.03) / 0.41) - 0.001) for i in range(8)]
    P.append(kit.pipe("spine_line", pts, 0.0018, STEEL_DARK, segs=5, tone=0.0))
    # saw teeth on the spine near the guard.
    for i in range(6):
        y = 0.10 + i * 0.022
        z = interp([(0.0, 0.020), (0.3, 0.020), (0.6, 0.017), (0.85, 0.012), (1.0, 0.003)], (y - 0.03) / 0.41)
        P.append(kit.cyl("tooth", 0.006, 0.012, loc=(0, y, z - 0.004), rot=(PI, 0, 0),
                         color=STEEL_LIGHT, segs=4, r2=0.0, tone=0.02))
    # lanyard ring on the pommel.
    loop = [(0.0, -0.175 + 0.02 * math.cos(a), 0.02 * math.sin(a))
            for a in [2 * PI * i / 10 for i in range(11)]]
    P.append(kit.pipe("lanyard_ring", loop, 0.0028, BRASS, segs=5, tone=0.03))
    return finalize("machete", P, icon_view=(1.0, 0.0, 0.1), icon_rot=(math.radians(40), 0, 0))


# ---------------------------------------------------------------- sledgehammer
def sledgehammer():
    P = []
    hy = 0.62
    P.append(kit.cyl("shaft", 0.019, 0.98, loc=(0, 0.12, 0), rot=(PI / 2, 0, 0), color=WOOD,
                     segs=14, tone=0.08))
    P += grain("grain", 0.0195, -0.26, 0.46, strips=6)
    P.append(kit.cyl("grip", 0.021, 0.30, loc=(0, -0.19, 0), rot=(PI / 2, 0, 0), color=LEATHER,
                     segs=14, tone=0.06))
    P += rings("wrap", -0.325, 0.022, 13, 0.0225, [LEATHER_DARK, LEATHER], depth=0.013)
    P.append(kit.cyl("cap", 0.022, 0.03, loc=(0, -0.35, 0), rot=(PI / 2, 0, 0), color=STEEL_DARK,
                     segs=12, bev=0.003, tone=0.03))
    P.append(kit.cyl("cap_ring", 0.0235, 0.008, loc=(0, -0.332, 0), rot=(PI / 2, 0, 0),
                     color=BRASS, segs=12))
    # strap loop hanging from the pommel.
    loop = [(0.0, -0.34 + 0.05 * math.cos(a), -0.045 + 0.035 * math.sin(a))
            for a in [PI * i / 8 for i in range(9)]]
    P.append(kit.pipe("strap", loop, 0.0035, LEATHER_DARK, segs=5, tone=0.04))
    # head: a forged steel block with chamfered faces, a collar and a wedge.
    P.append(kit.box("head", (0.25, 0.075, 0.075), loc=(0, hy, 0), color=STEEL_DARK, bev=0.01,
                     segs=3, tone=0.06))
    for sx in (-1, 1):
        P.append(kit.cyl("face", 0.037, 0.035, loc=(sx * 0.125, hy, 0), rot=(0, PI / 2, 0),
                         color=STEEL, segs=16, bev=0.004, tone=0.04))
        P.append(kit.cyl("face_ring", 0.039, 0.01, loc=(sx * 0.145, hy, 0), rot=(0, PI / 2, 0),
                         color=STEEL_LIGHT, segs=16, tone=0.03))
        P.append(kit.cyl("face_core", 0.03, 0.012, loc=(sx * 0.152, hy, 0), rot=(0, PI / 2, 0),
                         color=STEEL_DARK, segs=12, tone=0.0))
        P.append(kit.box("plate", (0.006, 0.05, 0.03), loc=(sx * 0.016, hy, 0), color=STEEL,
                         bev=0.0015, tone=0.05))
    P.append(kit.cyl("eye", 0.028, 0.09, loc=(0, hy, 0), rot=(PI / 2, 0, 0), color=STEEL,
                     segs=14, tone=0.05))
    P.append(kit.cyl("eye_lip", 0.032, 0.012, loc=(0, hy - 0.052, 0), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=14))
    P.append(kit.cyl("eye_top", 0.03, 0.01, loc=(0, hy + 0.05, 0), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=14))
    P.append(kit.box("wedge", (0.012, 0.07, 0.022), loc=(0, hy + 0.045, 0), color=STEEL_LIGHT,
                     tone=0.02))
    P += bolts("rivet", [hy - 0.018, hy + 0.018], r=0.006, depth=0.09, color=STEEL_LIGHT)
    return finalize("sledgehammer", P, icon_view=(1.0, 0.0, 0.12), icon_rot=(math.radians(40), 0, 0),
                    margin=0.9)


# ---------------------------------------------------------------- trench shovel
def trench_shovel():
    P = []
    # D-grip at the butt: a wooden loop with a crossbar.
    loop = [(0.0, -0.30 + 0.065 * math.cos(a), 0.042 * math.sin(a))
            for a in [2 * PI * i / 16 for i in range(17)]]
    P.append(kit.pipe("dgrip", loop, 0.0095, WOOD_DARK, segs=6, tone=0.05))
    P.append(kit.cyl("crossbar", 0.011, 0.095, loc=(0, -0.365, 0), rot=(0, PI / 2, 0),
                     color=WOOD, segs=8, tone=0.06))
    P.append(kit.cyl("ferrule_top", 0.014, 0.025, loc=(0, -0.275, 0), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=12, bev=0.002))
    # wooden shaft.
    P.append(kit.cyl("shaft", 0.016, 0.78, loc=(0, 0.11, 0), rot=(PI / 2, 0, 0), color=WOOD,
                     segs=14, tone=0.08))
    P += grain("grain", 0.0165, -0.24, 0.46, strips=5)
    # ferrule where the blade socket starts.
    P.append(kit.cyl("ferrule", 0.019, 0.05, loc=(0, 0.49, 0), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=12, bev=0.003, tone=0.04))
    P.append(kit.cyl("ferrule_ring", 0.0205, 0.01, loc=(0, 0.47, 0), rot=(PI / 2, 0, 0),
                     color=STEEL, segs=12))
    # concave spade blade.
    P += scoop("blade", 20, 12, 0.52, 0.90,
               half_w=[(0.0, 0.080), (0.25, 0.10), (0.6, 0.088), (0.85, 0.055), (1.0, 0.008)],
               bowl=[(0.0, 0.010), (0.3, 0.042), (0.7, 0.048), (1.0, 0.018)],
               lean=[(0.0, 0.0), (0.5, -0.012), (1.0, -0.032)],
               thick=0.004)
    # socket cone where the blade grows out of the ferrule.
    P.append(kit.cyl("socket", 0.032, 0.06, loc=(0, 0.53, -0.004), rot=(PI / 2, 0, 0),
                     color=STEEL, segs=12, r2=0.021, bev=0.002, tone=0.05))
    P.append(kit.cyl("socket_ring", 0.034, 0.012, loc=(0, 0.505, -0.004), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=12))
    # step ledge (boot press) and collar rivets.
    P.append(kit.box("step", (0.16, 0.018, 0.01), loc=(0, 0.56, -0.02), color=STEEL_DARK,
                     bev=0.002, tone=0.04))
    P.append(kit.box("step_face", (0.15, 0.008, 0.006), loc=(0, 0.565, -0.012),
                     color=STEEL_LIGHT, tone=0.02))
    P += bolts("rivet", [0.505, 0.525, 0.545], r=0.005, depth=0.05, color=STEEL_LIGHT)
    # spine ridge down the back of the scoop.
    ridge = [(0.0, 0.53 + 0.065 * i, -0.05 - 0.007 * i) for i in range(6)]
    P.append(kit.pipe("ridge", ridge, 0.003, STEEL_DARK, segs=5, tone=0.02))
    # rolled bright lip across the top of the blade.
    P.append(kit.pipe("lip", [(0.0, 0.535, -0.01),
                              (0.05, 0.54, -0.018), (0.0, 0.545, -0.026),
                              (-0.05, 0.54, -0.018), (0.0, 0.535, -0.01)], 0.004, STEEL_LIGHT,
                      segs=5, tone=0.02))
    return finalize("trench_shovel", P, icon_view=(0.45, 0.1, 1.0), icon_rot=(math.radians(15), 0, math.radians(30)),
                    margin=0.95)


# ---------------------------------------------------------------- combat knife
def combat_knife():
    P = []
    # stacked leather handle with a hex pommel and a double guard.
    for i in range(12):
        r = 0.0135 + 0.0018 * math.sin(PI * i / 11)
        P.append(kit.cyl("stack", r, 0.0105, loc=(0, -0.118 + i * 0.0105, 0), rot=(PI / 2, 0, 0),
                         color=LEATHER if i % 2 else LEATHER_DARK, segs=14, tone=0.06))
    P.append(kit.cyl("pommel", 0.016, 0.022, loc=(0, -0.132, 0), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=6, tone=0.03))
    P.append(kit.tube("pommel_spike", (0, -0.143, 0), (0, -0.162, 0), 0.009, STEEL_DARK, segs=6,
                      r1=0.0, tone=0.02))
    P.append(kit.cyl("pommel_hole", 0.004, 0.03, loc=(0, -0.14, 0), rot=(0, PI / 2, 0),
                     color=IRON_DARK, segs=6))
    P.append(kit.box("guard", (0.054, 0.012, 0.03), loc=(0, -0.002, 0), color=STEEL_DARK,
                     bev=0.003, tone=0.04))
    P.append(kit.cyl("pommel_ring", 0.017, 0.006, loc=(0, -0.124, 0), rot=(PI / 2, 0, 0),
                     color=BRASS, segs=12))
    P.append(kit.box("guard_lip", (0.056, 0.006, 0.014), loc=(0, 0.005, 0), color=STEEL_LIGHT,
                     tone=0.02))
    for sx in (-1, 1):
        P.append(kit.cyl("guard_rivet", 0.0035, 0.008, loc=(sx * 0.022, -0.002, 0),
                         rot=(0, PI / 2, 0), color=STEEL_LIGHT, segs=6, tone=0.0))
    # clip-point blade.
    secs = blade_sections(
        36, 0.008, 0.20,
        edge=[(0.0, 0.012), (0.15, 0.018), (0.4, 0.021), (0.65, 0.019), (0.85, 0.014), (0.95, 0.007), (1.0, 0.002)],
        spine=[(0.0, 0.012), (0.2, 0.014), (0.5, 0.013), (0.7, 0.010), (0.84, 0.004), (0.94, -0.004), (1.0, -0.009)],
        curve=[(0.0, 0.0), (0.6, 0.0), (1.0, 0.006)],
        thick=[(0.0, 0.0045), (0.6, 0.0035), (1.0, 0.001)])
    P += blade("blade", secs)
    # serrations on the spine near the guard.
    for i in range(11):
        P.append(kit.cyl("serration", 0.0055, 0.012, loc=(0, 0.03 + i * 0.012, 0.012),
                         rot=(PI, 0, 0), color=STEEL_LIGHT, segs=4, r2=0.0, tone=0.02))
    # fuller groove on both faces + a dark spine line.
    for side in (-1, 1):
        pts = [(side * 0.0028, 0.045 + 0.024 * i, 0.0065 - 0.0006 * i) for i in range(6)]
        P.append(kit.pipe("fuller", pts, 0.0015, STEEL_DARK, segs=4, tone=0.0))
    P.append(kit.pipe("spine_line", [(0, 0.03 + 0.026 * i, 0.013 - 0.0008 * i) for i in range(6)],
                      0.0012, STEEL_DARK, segs=4, tone=0.0))
    # leather wire wrap over the stacked handle.
    wire = [(0.0155 * math.cos(2 * PI * i / 40 * 5), -0.115 + 0.125 * i / 40,
             0.0155 * math.sin(2 * PI * i / 40 * 5)) for i in range(41)]
    P.append(kit.pipe("wire", wire, 0.0012, BRASS, segs=4, tone=0.02))
    return finalize("combat_knife", P, icon_view=(1.0, 0.0, 0.1), icon_rot=(math.radians(35), 0, 0),
                    margin=0.78)


# ---------------------------------------------------------------- pipe wrench
def pipe_wrench():
    P = []
    # forged handle, thick at the head and rounded at the hanging end.
    P.append(taper_bar("handle", -0.30, 0.06, 0.016, 0.026, 0.008, 0.013, RED_PAINT, n=20, seg=8))
    P.append(kit.cyl("end_cap", 0.016, 0.03, loc=(0, -0.315, 0), rot=(PI / 2, 0, 0),
                     color=RED_DARK, segs=8, tone=0.04))
    P.append(kit.cyl("hang_hole", 0.006, 0.035, loc=(0, -0.30, 0), rot=(0, PI / 2, 0),
                     color=IRON_DARK, segs=8))
    # hanging ring.
    loop = [(0.0, -0.335 + 0.022 * math.cos(a), 0.022 * math.sin(a))
            for a in [2 * PI * i / 10 for i in range(11)]]
    P.append(kit.pipe("hang_ring", loop, 0.0035, IRON, segs=5, tone=0.04))
    # rust patches and a worn edge on the handle.
    for i, y in enumerate((-0.22, -0.13, -0.04, 0.03)):
        P.append(kit.box("rust", (0.028 - i * 0.003, 0.05, 0.005), loc=(0.0, y, 0.011),
                         color=RUST, tone=0.08))
    P.append(kit.box("worn", (0.006, 0.26, 0.004), loc=(0.021, -0.14, 0.004), color=STEEL_DARK,
                     tone=0.05))
    # head housing.
    P.append(kit.prism("housing",
                       [(0.04, -0.026), (0.10, -0.032), (0.16, -0.024), (0.18, -0.008),
                        (0.18, 0.018), (0.15, 0.03), (0.10, 0.026), (0.04, 0.02)],
                       lambda y, z: 0.017, RED_PAINT, tone=0.06))
    for sx in (-1, 1):
        P.append(kit.box("housing_plate", (0.004, 0.10, 0.045), loc=(sx * 0.018, 0.11, 0.0),
                         color=RED_DARK, tone=0.05))
        P.append(kit.cyl("housing_rivet", 0.004, 0.006, loc=(sx * 0.021, 0.08, 0.0),
                         rot=(0, PI / 2, 0), color=IRON_DARK, segs=6, tone=0.0))
    # fixed upper jaw: a hook curling forward (+Z).
    P.append(kit.prism("jaw_fixed",
                       [(0.15, 0.026), (0.21, 0.028), (0.245, 0.044), (0.25, 0.066),
                        (0.225, 0.078), (0.20, 0.07), (0.225, 0.056), (0.222, 0.042),
                        (0.19, 0.036), (0.15, 0.038)],
                       lambda y, z: 0.012, STEEL, tone=0.06))
    # movable lower jaw.
    P.append(kit.prism("jaw_move",
                       [(0.10, -0.024), (0.16, -0.028), (0.205, -0.014), (0.225, 0.004),
                        (0.205, 0.014), (0.18, 0.006), (0.195, -0.004), (0.17, -0.012),
                        (0.13, -0.008), (0.10, -0.012)],
                       lambda y, z: 0.011, STEEL_LIGHT, tone=0.05))
    # jaw teeth.
    for i in range(8):
        P.append(kit.cyl("tooth", 0.0045, 0.009, loc=(0, 0.24 - i * 0.009, 0.058 - i * 0.0035),
                         color=STEEL_DARK, segs=4, r2=0.0, tone=0.0))
        P.append(kit.cyl("tooth2", 0.0045, 0.009, loc=(0, 0.196 - i * 0.009, 0.004 - i * 0.0028),
                         rot=(PI, 0, 0), color=STEEL_DARK, segs=4, r2=0.0, tone=0.0))
    # knurled adjuster nut on its screw.
    P.append(kit.cyl("screw", 0.007, 0.09, loc=(0, 0.11, -0.012), rot=(PI / 2, 0, 0),
                     color=IRON, segs=8, tone=0.03))
    P.append(kit.cyl("screw_cap", 0.010, 0.012, loc=(0, 0.155, -0.012), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=8, tone=0.03))
    P.append(kit.cyl("screw_nut", 0.012, 0.01, loc=(0, 0.16, -0.012), rot=(PI / 2, 0, 0),
                     color=IRON, segs=6, tone=0.02))
    P.append(kit.cyl("knurl", 0.019, 0.032, loc=(0, 0.10, -0.013), rot=(PI / 2, 0, 0),
                     color=IRON_DARK, segs=14, tone=0.05))
    for k in range(20):
        a = 2 * PI * k / 20
        P.append(kit.box("knurl_ridge", (0.003, 0.03, 0.003),
                         loc=(0.019 * math.cos(a), 0.10, -0.013 + 0.019 * math.sin(a)),
                         rot=(0, 0, -a), color=IRON, tone=0.0))
    # worn friction-tape grip near the hanging end.
    P += rings("tape", -0.27, 0.021, 10, 0.0175, [IRON_DARK, IRON], segs=10, depth=0.014)
    # coarse thread on the adjuster screw.
    thread = [(0.009 * math.cos(2 * PI * i / 30 * 4), 0.075 + 0.07 * i / 30,
               0.009 * math.sin(2 * PI * i / 30 * 4) - 0.012) for i in range(31)]
    P.append(kit.pipe("thread", thread, 0.0018, IRON, segs=4, tone=0.02))
    # spring between the jaws.
    spring = []
    for i in range(17):
        a = 2 * PI * i / 8 * 3
        spring.append((0.0, 0.135 + 0.0035 * i, -0.02 + 0.012 * math.cos(a)))
    P.append(kit.pipe("spring", spring, 0.0025, STEEL_DARK, segs=4, tone=0.0))
    return finalize("pipe_wrench", P, icon_view=(1.0, -0.15, 0.15),
                    icon_rot=(math.radians(30), 0, 0), margin=0.8)


BUILDERS = {
    "machete": machete,
    "sledgehammer": sledgehammer,
    "trench_shovel": trench_shovel,
    "combat_knife": combat_knife,
    "pipe_wrench": pipe_wrench,
}


def main():
    argv = sys.argv
    wanted = argv[argv.index("--") + 1:] if "--" in argv else []
    wanted = [w for w in wanted if w in BUILDERS] or list(BUILDERS)
    kit.reset()
    total = 0
    for name in wanted:
        total += BUILDERS[name]()
    print(f"V10A WEAPONS: {total} tris in {len(wanted)} models")


if __name__ == "__main__":
    main()
