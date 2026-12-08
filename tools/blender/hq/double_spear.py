"""double_spear (HQ rebuild): our own ~2.5 m double-bladed spear.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/double_spear.py
Output: assets/models/weapons/double_spear.glb (origin = grip centre, +Y along the spear,
empty `grip_L` for the off hand), assets/icons/double_spear.png (128 px),
previews in docs/screenshots/hq/double_spear*.png.

Shape: pale silver shaft with twin gold spirals, a leather grip with gold rings, and at
each end a polished crescent blade (diamond section, bright honed edge, back spur) held
in a cradle of curling gold vines with a pale blue gem. The blades curve opposite ways.
"""
import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "weapons", "double_spear.glb")
ICON = os.path.join(kit.ROOT, "assets", "icons", "double_spear.png")
SHOTS = os.path.join(kit.ROOT, "docs", "screenshots", "hq")

STEEL, EDGE, STEEL_DARK = "#c3c7cb", "#f1f3f4", "#8d9296"
GOLD, GOLD_DARK = "#d0a23f", "#9c7428"
SHAFT, LEATHER, LEATHER_DARK = "#cfccc4", "#5a3a24", "#3c2618"
GEM, GEM_DARK = "#a6dcf4", "#5fa8d0"

SHAFT_END, COLLAR_Y = 0.86, 0.80
BLADE_LEN, BLADE_W, BLADE_CURVE = 0.48, 0.095, 0.33
PI = math.pi


def blade(sign, base_y):
    """Crescent blade from base_y outwards (+Y if sign>0 at the top, mirrored at the bottom).
    Six-point diamond section: honed edge, bevel, spine (both sides)."""
    direction = 1 if base_y > 0 else -1
    n = 22
    rings = []
    for i in range(n + 1):
        s = i / n
        y = base_y + direction * BLADE_LEN * s
        z = sign * BLADE_CURVE * s ** 1.8
        # tangent and side normal in the YZ plane
        dy = direction * BLADE_LEN
        dz = sign * BLADE_CURVE * 1.8 * max(s, 1e-3) ** 0.8
        t = Vector((0, dy, dz)).normalized()
        nrm = Vector((0, -t.z, t.y)) * sign * direction  # points to the convex (cutting) side
        w = BLADE_W * math.sin(PI * (0.18 + 0.82 * s)) * (1.0 if s < 0.97 else 0.4)
        w_out, w_in = w * 0.62, w * 0.38
        th = 0.011 * (1 - s) ** 0.6 + 0.0015
        c = Vector((0, y, z)) + nrm * (w_out - w_in) * 0.0
        outer = c + nrm * w_out
        inner = c - nrm * w_in
        bev_o = c + nrm * w_out * 0.55
        ring = [
            outer,
            bev_o + Vector((th * 0.45, 0, 0)),
            c + Vector((th, 0, 0)),
            inner,
            c + Vector((-th, 0, 0)),
            bev_o + Vector((-th * 0.45, 0, 0)),
        ]
        rings.append(ring)
    # mesh with per-band colours: faces next to the outer edge are the bright honed bevel
    objs = []
    bands = {0: EDGE, 1: STEEL, 2: STEEL, 3: STEEL, 4: STEEL, 5: EDGE}
    for k in range(6):
        k2 = (k + 1) % 6
        v, f = [], []
        for i in range(n):
            a, b = rings[i], rings[i + 1]
            base = len(v)
            v += [a[k], a[k2], b[k2], b[k]]
            f.append((base, base + 1, base + 2, base + 3))
        objs.append(kit.mesh_obj("blade_band", v, f, bands[k], tone=0.04))
    # close the base
    objs.append(kit.mesh_obj("blade_base", rings[0], [tuple(range(6))], STEEL_DARK, tone=0.0))
    # fuller line (shadowed groove) along the spine on both faces
    for side in (-1, 1):
        pts = []
        for i in range(2, int(n * 0.7)):
            r = rings[i]
            p = (r[2] if side > 0 else r[4]) + Vector((side * 0.0008, 0, 0))
            q = r[3]
            pts.append(p * 0.75 + q * 0.25)
        objs.append(kit.pipe("fuller", pts, 0.0028, STEEL_DARK, segs=4, tone=0.0))
    # back spur hook at the base, curving the other way
    spur = []
    for i in range(9):
        s = i / 8
        spur.append(Vector((0, base_y + direction * (0.02 + 0.07 * s), -sign * (0.035 + 0.06 * s ** 1.5))))
    objs.append(spike("spur", spur, 0.016, 0.006))
    return objs


def spike(name, pts, w0, th0):
    """Tapered diamond-section spike along points (in the YZ plane)."""
    rings = []
    for i, p in enumerate(pts):
        s = i / (len(pts) - 1)
        if i < len(pts) - 1:
            t = (pts[i + 1] - p).normalized()
        else:
            t = (p - pts[i - 1]).normalized()
        nrm = Vector((0, -t.z, t.y))
        w = w0 * (1 - s) + 0.0008
        th = th0 * (1 - s) + 0.0005
        rings.append([p + nrm * w, p + Vector((th, 0, 0)), p - nrm * w, p - Vector((th, 0, 0))])
    v = [q for r in rings for q in r]
    f = []
    for i in range(len(rings) - 1):
        for k in range(4):
            k2 = (k + 1) % 4
            f.append((i * 4 + k, i * 4 + k2, (i + 1) * 4 + k2, (i + 1) * 4 + k))
    f.append((3, 2, 1, 0))
    return kit.mesh_obj(name, v, f, STEEL, tone=0.04)


def tendril(points, r=0.0042, color=GOLD):
    return kit.pipe("vine", points, r, color, segs=7, tone=0.05)


def curl(start, direction, up, radius, turns=1.2, steps=18):
    """Spiral curl ending a vine: starts at `start`, heads along `direction`, curls toward `up`."""
    d, u = Vector(direction).normalized(), Vector(up).normalized()
    pts = []
    for i in range(steps + 1):
        a = turns * 2 * PI * i / steps
        rr = radius * (1 - 0.65 * i / steps)
        pts.append(Vector(start) + d * math.sin(a) * rr + u * (1 - math.cos(a)) * rr)
    return pts


def cradle(sign, base_y):
    """Gold collar, curling vines hugging the blade base, gem settings both faces."""
    direction = 1 if base_y > 0 else -1
    objs = []
    y0 = direction * COLLAR_Y
    # stacked collar rings with a flared mouth
    objs.append(kit.cyl("collar", 0.022, 0.05, loc=(0, y0 - direction * 0.03, 0), rot=(PI / 2, 0, 0), color=GOLD,
                        segs=14, bev=0.002))
    objs.append(kit.cyl("collar_flare", 0.020, 0.03, loc=(0, y0 + direction * 0.005, 0), rot=(PI / 2, 0, 0),
                        color=GOLD, segs=14, r2=0.030 if direction > 0 else 0.020))
    for dy in (-0.07, -0.085):
        objs.append(kit.cyl("collar_ring", 0.021, 0.006, loc=(0, y0 + direction * dy, 0), rot=(PI / 2, 0, 0),
                            color=GOLD_DARK, segs=14))
    # vines: two per face, one following the cutting edge, one the back; each ends in a curl
    for side in (-1, 1):
        x = side * 0.013
        a = [Vector((x * 1.4, y0, 0.0)), Vector((x * 1.2, y0 + direction * 0.05, sign * 0.03)),
             Vector((x, y0 + direction * 0.11, sign * 0.075)), Vector((x * 0.9, y0 + direction * 0.17, sign * 0.10))]
        a += curl(a[-1], (0, direction * 0.6, sign * 0.8), (0, direction, -sign * 0.3), 0.03)[1:]
        objs.append(tendril(a))
        b = [Vector((x * 1.4, y0, 0.0)), Vector((x * 1.2, y0 + direction * 0.04, -sign * 0.03)),
             Vector((x, y0 + direction * 0.08, -sign * 0.045))]
        b += curl(b[-1], (0, direction * 0.5, -sign * 0.8), (0, direction, sign * 0.4), 0.022)[1:]
        objs.append(tendril(b))
        c = [Vector((x * 1.2, y0 + direction * 0.02, 0.0)), Vector((x, y0 + direction * 0.09, sign * 0.012)),
             Vector((x * 0.9, y0 + direction * 0.14, sign * 0.04))]
        c += curl(c[-1], (0, direction, 0.0), (0, 0, -sign), 0.016, turns=1.0)[1:]
        objs.append(tendril(c, r=0.0032, color=GOLD_DARK))
        # gem: diamond setting + faceted bipyramid stone
        gy = y0 + direction * 0.055
        gz = sign * 0.012
        gx = side * 0.014
        objs.append(kit.box("setting", (0.004, 0.034, 0.034), loc=(gx, gy, gz), rot=(PI / 4, 0, 0), color=GOLD,
                            tone=0.03))
        gv = [(gx + side * 0.002, gy, gz + 0.016), (gx + side * 0.002, gy + 0.016, gz),
              (gx + side * 0.002, gy, gz - 0.016), (gx + side * 0.002, gy - 0.016, gz),
              (gx + side * 0.011, gy, gz)]
        objs.append(kit.mesh_obj("gem", gv, [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (3, 2, 1, 0)], GEM, tone=0.12))
        for k in range(4):
            a_ = PI / 2 * k
            objs.append(kit.cyl("prong", 0.0025, 0.006,
                                loc=(gx + side * 0.004, gy + 0.019 * math.cos(a_), gz + 0.019 * math.sin(a_)),
                                rot=(0, PI / 2, 0), color=GOLD_DARK, segs=5, tone=0.0))
    return objs


def helix(y0, y1, phase, r=0.0185, turns=7.0, steps=220, width=0.0038):
    pts = []
    for i in range(steps + 1):
        s = i / steps
        a = phase + 2 * PI * turns * s
        pts.append((r * math.cos(a), y0 + (y1 - y0) * s, r * math.sin(a)))
    return kit.pipe("spiral", pts, width, GOLD, segs=5, tone=0.04)


def build():
    P = []
    # shaft: slightly tapered towards the ends, 16 sides
    P.append(kit.cyl("shaft", 0.0155, 2 * SHAFT_END, rot=(PI / 2, 0, 0), color=SHAFT, segs=16, tone=0.03))
    for sign_end in (-1, 1):
        y_a, y_b = sign_end * 0.20, sign_end * 0.74
        P.append(helix(y_a, y_b, 0.0, turns=2.2, steps=110, width=0.0048))
        P.append(helix(y_a, y_b, PI, turns=2.2, steps=110, width=0.0048))
        P.append(helix(y_a, y_b, PI / 2, turns=2.2, steps=110, width=0.0024, r=0.0172))
    # grip: wrapped leather (raised wraps) + gold end rings + gold wire
    P.append(kit.cyl("grip", 0.0185, 0.38, rot=(PI / 2, 0, 0), color=LEATHER, segs=14, tone=0.06))
    for i in range(16):
        y = -0.175 + i * 0.0233
        P.append(kit.cyl("wrap", 0.0198, 0.010, loc=(0, y, 0), rot=(PI / 2 + 0.25, 0, 0), color=LEATHER_DARK,
                         segs=12, tone=0.05))
    for y in (-0.20, 0.20):
        P.append(kit.cyl("grip_ring", 0.0225, 0.022, loc=(0, y, 0), rot=(PI / 2, 0, 0), color=GOLD, segs=14,
                         bev=0.002))
        P.append(kit.cyl("grip_ring2", 0.0205, 0.008, loc=(0, y * 1.08, 0), rot=(PI / 2, 0, 0), color=GOLD_DARK,
                         segs=14))
    P.append(helix(-0.19, 0.19, 0.4, r=0.0195, turns=6.0, width=0.0016))
    # blades + cradles: top curves +Z, bottom curves -Z (S-shape)
    P += blade(1, COLLAR_Y)
    P += cradle(1, COLLAR_Y)
    P += blade(-1, -COLLAR_Y)
    P += cradle(-1, -COLLAR_Y)
    return P


def icon(obj):
    scene = bpy.context.scene
    obj.rotation_euler = (0, 0, 0)
    pivot = bpy.data.objects.new("pivot", None)
    scene.collection.objects.link(pivot)
    obj.parent = pivot
    pivot.rotation_euler = (math.radians(40), 0, 0)
    bpy.context.view_layer.update()
    kit.render(ICON, [obj], view=(1.0, 0.0, 0.0), size=128, lens=60, margin=0.72)
    scene.render.film_transparent = True
    bpy.ops.render.render(write_still=True)
    scene.render.film_transparent = False
    obj.parent = None


def main():
    kit.reset()
    obj = kit.join(build(), "double_spear")
    tris = kit.atlas(obj)
    off = kit.empty("grip_L", (0.0, 0.28, 0.0))
    kit.export_glb(OUT, [obj, off])
    kit.render(os.path.join(SHOTS, "double_spear.png"), [obj], view=(1.0, 0.0, 0.12), size=1200, lens=50, margin=1.12)
    kit.render(os.path.join(SHOTS, "double_spear_blade.png"), [obj], view=(1.0, 0.3, 0.5), size=900, lens=50, margin=1.12)
    kit.render(os.path.join(SHOTS, "double_spear_top.png"), [obj], view=(1.0, 0.15, 0.25), size=900, lens=200,
               margin=0.9, target=((0, 1.03, 0.12), 0.32))
    icon(obj)
    print(f"HQ SPEAR: {tris} tris")


if __name__ == "__main__":
    main()
