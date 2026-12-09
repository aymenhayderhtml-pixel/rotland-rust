"""Mine detail kit 2 (MINE-8A): stalactites, lagging, vent pipe, chain, bucket, puddle,
small rocks, corner brace and a floor lantern.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/mine_detail.py
     (add `-- mine_chain mine_bucket` to rebuild only some models)
Outputs: assets/models/mine/mine_<name>.glb, previews assets/models/_previews/mine_<name>_*.png.
Origins: floor at the base centre, except mine_stalactites (ceiling point, hangs below),
mine_chain (top eye) and mine_vent_pipe (hanger height at the ceiling).
Units metres, +Z up, +Y forward.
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
from mine_kit import C, PI  # noqa: E402

OUT = mk.OUT
SHOTS = mk.SHOTS
IRON, IRON_L, RUST = "#3b3936", "#5a554e", "#7a4428"
WOOD, WOOD_D, WOOD_L = "#6b4a2e", "#4a3320", "#8a6440"
STONE = ("#6f6a62", "#837d72", "#5a5650")
CANVAS, CANVAS_L, CANVAS_D = "#7d6f58", "#93846a", "#5e5342"


# ---------------------------------------------------------------- small helpers
def hash01(p):
    return (math.sin(p.x * 91.7 + p.y * 37.3 + p.z * 53.1) * 43758.5453) % 1.0


def stone_col(p):
    h = hash01(p)
    return STONE[0] if h < 0.5 else STONE[1] if h < 0.8 else STONE[2]


def ring_z(segs, r, z, cx=0.0, cy=0.0, rnd=None, wob=0.0):
    pts = []
    for k in range(segs):
        a = 2 * PI * k / segs
        rr = r * (1 + (rnd.uniform(-wob, wob) if rnd and wob else 0.0))
        pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a), z))
    return pts


def ring_x(segs, r, x, cy=0.0, cz=0.0):
    return [(x, cy + r * math.cos(2 * PI * k / segs), cz + r * math.sin(2 * PI * k / segs)) for k in range(segs)]


def bm_loft(name, sections, col_fn, cap_start=True, cap_end=True):
    """Skin rings of equal length in a bmesh, then paint per face."""
    bm = bmesh.new()
    vs = [[bm.verts.new(p) for p in ring] for ring in sections]
    m = len(sections[0])
    for i in range(len(sections) - 1):
        for k in range(m):
            k2 = (k + 1) % m
            bm.faces.new((vs[i][k], vs[i][k2], vs[i + 1][k2], vs[i + 1][k]))
    if cap_start:
        bm.faces.new(tuple(reversed(vs[0])))
    if cap_end:
        bm.faces.new(tuple(vs[-1]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return mo.paint(name, bm, col_fn)


def nails(points, color=IRON_L, r=0.009):
    return [kit.cyl("nail", r, 0.012, loc=p, rot=(PI / 2, 0, 0), color=color, segs=6, tone=0.0) for p in points]


# ---------------------------------------------------------------- 1. stalactites
LIMESTONE = ("#736b5c", "#82796a", "#60594d")
LIMESTONE_WET = ("#968f80", "#a69e8d")
CEILING_ROCK = ("#5f584c", "#6c6456", "#4d473d")


def stal_col(root_z, length):
    """Rock brown-grey down the spike, lighter damp limestone near the tip."""
    def col(p):
        t = (root_z - p.z) / length
        h = hash01(p)
        if t > 0.82:
            return LIMESTONE_WET[0] if h < 0.6 else LIMESTONE_WET[1]
        if t > 0.5 and h > 0.87:
            return LIMESTONE_WET[0]  # damp streak running down from the tip
        if int(t * 9) % 4 == 0 and h > 0.4:
            return LIMESTONE[2]  # darker growth band
        return LIMESTONE[0] if h < 0.5 else LIMESTONE[1] if h < 0.8 else LIMESTONE[2]
    return col


def spike(name, top, length, r_top, segs, rings, rnd):
    """Straight, tapered limestone cone with persistent fracture ridges (no bend)."""
    lean = (rnd.uniform(-0.025, 0.025), rnd.uniform(-0.025, 0.025))
    ridge = [rnd.uniform(-1, 1) for _ in range(segs)]  # same ridges on every ring: long facets
    phase = rnd.uniform(0, 2 * PI)
    secs = []
    for i in range(rings + 1):
        t = i / rings
        z = top[2] - length * t + rnd.uniform(-0.012, 0.012) * (1 - t)
        r = max(r_top * (1 - t) ** 0.8, 0.005)
        cx, cy = top[0] + lean[0] * t, top[1] + lean[1] * t
        ring = []
        for k in range(segs):
            a = 2 * PI * k / segs
            rr = r * (1 + 0.16 * ridge[k] + 0.05 * math.sin(3 * a + phase + 2.0 * t))
            ring.append((cx + rr * math.cos(a), cy + rr * math.sin(a), z))
        secs.append(ring)
    return bm_loft(name, secs, stal_col(top[2], length))


def stalactites():
    rnd = random.Random(51)
    P = []
    # rough rock ceiling chunk around the origin; the spikes grow out of its underside
    P.append(mo.blob("ceiling", Vector((0, 0, -0.06)), 0.5, CEILING_ROCK[0], rnd, 0.3, sub=4))
    for i, (x, y) in enumerate(((0.34, -0.15), (-0.32, 0.14))):
        P.append(mo.blob(f"ceiling{i + 1}", Vector((x, y, -0.03)), rnd.uniform(0.2, 0.27),
                         CEILING_ROCK[i + 1], rnd, rnd.uniform(0.3, 0.45)))
    spikes = [  # (x, y, length, root radius): long tapered spikes plus a few short stubs
        (0.0, 0.0, 1.15, 0.10), (0.17, 0.06, 0.95, 0.085), (-0.16, 0.09, 0.78, 0.09),
        (0.26, -0.13, 0.6, 0.07), (-0.24, -0.11, 0.52, 0.065), (0.09, 0.22, 0.42, 0.075),
        (-0.1, -0.22, 0.36, 0.06), (0.31, 0.12, 0.3, 0.055), (-0.31, -0.16, 0.32, 0.05),
    ]
    for i, (x, y, length, r) in enumerate(spikes):
        rings = max(10, int(length * 24))
        P.append(spike(f"spike{i}", (x, y, -0.02), length, r, 12, rings, rnd))
        P.append(mo.blob(f"root{i}", Vector((x * 0.9, y * 0.9, -0.06)), r * 1.4,
                         CEILING_ROCK[i % 3], rnd, 0.5))
        for j in range(rnd.randint(1, 2)):  # angular nodules on the upper part
            t = rnd.uniform(0.1, 0.45)
            a = rnd.uniform(0, 2 * PI)
            rr = r * (1 - t)
            P.append(mo.blob(f"knob{i}_{j}",
                             Vector((x + rr * math.cos(a), y + rr * math.sin(a), -0.02 - length * t)),
                             rnd.uniform(0.015, 0.03), LIMESTONE[rnd.randrange(3)], rnd, 0.55))
    return P


# ---------------------------------------------------------------- 2. lagging
def lagging():
    rnd = random.Random(31)
    P = []
    W, H = 2.4, 1.8
    P.append(kit.box("backing", (W, 0.012, H), loc=(0, 0.006, H / 2), color="#221b14", tone=0.02))
    for sx in (-1, 1):
        x = sx * (W / 2 - 0.08)
        P.append(mk.wood("post", (x, 0.09, H / 2), (0.16, 0.16, H), bev=0.012))
        for k in range(7):  # adze marks
            z = 0.12 + k * 0.25 + rnd.uniform(-0.05, 0.05)
            P.append(kit.box("adze", (0.1, 0.012, 0.035), loc=(x + rnd.uniform(-0.04, 0.04), 0.172, z),
                             color=WOOD_D, tone=0.0))
        for z in (0.18, 1.62):  # iron collars
            P.append(kit.box("collar", (0.185, 0.185, 0.045), loc=(x, 0.09, z), color=IRON, tone=0.03))
            for dz in (-0.06, 0.06):
                P.append(kit.cyl("bolt", 0.012, 0.012, loc=(x, 0.19, z + dz), rot=(PI / 2, 0, 0),
                                 color=IRON_L, segs=6, tone=0.0))
    boards = []
    for i in range(8):
        z = 0.135 + i * 0.218
        edges = [-1.03]
        for _ in range(rnd.randint(1, 2)):
            edges.append(-1.03 + 2.06 * rnd.uniform(0.28, 0.72))
        edges.append(1.03)
        for a, b in zip(edges, edges[1:]):
            if i == 4 and b - a > 0.45:  # one broken plank, sagging half
                mid = (a + b) / 2
                boards.append((a, mid - 0.08, z, WOOD, rnd.uniform(-0.01, 0.01)))
                boards.append((mid + 0.08, b, z - 0.06, WOOD_D, 0.14))
                for k in range(4):  # splinters at the break
                    P.append(kit.cyl("splinter", 0.01, rnd.uniform(0.05, 0.12),
                                     loc=(mid + rnd.uniform(-0.05, 0.05), 0.07, z + rnd.uniform(-0.05, 0.04)),
                                     rot=(PI / 2 + rnd.uniform(-0.4, 0.4), 0, rnd.uniform(0, PI)),
                                     r2=0.001, color=WOOD_L, segs=4, tone=0.05))
                P.append(kit.cyl("pulled_nail", 0.008, 0.05, loc=(mid + 0.03, 0.1, z - 0.02),
                                 rot=(PI / 2 - 0.5, 0, 0.3), color=IRON_L, segs=6, tone=0.0))
            else:
                boards.append((a, b, z, (WOOD, WOOD_L, WOOD_D, "#5c4630")[rnd.randrange(4)],
                               rnd.uniform(-0.012, 0.012)))
    for a, b, z, col, tilt in boards:
        L = b - a
        P.append(kit.box("plank", (L - 0.012, 0.055, 0.19), loc=((a + b) / 2, 0.055, z), rot=(0, tilt, 0),
                         color=col, bev=0.006, segs=2, tone=0.09))
        P += nails([(a + 0.05, 0.085, z + rnd.uniform(-0.03, 0.03)),
                    (b - 0.05, 0.085, z + rnd.uniform(-0.03, 0.03))])
        for _ in range(2):  # grain lines
            P.append(kit.box("grain", (L * rnd.uniform(0.3, 0.8), 0.004, 0.005),
                             loc=((a + b) / 2 + rnd.uniform(-0.1, 0.1), 0.084, z + rnd.uniform(-0.07, 0.07)),
                             color=WOOD_D, tone=0.0))
        if rnd.random() < 0.35:  # knot
            P.append(kit.cyl("knot", 0.02, 0.005, loc=((a + b) / 2 + rnd.uniform(-0.15, 0.15), 0.085,
                                                      z + rnd.uniform(-0.05, 0.05)),
                             rot=(PI / 2, 0, 0), color=WOOD_D, segs=8, tone=0.0))
        if rnd.random() < 0.45:  # crack
            cx = (a + b) / 2 + rnd.uniform(-0.2, 0.2)
            for c in range(3):
                P.append(kit.box("crack", (0.004, 0.004, rnd.uniform(0.04, 0.09)),
                                 loc=(cx + c * 0.006, 0.084, z + rnd.uniform(-0.05, 0.05)),
                                 rot=(0, rnd.uniform(-0.3, 0.3), 0), color="#1c1510", tone=0.0))
    return P


# ---------------------------------------------------------------- 3. vent pipe
def vent_pipe():
    rnd = random.Random(12)
    P = []
    L, R, zc = 4.0, 0.22, -0.55
    secs = [ring_x(20, R + 0.004 * math.sin(i * 0.7), -L / 2 + i * L / 16, 0.0, zc) for i in range(17)]
    P.append(kit.loft("duct", secs, CANVAS, tone=0.07))
    for k in range(8):  # ribbed every 0.5 m
        x = -1.75 + k * 0.5
        path = [Vector((x, 0.228 * math.cos(2 * PI * j / 20), zc + 0.228 * math.sin(2 * PI * j / 20)))
                for j in range(21)]
        P.append(kit.pipe(f"rib{k}", path, 0.012, IRON, segs=6, tone=0.03))
    for sx in (-1, 1):  # end flanges + bolts
        x = sx * 2.0
        path = [Vector((x, 0.235 * math.cos(2 * PI * j / 24), zc + 0.235 * math.sin(2 * PI * j / 24)))
                for j in range(25)]
        P.append(kit.pipe("flange", path, 0.016, IRON_L, segs=6, tone=0.03))
        for j in range(8):
            a = 2 * PI * j / 8
            P.append(kit.cyl_x("flange_bolt", 0.012, 0.024, (x, 0.245 * math.cos(a), zc + 0.245 * math.sin(a)),
                               IRON_L, segs=6, tone=0.0))
    for row in (0.4, 1.9, 3.5, 5.0):  # rivet rows along the seams
        for j in range(16):
            x = -1.9 + j * 0.253
            a = row
            P.append(kit.cyl("rivet", 0.007, 0.008, loc=(x, (R + 0.002) * math.cos(a), zc + (R + 0.002) * math.sin(a)),
                             rot=(a, 0, 0), color=IRON_L, segs=6, tone=0.0))
    for sx in (-1, 1):  # hanger straps (x = +-1.1) up to the ceiling plate
        x = sx * 1.1
        arc = [Vector((x, 0.238 * math.cos(t), zc + 0.238 * math.sin(t)))
               for t in (math.radians(a) for a in range(200, 341, 20))]
        P.append(kit.pipe("strap", arc, 0.014, IRON, segs=4, tone=0.03))
        for sy in (-1, 1):
            P.append(kit.box("strap_up", (0.05, 0.02, 0.47), loc=(x, sy * 0.224, -0.235), color=IRON, tone=0.03))
        P.append(kit.box("ceiling_plate", (0.16, 0.16, 0.02), loc=(x, 0, -0.01), color=IRON_L, tone=0.03))
        for dx in (-0.05, 0.05):
            for dy in (-0.05, 0.05):
                P.append(kit.cyl("plate_bolt", 0.01, 0.012, loc=(x + dx, dy, -0.025), rot=(0, 0, 0),
                                 color=IRON_L, segs=6, tone=0.0))
    for x, a, w, h in ((-0.8, 0.5, 0.34, 0.2), (0.6, 2.4, 0.26, 0.16), (1.5, 4.2, 0.3, 0.18)):  # canvas patches
        y, z = (R + 0.006) * math.cos(a), zc + (R + 0.006) * math.sin(a)
        P.append(kit.box("patch", (w, 0.012, h), loc=(x, y, z), rot=(0, 0, 0), color=CANVAS_L, tone=0.06))
        for k in range(10):  # stitches
            P.append(kit.box("stitch", (0.012, 0.01, 0.008),
                             loc=(x - w / 2 + 0.02 + k * (w - 0.04) / 9, y + 0.007, z + h / 2 * (1 if k % 2 else -1)),
                             color=CANVAS_D, tone=0.0))
    P.append(kit.box("damper", (0.12, 0.02, 0.1), loc=(-0.5, 0.0, zc - R - 0.03), rot=(0.4, 0, 0),
                     color=IRON_L, bev=0.004, segs=2, tone=0.03))
    P.append(kit.cyl("damper_rod", 0.008, 0.2, loc=(-0.5, 0.0, zc - R - 0.1), rot=(PI / 2, 0, 0),
                     color=IRON, segs=6, tone=0.0))
    return P


# ---------------------------------------------------------------- 4. chain
def chain():
    P = []
    eye = [Vector((0.032 * math.cos(2 * PI * k / 12), 0.0, 0.032 * math.sin(2 * PI * k / 12)))
           for k in range(13)]
    P.append(kit.pipe("eye", eye, 0.009, IRON_L, segs=6, tone=0.03))
    n, pitch = 12, 0.105
    for i in range(n):
        cz = -0.135 - i * pitch
        a, b = 0.052, 0.078
        pts = []
        for k in range(13):
            t = 2 * PI * k / 12
            if i % 2:
                pts.append(Vector((0, a * math.cos(t), cz + b * math.sin(t))))
            else:
                pts.append(Vector((a * math.cos(t), 0, cz + b * math.sin(t))))
        P.append(kit.pipe(f"link{i}", pts, 0.016, IRON if i % 3 else IRON_L, segs=6, tone=0.04))
    z0 = -0.135 - (n - 1) * pitch - 0.08
    hook = [Vector((0.0, 0, z0)), Vector((0.012, 0, z0 - 0.05)), Vector((0.04, 0, z0 - 0.085)),
            Vector((0.08, 0, z0 - 0.09)), Vector((0.105, 0, z0 - 0.065)), Vector((0.11, 0, z0 - 0.03)),
            Vector((0.095, 0, z0 + 0.005))]
    P.append(kit.pipe("hook", hook, 0.014, IRON, segs=8, tone=0.04))
    P.append(kit.cyl("hook_tip", 0.014, 0.04, loc=(0.098, 0, z0 + 0.02), rot=(0.3, 0, 0), r2=0.001,
                     color=IRON_L, segs=6, tone=0.03))
    P.append(kit.cyl("collar", 0.021, 0.035, loc=(0, 0, z0 + 0.01), color=IRON_L, segs=10, tone=0.03))
    return P


# ---------------------------------------------------------------- 5. bucket
def bucket():
    rnd = random.Random(77)
    P = []
    segs = 24
    outer = [(0.0, 0.095), (0.02, 0.105), (0.09, 0.118), (0.16, 0.126), (0.22, 0.132)]
    inner = [(0.215, 0.118), (0.10, 0.100), (0.03, 0.082)]
    dents = ((0.6, 0.10, 0.5, 0.018), (2.6, 0.16, 0.4, 0.014), (4.6, 0.06, 0.45, 0.02))
    bm = bmesh.new()
    rows = []
    for z, r in outer + inner:
        row = []
        for k in range(segs):
            a = 2 * PI * k / segs
            rr = r
            for da, dz, rad, depth in dents:
                ang = abs((a - da + PI) % (2 * PI) - PI)
                d = math.hypot(ang * 0.15, z - dz)
                if d < rad:
                    rr -= depth * (1 - d / rad) ** 2
            row.append(bm.verts.new((rr * math.cos(a), rr * math.sin(a), z)))
        rows.append(row)
    for i in range(len(rows) - 1):
        for k in range(segs):
            k2 = (k + 1) % segs
            bm.faces.new((rows[i][k], rows[i][k2], rows[i + 1][k2], rows[i + 1][k]))
    bm.faces.new(tuple(reversed(rows[0])))
    bm.faces.new(tuple(rows[-1]))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))

    def bcol(p):
        if p.z < 0.045:
            return RUST if hash01(p) > 0.5 else "#4a3a30"
        h = hash01(p)
        if h < 0.18:
            return RUST
        return IRON if h < 0.7 else IRON_L

    P.append(mo.paint("bucket", bm, bcol))
    for z, r, tube in ((0.005, 0.097, 0.007), (0.09, 0.12, 0.006), (0.16, 0.128, 0.006), (0.22, 0.133, 0.008)):
        path = [Vector((r * math.cos(2 * PI * k / 24), r * math.sin(2 * PI * k / 24), z)) for k in range(25)]
        P.append(kit.pipe("hoop", path, tube, IRON_L, segs=5, tone=0.03))
    P.append(kit.box("seam", (0.008, 0.012, 0.2), loc=(0.108, 0.0, 0.11), color=IRON_L, tone=0.02))
    for k in range(5):  # seam rivets
        P.append(kit.cyl("seam_rivet", 0.006, 0.01, loc=(0.116, 0.0, 0.03 + k * 0.045), rot=(0, PI / 2, 0),
                         color=IRON_L, segs=6, tone=0.0))
    arc = [Vector((0.14 * math.cos(t), 0.0, 0.215 + 0.18 * math.sin(t)))
           for t in (PI * k / 8 for k in range(9))]
    P.append(kit.pipe("handle", arc, 0.008, IRON_L, segs=5, tone=0.04))
    for sx in (-1, 1):  # handle mounts
        P.append(kit.box("mount", (0.02, 0.05, 0.05), loc=(sx * 0.137, 0, 0.212), color=IRON, tone=0.03))
        P.append(kit.cyl("mount_rivet", 0.008, 0.012, loc=(sx * 0.147, 0, 0.212), rot=(0, PI / 2, 0),
                         color=IRON_L, segs=6, tone=0.0))
    P.append(kit.cyl("sludge", 0.078, 0.006, loc=(0, 0, 0.035), color="#26221c", segs=18, tone=0.02))
    return P


# ---------------------------------------------------------------- 6. puddle
def puddle_mesh(name, rx, ry, cx, cy, n, rnd, top=0.01):
    outline = []
    for k in range(n):
        a = 2 * PI * k / n
        w = 1 + 0.18 * math.sin(3 * a + 1.2) + 0.09 * math.sin(7 * a + 0.4) + rnd.uniform(-0.04, 0.04)
        outline.append((cx + rx * w * math.cos(a), cy + ry * w * math.sin(a)))
    rims = [0.02, 0.48, 0.75, 1.0]
    bm = bmesh.new()
    vs = [[bm.verts.new((x * s, y * s, top)) for x, y in outline] for s in rims]
    for i in range(len(rims) - 1):
        for k in range(n):
            k2 = (k + 1) % n
            bm.faces.new((vs[i][k], vs[i][k2], vs[i + 1][k2], vs[i + 1][k]))
    center = bm.verts.new((cx, cy, top))
    for k in range(n):
        bm.faces.new((vs[-1][k], vs[-1][(k + 1) % n], center))
    vb = [bm.verts.new((x, y, 0.0)) for x, y in outline]
    for k in range(n):
        k2 = (k + 1) % n
        bm.faces.new((vs[0][k], vb[k], vb[k2], vs[0][k2]))
    bm.faces.new(tuple(vb))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))

    def wcol(p):
        d = math.hypot((p.x - cx) / rx, (p.y - cy) / ry)
        band = int(d * 5) % 2
        h = hash01(p)
        if h > 0.93:
            return "#4b5c64"
        return "#2f3b42" if band else "#38464e"

    return mo.paint(name, bm, wcol)


def puddle():
    rnd = random.Random(63)
    P = [puddle_mesh("water", 0.75, 0.5, 0, 0, 28, rnd)]
    P.append(puddle_mesh("water2", 0.28, 0.2, 0.62, -0.34, 20, rnd, top=0.008))
    P.append(puddle_mesh("water3", 0.18, 0.14, -0.58, 0.36, 16, rnd, top=0.007))
    for i in range(9):  # pebbles at the rim
        a = rnd.uniform(0, 2 * PI)
        d = rnd.uniform(0.7, 0.95)
        r = rnd.uniform(0.015, 0.035)
        P.append(mo.blob(f"pebble{i}", Vector((0.75 * d * math.cos(a), 0.5 * d * math.sin(a), 0.008)),
                         r, (C["stone"], C["stone_light"], C["stone_dark"])[i % 3], rnd, 0.5))
    return P


# ---------------------------------------------------------------- 7. small rocks
def dust(name, cx, cy, r, col):
    bm = bmesh.new()
    n = 10
    pts = []
    for k in range(n):
        a = 2 * PI * k / n
        rr = r * (0.7 + 0.3 * math.sin(k * 2.7))
        pts.append(bm.verts.new((cx + rr * math.cos(a), cy + rr * math.sin(a), 0.002)))
    bm.faces.new(pts)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return mo.paint(name, bm, lambda p: col)


def rocks_small():
    rnd = random.Random(84)
    P = []
    for i in range(12):  # fallen rocks, bigger near the middle
        a = rnd.uniform(0, 2 * PI)
        d = 0.75 * math.sqrt(rnd.random())
        s = rnd.uniform(0.05, 0.16) * (1.15 - 0.5 * d)
        size = (s, s * rnd.uniform(0.75, 1.0), s * rnd.uniform(0.55, 0.8))
        P.append(mk.stone(f"rock{i}", (d * math.cos(a), d * math.sin(a), size[2] * 0.55), size, rnd,
                          color=(C["stone"], C["stone_light"], C["stone_dark"])[i % 3], subdiv=2, tone=0.14))
    for i in range(20):  # gravel
        a = rnd.uniform(0, 2 * PI)
        d = 0.75 * math.sqrt(rnd.random())
        P.append(mo.blob(f"gravel{i}", Vector((d * math.cos(a), d * math.sin(a), 0.012)),
                         rnd.uniform(0.018, 0.045),
                         (C["stone"], C["stone_light"], C["stone_dark"])[rnd.randrange(3)],
                         rnd, rnd.uniform(0.35, 0.7)))
    for i in range(8):  # angular chips
        a = rnd.uniform(0, 2 * PI)
        d = 0.75 * math.sqrt(rnd.random())
        P.append(mo.blob(f"chip{i}", Vector((d * math.cos(a), d * math.sin(a), 0.006)),
                         rnd.uniform(0.02, 0.05), STONE[rnd.randrange(3)], rnd, 0.2))
    for i in range(6):  # dust patches
        a = rnd.uniform(0, 2 * PI)
        d = 0.4 * math.sqrt(rnd.random())
        P.append(dust(f"dust{i}", d * math.cos(a), d * math.sin(a), rnd.uniform(0.08, 0.2), "#5f5a53"))
    return P


# ---------------------------------------------------------------- 8. corner brace
def brace():
    rnd = random.Random(19)
    P = []
    HP = 1.6
    P.append(mk.wood("post", (-0.56, 0, HP / 2), (0.15, 0.15, HP), bev=0.014))
    P.append(mk.wood("beam", (-0.02, 0, 1.52), (1.24, 0.15, 0.15), bev=0.014))
    a, b = Vector((-0.5, 0, 0.08)), Vector((0.4, 0, 1.4))
    d = b - a
    th = math.atan2(d.x, d.z)
    P.append(kit.box("diag", (0.13, 0.13, d.length), loc=tuple((a + b) / 2), rot=(0, th, 0),
                     color=WOOD_L, bev=0.012, segs=2, tone=0.09))
    P.append(kit.prism("foot_wedge", [(-0.12, 0.0), (0.12, 0.0), (0.0, 0.17)], lambda y, z: 0.07, WOOD_D,
                       tone=0.07, x0=-0.52))
    for i in range(12):  # adze facets on the timber
        t = rnd.uniform(0.05, 0.95)
        p = a.lerp(b, t)
        P.append(kit.box("adze", (0.05, 0.01, 0.04), loc=(p.x + rnd.uniform(-0.04, 0.04), 0.066, p.z),
                         color=WOOD_D, tone=0.0))
    for t, side in ((0.08, 1), (0.08, -1), (0.5, 1), (0.5, -1), (0.92, 1), (0.92, -1)):  # plates
        p = a.lerp(b, t)
        P.append(kit.box("plate", (0.13, 0.012, 0.18), loc=(p.x, side * 0.072, p.z), rot=(0, th, 0),
                         color=IRON, tone=0.04))
        for dz in (-0.055, 0.055):
            for dx in (-0.04, 0.04):
                off = Vector((dx * math.cos(th) + dz * math.sin(th), 0, -dx * math.sin(th) + dz * math.cos(th)))
                P.append(kit.cyl("bolt", 0.011, 0.014, loc=(p.x + off.x, side * 0.082, p.z + off.z),
                                 rot=(PI / 2, 0, 0), color=IRON_L, segs=8, tone=0.0))
    for z in (0.35, 1.15):  # iron bands around the post
        for i in range(4):
            ang = i * PI / 2
            P.append(kit.box("band", (0.17, 0.02, 0.05), loc=(-0.56 + 0.085 * math.cos(ang), 0.085 * math.sin(ang), z),
                             rot=(0, 0, ang), color=IRON, tone=0.03))
        for dy in (-0.06, 0.06):
            P.append(kit.cyl("band_bolt", 0.01, 0.012, loc=(-0.56, 0.09, z + dy), rot=(PI / 2, 0, 0),
                             color=IRON_L, segs=6, tone=0.0))
    P.append(kit.box("base_plate", (0.24, 0.02, 0.16), loc=(-0.56, 0.08, 0.08), color=IRON, tone=0.04))
    P += nails([(-0.64, 0.095, 0.03), (-0.48, 0.095, 0.13)], IRON_L, r=0.01)
    for i in range(6):  # grain along the diagonal
        t0, t1 = rnd.uniform(0.05, 0.4), rnd.uniform(0.6, 0.95)
        p0, p1 = a.lerp(b, t0), a.lerp(b, t1)
        P.append(kit.tube("grain", p0 + Vector((0, 0.067, 0)), p1 + Vector((0, 0.067, 0)), 0.004,
                          WOOD_D, segs=4, tone=0.0))
    # knee brace from the post to the beam
    ka, kb = Vector((-0.49, 0, 0.55)), Vector((0.12, 0, 1.45))
    kd = kb - ka
    kth = math.atan2(kd.x, kd.z)
    P.append(kit.box("knee", (0.1, 0.1, kd.length), loc=tuple((ka + kb) / 2), rot=(0, kth, 0),
                     color=WOOD, bev=0.01, segs=2, tone=0.09))
    for s in (-1, 1):  # knee end wedges
        P.append(kit.box("knee_wedge", (0.12, 0.09, 0.06), loc=(kb.x - s * 0.02, 0, kb.z - 0.05 + s * 0.02),
                         rot=(0, kth, 0), color=WOOD_D, tone=0.06))
    # iron corner plate at the post / beam joint
    P.append(kit.box("corner_plate", (0.3, 0.02, 0.3), loc=(-0.48, 0.08, 1.45), color=IRON, tone=0.04))
    for dx in (-0.1, 0.1):
        for dz in (-0.1, 0.1):
            P.append(kit.cyl("corner_bolt", 0.011, 0.014, loc=(-0.48 + dx, 0.095, 1.45 + dz),
                             rot=(PI / 2, 0, 0), color=IRON_L, segs=6, tone=0.0))
    # split top end of the diagonal with wedges
    tip = a.lerp(b, 0.95)
    P.append(kit.box("split", (0.012, 0.1, 0.16), loc=(tip.x, 0.0, tip.z), rot=(0, th, 0),
                     color="#2a2018", tone=0.0))
    for s in (-1, 1):
        P.append(kit.box("wedge", (0.03, 0.05, 0.12), loc=(tip.x + s * 0.03, 0, tip.z + 0.02),
                         rot=(0, th + s * 0.1, 0), color=WOOD_D, tone=0.06))
    for x in (-0.5, 0.45):  # iron bands around the beam
        P.append(kit.box("beam_band", (0.06, 0.17, 0.17), loc=(x, 0, 1.52), color=IRON, tone=0.03))
        for dy in (-0.06, 0.06):
            P.append(kit.cyl("beam_bolt", 0.01, 0.012, loc=(x, 0.09, 1.52 + dy), rot=(PI / 2, 0, 0),
                             color=IRON_L, segs=6, tone=0.0))
    P.append(kit.cyl("pin", 0.014, 0.2, loc=(0.44, 0, 1.46), rot=(0, PI / 2, 0), color=IRON_L, segs=8, tone=0.0))
    for dz in (-0.05, 0.05):
        P.append(kit.cyl("pin_cap", 0.02, 0.012, loc=(0.5, 0, 1.46 + dz), rot=(0, PI / 2, 0),
                         color=IRON, segs=8, tone=0.0))
    P.append(mk.stone("foot_stone", (0.42, 0.18, 0.05), (0.16, 0.12, 0.09), rnd,
                      color=C["stone_dark"], subdiv=1, jitter=0.25, tone=0.14))
    return P


# ---------------------------------------------------------------- 9. floor lantern
def lantern():
    rnd = random.Random(9)
    P = []
    segs = 22
    P.append(kit.cyl("foot", 0.085, 0.018, loc=(0, 0, 0.009), color=IRON, segs=segs, tone=0.03))
    P.append(kit.cyl("foot2", 0.07, 0.012, loc=(0, 0, 0.024), color=IRON_L, segs=segs, tone=0.03))
    tank = [ring_z(segs, r, z) for z, r in ((0.03, 0.075), (0.05, 0.086), (0.08, 0.086),
                                            (0.11, 0.07), (0.13, 0.05))]
    P.append(kit.loft("tank", tank, IRON, tone=0.05))
    P.append(kit.cyl("collar", 0.05, 0.02, loc=(0, 0, 0.14), color=IRON_L, segs=segs, tone=0.03))
    P.append(kit.cyl("burner", 0.038, 0.03, loc=(0, 0, 0.155), color=IRON, segs=14, tone=0.03))
    P.append(kit.cyl("knob", 0.02, 0.016, loc=(0.05, 0, 0.125), rot=(PI / 2, 0, 0), color=IRON_L, segs=10, tone=0.02))
    for k in range(8):  # knurled wheel
        ang = 2 * PI * k / 8
        P.append(kit.box("tooth", (0.006, 0.01, 0.006),
                         loc=(0.05 + 0.019 * math.sin(ang), 0.008, 0.125 + 0.019 * math.cos(ang)),
                         color=IRON_L, tone=0.0))
    glass = [ring_z(20, r, z) for z, r in ((0.165, 0.04), (0.18, 0.052), (0.22, 0.056),
                                          (0.26, 0.046), (0.285, 0.03))]
    P.append(kit.loft("glass", glass, "#e8c87a", tone=0.02))
    P.append(kit.box("glass_crack", (0.004, 0.004, 0.07), loc=(0.045, 0.03, 0.21), rot=(0.2, 0.4, 0.3),
                     color="#8a7440", tone=0.0))
    for k in range(6):  # cage guards
        ang = PI / 6 + k * PI / 3
        pts = [Vector((r * math.cos(ang), r * math.sin(ang), z))
               for z, r in ((0.155, 0.045), (0.18, 0.056), (0.22, 0.06), (0.26, 0.05), (0.288, 0.034))]
        P.append(kit.pipe(f"guard{k}", pts, 0.005, IRON, segs=4, tone=0.03))
    for z, r in ((0.16, 0.045), (0.22, 0.06), (0.288, 0.034)):
        path = [Vector((r * math.cos(2 * PI * k / 16), r * math.sin(2 * PI * k / 16), z)) for k in range(17)]
        P.append(kit.pipe("cage_ring", path, 0.005, IRON, segs=4, tone=0.03))
    hood = [ring_z(16, r, z) for z, r in ((0.288, 0.042), (0.302, 0.048), (0.318, 0.025), (0.322, 0.012))]
    P.append(kit.loft("hood", hood, IRON, tone=0.04))
    P.append(kit.cyl("chimney", 0.022, 0.02, loc=(0, 0, 0.33), color=IRON_L, segs=12, tone=0.03))
    for k in range(6):  # vent slits
        ang = 2 * PI * k / 6
        P.append(kit.box("slit", (0.012, 0.004, 0.008),
                         loc=(0.03 * math.cos(ang), 0.03 * math.sin(ang), 0.312), color="#161514", tone=0.0))
    arc = [Vector((0.055 * math.cos(t), 0.0, 0.3 + 0.115 * math.sin(t))) for t in (PI * k / 8 for k in range(9))]
    P.append(kit.pipe("bail", arc, 0.006, IRON_L, segs=4, tone=0.03))
    top = [Vector((0.014 * math.cos(2 * PI * k / 10), 0.0, 0.415 + 0.014 * math.sin(2 * PI * k / 10)))
           for k in range(11)]
    P.append(kit.pipe("bail_ring", top, 0.004, IRON, segs=4, tone=0.03))
    for sx in (-1, 1):  # bail pivots
        P.append(kit.cyl("pivot", 0.012, 0.014, loc=(sx * 0.055, 0, 0.3), rot=(0, PI / 2, 0), color=IRON_L,
                         segs=8, tone=0.0))
    for k in range(14):  # rivets on the tank
        ang = 2 * PI * k / 14
        z = 0.05 if k % 2 else 0.085
        P.append(kit.cyl("rivet", 0.006, 0.008, loc=(0.087 * math.cos(ang), 0.087 * math.sin(ang), z),
                         rot=(ang, 0, 0), color=IRON_L, segs=6, tone=0.0))
    P.append(kit.cyl("filler", 0.016, 0.014, loc=(0.05, 0.0, 0.105), rot=(0.5, 0, 0), color=IRON_L, segs=8, tone=0.03))
    P.append(kit.box("filler_handle", (0.03, 0.008, 0.006), loc=(0.05, 0.0, 0.114), rot=(0, 0.5, 0),
                     color=IRON, tone=0.03))
    for k in range(3):  # short cap chain
        cz = 0.125 + k * 0.012
        pts = [Vector((0.05 + 0.008 * math.cos(2 * PI * j / 8), 0.006 * math.sin(2 * PI * j / 8), cz))
               for j in range(9)]
        P.append(kit.pipe(f"cap_link{k}", pts, 0.0025, IRON_L, segs=4, tone=0.0))
    return P


# ---------------------------------------------------------------- run
FRONT = ("front", (0.2, 1, 0.25), dict(size=900, lens=50, margin=1.0))
Q34 = ("q34", (0.8, 1, 0.5), dict(size=900, lens=50, margin=1.0))

MODELS = [
    ("mine_stalactites", stalactites, [("front", (0.2, 1, -0.3), dict(size=900, lens=45, margin=1.0)),
                                       ("q34", (0.8, 1, -0.12), dict(size=900, lens=45, margin=1.0))]),
    ("mine_lagging", lagging, [("front", (0.02, 1, 0.08), dict(size=900, lens=50, margin=1.0)),
                               ("q34", (0.85, 1, 0.35), dict(size=900, lens=50, margin=1.0))]),
    ("mine_vent_pipe", vent_pipe, [("side", (0, 1, 0.12), dict(size=1100, lens=50, margin=1.0)),
                                   ("q34", (0.45, 1, 0.4), dict(size=900, lens=50, margin=1.0))]),
    ("mine_chain", chain, [("front", (0.1, 1, 0.02), dict(size=900, lens=50, margin=1.0)),
                           ("hook", (0.4, 1, 0.15), dict(size=800, lens=60, target=((0, 0, -1.32), 0.3)))]),
    ("mine_bucket", bucket, [FRONT, Q34]),
    ("mine_puddle", puddle, [("top", (0.25, 0.55, 1.0), dict(size=900, lens=50, margin=1.0)),
                             ("q34", (0.6, 1, 0.45), dict(size=900, lens=50, margin=1.0))]),
    ("mine_rocks_small", rocks_small, [("q34", (0.8, 1, 0.55), dict(size=900, lens=50, margin=1.0)),
                                       ("top", (0.2, 0.4, 1.0), dict(size=900, lens=50, margin=1.0))]),
    ("mine_brace", brace, [("front", (0.15, 1, 0.12), dict(size=900, lens=50, margin=1.0)),
                           ("q34", (0.9, 1, 0.4), dict(size=900, lens=50, margin=1.0))]),
    ("mine_lantern_floor", lantern, [("front", (0.3, 1, 0.2), dict(size=900, lens=50, margin=1.0)),
                                    ("close", (0.35, 1, 0.25), dict(size=800, lens=60, target=((0, 0, 0.17), 0.2)))]),
]

BUDGET = {  # tris from the task file (min, max)
    "mine_stalactites": (6000, 12000), "mine_lagging": (4000, 8000), "mine_vent_pipe": (4000, 8000),
    "mine_chain": (2000, 5000), "mine_bucket": (1500, 3000), "mine_puddle": (1000, 3000),
    "mine_rocks_small": (4000, 8000), "mine_brace": (2000, 4000), "mine_lantern_floor": (2000, 4000),
}


def run(name, parts, views):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj])
    for suffix, view, kw in views:
        kit.render(os.path.join(SHOTS, f"{name}_{suffix}.png"), [obj], view=view, **kw)
    lo, hi = BUDGET[name]
    verdict = "OK" if lo <= tris <= hi else f"OUTSIDE {lo}-{hi}"
    print(f"DETAIL {name}: {tris} tris [{verdict}]")
    return tris


def main():
    only = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for name, fn, views in MODELS:
        if only and name not in only:
            continue
        kit.reset()
        run(name, fn(), views)


if __name__ == "__main__":
    main()
