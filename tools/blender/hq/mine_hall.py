"""Mine big-hall set pieces (MINE-8D): hoist, office shack, ore chute, walkway, stairs,
generator, elevator cage and sorting table.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/mine_hall.py
     (add `-- mine_walkway mine_stairs` to rebuild only some models)
Outputs: assets/models/mine/mine_<name>.glb, previews assets/models/_previews/mine_<name>_*.png.

Style/helpers copied from mine_clutter.py, mine_structure.py and mine_kit.py.
Origins: floor at the base centre, metres, +Z up. Fronts face +Y in Blender (the pack turns
+Y into game -Z; see rotland/src/mine/props.rs world_place and AGENTS.md rule 7). The MINE-8D
task text said "-Y", but every existing mine script and the placement yaw use +Y, so +Y it is.
Clutter-style: no authored colliders (the integrator can use dress.solidBox for big props).
"""
import math
import os
import random
import sys

from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402
import mine_kit as mk  # noqa: E402
from mine_kit import C, PI  # noqa: E402

OUT = mk.OUT
SHOTS = mk.SHOTS

IRON, IRON_L, BOLT, RUST = C["iron"], C["iron_light"], C["bolt"], C["rust"]
WOOD, WOOD_D, WOOD_L, WOOD_G, BOARD = (
    C["timber"], C["timber_dark"], C["timber_light"], C["timber_grey"], C["board"])
STEEL, STEEL_D, STEEL_L, RIVET = C["steel"], C["steel_dark"], C["steel_light"], C["rivet"]
STONE, STONE_L, STONE_D = C["stone"], C["stone_light"], C["stone_dark"]
CABLE, BULB, WHEEL, RAIL, LETTER = C["cable"], C["bulb"], C["wheel"], C["rail"], C["letter"]
GLASS, TIN, BRASS, GAUGE, OLD_PAINT = "#a9c2c6", "#878b90", "#c9a23c", "#e9e2c8", "#5c6650"
ORE_PAL = [C["ore_coal"], C["ore_iron"], C["ore_copper"], C["ore_gold"], C["ore_quartz"], STONE]


# ---------------------------------------------------------------- helpers
def beam(name, p0, p1, w, color, d=None, bev=0.015, tone=0.08, across=None):
    """Square/rectangular timber or iron member from p0 to p1.

    The long axis (local Z) runs p0->p1; `w` is the width along the projected `across`
    direction (default world X, or Y when the member runs near X), and `d` is the other
    cross dimension (the lateral/up normal). Round logs can use kit.tube instead.
    """
    a, b = Vector(p0), Vector(p1)
    delta = b - a
    length = delta.length
    if length < 1e-5:
        return None
    axis = delta / length
    if across is not None:
        ref = Vector(across)
    else:
        ref = Vector((1, 0, 0)) if abs(axis.x) < 0.9 else Vector((0, 1, 0))
    wdir = ref - axis * ref.dot(axis)
    if wdir.length < 1e-4:
        ref = Vector((0, 0, 1)) if abs(axis.z) < 0.9 else Vector((1, 0, 0))
        wdir = ref - axis * ref.dot(axis)
    wdir.normalize()
    ddir = axis.cross(wdir).normalized()
    rot = Matrix((wdir, ddir, axis)).transposed().to_4x4().to_quaternion()
    obj = kit.box(name, (w, d if d is not None else w, length), loc=(a + b) / 2,
                  color=color, bev=bev, segs=2, tone=tone)
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = rot
    return obj


def post(name, x, y, z0, z1, w, color=WOOD_D, d=None, bev=0.012):
    return beam(name, (x, y, z0), (x, y, z1), w, color, d=d, bev=bev)


def hoop(cx, cy, z, r, tube_r, color, segs=24, tone=0.03):
    """Horizontal closed ring in the XY plane at height z."""
    pts = [(cx + r * math.cos(2 * PI * i / segs), cy + r * math.sin(2 * PI * i / segs), z)
           for i in range(segs + 1)]
    return kit.pipe("hoop", pts, tube_r, color, segs=6, tone=tone)


def vring_x(cx, cy, cz, r, tube_r, color, segs=28, tone=0.03):
    """Vertical ring whose axis is X (rim lies in the YZ plane)."""
    pts = [(cx, cy + r * math.cos(2 * PI * i / segs), cz + r * math.sin(2 * PI * i / segs))
           for i in range(segs + 1)]
    return kit.pipe("vring", pts, tube_r, color, segs=8, tone=tone)


def vring_y(cx, cy, cz, r, tube_r, color, segs=28, tone=0.03):
    """Vertical ring whose axis is Y (rim lies in the XZ plane)."""
    pts = [(cx + r * math.cos(2 * PI * i / segs), cy, cz + r * math.sin(2 * PI * i / segs))
           for i in range(segs + 1)]
    return kit.pipe("vring", pts, tube_r, color, segs=8, tone=tone)


def pivot_rotate(objs, pivot, rot):
    """Rotate already-placed objects about an arbitrary pivot point by a 4x4 rotation Matrix."""
    pv = Vector(pivot)
    m = Matrix.Translation(pv) @ rot @ Matrix.Translation(-pv)
    for o in objs:
        o.matrix_world = m @ o.matrix_world
    return objs


def ore_rock(name, pos, r, rnd, color=None, subdiv=1):
    return mk.stone(name, pos, (r, r * 0.85, r * 0.75), rnd,
                    color=color or rnd.choice(ORE_PAL), subdiv=subdiv, jitter=0.25, tone=0.12)


def bolt(pos, axis="y", r=0.014, depth=0.02, color=BOLT):
    return mk.bolt("bolt", pos, axis, r=r, depth=depth, color=color)


def nail(pos, axis="z", r=0.008):
    return mk.bolt("nail", pos, axis, r=r, depth=0.012, color=IRON_L)


def wood_pick(rnd):
    return rnd.choices([WOOD, WOOD_L, WOOD_G, BOARD], weights=[5, 4, 1, 2])[0]


# ---------------------------------------------------------------- 4. walkway
def walkway():
    rnd = random.Random(81)
    P = []
    half_l, half_w, deck_z = 2.0, 0.5, 1.2
    # two long stringers under the deck
    for sy in (-1, 1):
        y = sy * 0.42
        P.append(beam("stringer", (-half_l, y, 1.05), (half_l, y, 1.05), 0.12, WOOD_D, d=0.18))
    # deck planks across the width, slightly uneven tone/height
    n = 23
    for i in range(n):
        x = -half_l + 0.09 + i * (2 * half_l - 0.18) / (n - 1)
        col = wood_pick(rnd)
        z = deck_z - 0.025 + rnd.uniform(-0.004, 0.004)
        P.append(kit.box("deck", (0.165, 1.0, 0.05), loc=(x, 0, z), color=col,
                         bev=0.008, segs=2, tone=0.1))
        for sy in (-1, 1):
            P.append(nail((x, sy * 0.4, deck_z + 0.002), "z"))
        if i in (4, 13, 19):  # a dark crack or two along the grain
            P.append(kit.box("crack", (0.012, 0.5, 0.006), loc=(x + 0.03, 0.05, deck_z + 0.004),
                             color=WOOD_D, tone=0.0))
    # posts: support the deck and continue up to the handrail, both sides
    xs = [-2.0, -0.67, 0.67, 2.0]
    for sy in (-1, 1):
        y = sy * 0.47
        for x in xs:
            P.append(post("post", x, y, 0.0, 2.05, 0.09, WOOD_D))
            P.append(kit.box("foot", (0.2, 0.2, 0.05), loc=(x, y, 0.025), color=WOOD, bev=0.006))
            for z in (1.05, 1.55, 2.0):
                P.append(bolt((x, y + sy * 0.05, z), "y", r=0.012))
        # top + mid handrails
        P.append(beam("toprail", (-half_l, y, 2.0), (half_l, y, 2.0), 0.07, WOOD_L, d=0.09))
        P.append(beam("midrail", (-half_l, y, 1.55), (half_l, y, 1.55), 0.05, WOOD, d=0.06))
        # diagonal braces below the deck, one per bay
        for i in range(len(xs) - 1):
            x0, x1 = xs[i], xs[i + 1]
            if (i + (1 if sy > 0 else 0)) % 2 == 0:
                p0, p1 = (x0 + 0.05, y, 0.25), (x1 - 0.05, y, 0.98)
            else:
                p0, p1 = (x0 + 0.05, y, 0.98), (x1 - 0.05, y, 0.25)
            P.append(beam("brace", p0, p1, 0.09, WOOD, d=0.035, bev=0.008))
    # kick boards + cap rails along the deck edges
    for sy in (-1, 1):
        y = sy * 0.47
        P.append(beam("kick", (-half_l, sy * 0.5, 1.27), (half_l, sy * 0.5, 1.27),
                      0.04, WOOD_D, d=0.12, bev=0.006))
        P.append(beam("caprail", (-half_l, y, 2.06), (half_l, y, 2.06),
                      0.14, WOOD_L, d=0.03, bev=0.006))
    # cross ties between the two stringers under the deck
    for x in xs:
        P.append(beam("tiew", (x, -0.42, 1.0), (x, 0.42, 1.0), 0.08, WOOD_D, d=0.1))
        for sy in (-1, 1):
            P.append(bolt((x, sy * 0.46, 1.0), "y", r=0.012))
    return P


# ---------------------------------------------------------------- 5. stairs
def stairs():
    rnd = random.Random(87)
    P = []
    n, rise, tread, width = 12, 0.2, 0.26, 1.0
    y_start = 1.5
    y_top = y_start - (n - 1) * tread          # -1.36
    z_top = n * rise                            # 2.4
    # treads + open risers
    for i in range(n):
        y = y_start - i * tread
        z = (i + 1) * rise
        col = wood_pick(rnd)
        P.append(kit.box("tread", (width, 0.28, 0.05), loc=(0, y, z - 0.025), color=col,
                         bev=0.008, segs=2, tone=0.1))
        if i < n - 1:  # riser board between this tread and the next up
            ry = y - tread / 2
            P.append(kit.box("riser", (width - 0.08, 0.02, rise - 0.02),
                             loc=(0, ry, z + rise / 2), color=WOOD_D, tone=0.08))
            for sx in (-1, 1):
                P.append(nail((sx * 0.3, ry + 0.012, z + rise / 2), "y", r=0.007))
        for sx in (-1, 1):
            P.append(nail((sx * 0.38, y, z + 0.002), "z"))
    # two sloped stringers under the treads
    for sx in (-1, 1):
        x = sx * 0.42
        P.append(beam("stringer", (x, y_start + 0.14, 0.06), (x, y_top - 0.12, z_top - 0.06),
                      0.12, WOOD_D, d=0.22, bev=0.012))
    # bottom foot beam
    P.append(beam("footbeam", (-0.5, y_start + 0.14, 0.06), (0.5, y_start + 0.14, 0.06),
                  0.12, WOOD_D, d=0.12))
    # top landing + support posts (so the flight does not end in mid air)
    land_y0, land_y1 = y_top, y_top - 0.55
    for sx in (-1, 1):
        x = sx * 0.5
        P.append(post("toppost", x, land_y1 + 0.08, 0.0, z_top + 0.95, 0.09, WOOD_D))
    P.append(beam("landbeam", (-0.5, land_y1 + 0.08, z_top - 0.08), (0.5, land_y1 + 0.08, z_top - 0.08),
                  0.12, WOOD_D, d=0.16))
    for j in range(4):
        y = land_y0 - 0.08 - j * 0.14
        P.append(kit.box("landing", (width, 0.13, 0.05), loc=(0, y, z_top - 0.025),
                         color=wood_pick(rnd), bev=0.008, tone=0.1))
    # cross ties between the stringers under the flight
    for i in (1, 3, 5, 7, 9):
        y = y_start - i * tread
        z = (i + 1) * rise - 0.14
        P.append(beam("stie", (-0.42, y, z), (0.42, y, z), 0.06, WOOD_D, d=0.08, bev=0.008))
    # handrails both sides: sloped top + mid rails, vertical posts, level landing extension
    post_is = [0, 3, 6, 9, 11]
    for sx in (-1, 1):
        x = sx * 0.5
        rail_pts = []
        for i in post_is:
            y = y_start - i * tread
            z = (i + 1) * rise
            P.append(post("railpost", x, y, z - 0.02, z + 0.9, 0.05, WOOD_L, bev=0.008))
            for dz in (0.1, 0.55):
                P.append(bolt((x + sx * 0.03, y, z + dz), "x", r=0.01))
            rail_pts.append((x, y, z + 0.9))
        P.append(beam("handrail", rail_pts[0], rail_pts[-1], 0.06, WOOD_L, d=0.08, bev=0.01))
        mid0 = (rail_pts[0][0], rail_pts[0][1], rail_pts[0][2] - 0.45)
        mid1 = (rail_pts[-1][0], rail_pts[-1][1], rail_pts[-1][2] - 0.45)
        P.append(beam("midrail", mid0, mid1, 0.045, WOOD, d=0.06, bev=0.008))
        # level guard along the landing side, joining the back newel post
        P.append(beam("landrail", rail_pts[-1], (x, land_y1 + 0.08, z_top + 0.9),
                      0.06, WOOD_L, d=0.08, bev=0.01))
        # bottom newel down to the floor
        P.append(post("newel_b", x, y_start + 0.05, 0.0, 1.15, 0.07, WOOD_D))
    return P


# ---------------------------------------------------------------- 7. cage
def cage():
    rnd = random.Random(97)
    P = []
    h, half = 2.4, 0.78
    # floor plate + heavy base channels + tread strips
    P.append(kit.box("floor", (1.6, 1.6, 0.08), loc=(0, 0, 0.08), color=STEEL_D, bev=0.01, segs=2, tone=0.05))
    for sx in (-1, 1):
        P.append(beam("basech", (sx * 0.78, -0.8, 0.14), (sx * 0.78, 0.8, 0.14), 0.08, IRON, d=0.1))
        P.append(beam("basech", (-0.8, sx * 0.78, 0.14), (0.8, sx * 0.78, 0.14), 0.08, IRON, d=0.1))
    for i in range(7):
        P.append(kit.box("treadstrip", (1.4, 0.03, 0.012), loc=(0, -0.6 + i * 0.2, 0.126),
                         color=STEEL_L, tone=0.03))
    # corner posts + top/bottom perimeter frame
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(beam("cpost", (sx * half, sy * half, 0.12), (sx * half, sy * half, h),
                          0.07, STEEL_D, d=0.07, bev=0.008))
    for z in (0.2, h):
        P.append(beam("frame", (-half, -half, z), (half, -half, z), 0.07, IRON, d=0.07))
        P.append(beam("frame", (-half, half, z), (half, half, z), 0.07, IRON, d=0.07))
        P.append(beam("frame", (-half, -half, z), (-half, half, z), 0.07, IRON, d=0.07))
        P.append(beam("frame", (half, -half, z), (half, half, z), 0.07, IRON, d=0.07))

    def mesh_side(fixed, axis_fixed, u0, u1, z0, z1, spacing=0.18):
        out = []
        spacing = 0.15
        nv = max(int((u1 - u0) / spacing), 1)
        for k in range(nv + 1):
            u = u0 + (u1 - u0) * k / nv
            p0 = (fixed, u, z0) if axis_fixed == "x" else (u, fixed, z0)
            p1 = (fixed, u, z1) if axis_fixed == "x" else (u, fixed, z1)
            out.append(kit.tube("wire", p0, p1, 0.008, STEEL_L, segs=6, tone=0.02))
        nh = max(int((z1 - z0) / 0.18), 1)
        for k in range(nh + 1):
            z = z0 + (z1 - z0) * k / nh
            p0 = (fixed, u0, z) if axis_fixed == "x" else (u0, fixed, z)
            p1 = (fixed, u1, z) if axis_fixed == "x" else (u1, fixed, z)
            out.append(kit.tube("wire", p0, p1, 0.008, STEEL_L, segs=6, tone=0.02))
        return out

    P += mesh_side(-half, "x", -half, half, 0.22, h - 0.1)
    P += mesh_side(half, "x", -half, half, 0.22, h - 0.1)
    P += mesh_side(-half, "y", -half, half, 0.22, h - 0.1)
    # front (+Y): sliding gate track + bottom guide, track extends right so the gate can park open
    P.append(beam("track", (-0.85, 0.84, 2.36), (1.2, 0.84, 2.36), 0.09, IRON_L, d=0.12, bev=0.008))
    P.append(beam("guide", (-0.8, 0.83, 0.18), (0.8, 0.83, 0.18), 0.05, IRON, d=0.06))
    # gate leaf, slid ~0.3 m to the right: left edge open (entrance), right end parked past the post
    sh, gy = 0.0, 0.85
    gx0, gx1, gz0, gz1 = -0.78 + sh, 0.78 + sh, 0.24, 2.28
    P.append(beam("gstile", (gx0, gy, gz0), (gx0, gy, gz1), 0.05, STEEL, d=0.05))
    P.append(beam("gstile", (gx1, gy, gz0), (gx1, gy, gz1), 0.05, STEEL, d=0.05))
    P.append(beam("grail", (gx0, gy, gz0), (gx1, gy, gz0), 0.05, STEEL, d=0.05))
    P.append(beam("grail", (gx0, gy, gz1), (gx1, gy, gz1), 0.05, STEEL, d=0.05))
    for k in range(6):
        x = gx0 + (gx1 - gx0) * k / 5
        P.append(kit.tube("gwire", (x, gy, gz0), (x, gy, gz1), 0.008, STEEL_L, segs=6))
    for k in range(10):
        z = gz0 + (gz1 - gz0) * k / 9
        P.append(kit.tube("gwire", (gx0, gy, z), (gx1, gy, z), 0.008, STEEL_L, segs=6))
    for x in (gx0 + 0.12, gx1 - 0.12):  # hangers + rollers on the track
        P.append(beam("hanger", (x, gy, gz1), (x, gy, 2.4), 0.03, IRON_L, d=0.03))
        P.append(kit.cyl("roller", 0.05, 0.045, loc=(x, 0.84, 2.4), rot=(PI / 2, 0, 0),
                         color=STEEL_D, segs=12, tone=0.03))
    P.append(kit.tube("handle", (gx0 + 0.07, gy + 0.07, 1.0), (gx0 + 0.07, gy + 0.07, 1.38),
                      0.018, IRON_L, segs=10))
    P.append(beam("latch", (gx0, gy, 0.55), (gx0 + 0.16, gy, 0.55), 0.03, IRON_L, d=0.03))
    # roof cross + 4 bridle bars to the suspension apex
    P.append(beam("cross", (-0.7, -0.7, h), (0.7, 0.7, h), 0.06, IRON, d=0.06))
    P.append(beam("cross", (-0.7, 0.7, h), (0.7, -0.7, h), 0.06, IRON, d=0.06))
    apex = (0, 0, 2.62)
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(beam("bridle", (sx * 0.68, sy * 0.68, h + 0.02), apex, 0.045, STEEL_D, d=0.045))
    # top suspension: apex plate, neck, heavy lifting eye and cross pin (cable hook point)
    P.append(kit.box("apexplate", (0.24, 0.24, 0.04), loc=(0, 0, 2.6), color=STEEL_D, bev=0.008))
    P.append(kit.cyl("neck", 0.05, 0.18, loc=(0, 0, 2.69), color=IRON_L, segs=12, tone=0.04))
    P.append(vring_y(0, 0, 2.84, 0.15, 0.035, IRON_L, segs=28))
    P.append(kit.cyl("crosspin", 0.03, 0.36, loc=(0, 0, 2.68), rot=(PI / 2, 0, 0),
                     color=BOLT, segs=12, tone=0.03))
    # toe / kick plates around the floor
    for sy in (-1, 1):
        P.append(kit.box("toe", (1.56, 0.03, 0.16), loc=(0, sy * 0.78, 0.26), color=STEEL_D, bev=0.006))
    for sx in (-1, 1):
        P.append(kit.box("toe", (0.03, 1.56, 0.16), loc=(sx * 0.78, 0, 0.26), color=STEEL_D, bev=0.006))
    # rivet rows: base + top frame beams, all four corner posts, gate, track
    for s in (-1, 1):
        for t in (-0.6, -0.3, 0.0, 0.3, 0.6):
            P.append(kit.cyl("rivet", 0.013, 0.02, loc=(t, s * 0.85, 0.14),
                             rot=(PI / 2, 0, 0), color=RIVET, segs=8, tone=0.0))
            P.append(kit.cyl("rivet", 0.013, 0.02, loc=(s * 0.85, t, 0.14),
                             rot=(0, PI / 2, 0), color=RIVET, segs=8, tone=0.0))
            P.append(kit.cyl("rivet", 0.013, 0.02, loc=(t, s * 0.82, 2.4),
                             rot=(PI / 2, 0, 0), color=RIVET, segs=8, tone=0.0))
            P.append(kit.cyl("rivet", 0.013, 0.02, loc=(s * 0.82, t, 2.4),
                             rot=(0, PI / 2, 0), color=RIVET, segs=8, tone=0.0))
    for sx in (-1, 1):
        for sy in (-1, 1):
            for z in (0.4, 0.8, 1.2, 1.6, 2.0, 2.3):
                P.append(kit.cyl("rivet", 0.013, 0.02, loc=(sx * 0.82, sy * 0.78, z),
                                 rot=(0, PI / 2, 0), color=RIVET, segs=8, tone=0.0))
                P.append(kit.cyl("rivet", 0.013, 0.02, loc=(sx * 0.78, sy * 0.82, z),
                                 rot=(PI / 2, 0, 0), color=RIVET, segs=8, tone=0.0))
    for x in (-0.78, 0.78):
        for z in (0.3, 0.7, 1.1, 1.5, 1.9, 2.25):
            P.append(kit.cyl("grivet", 0.011, 0.02, loc=(x, 0.89, z),
                             rot=(PI / 2, 0, 0), color=RIVET, segs=8, tone=0.0))
    for x in (-0.6, -0.2, 0.2, 0.6, 1.0):
        P.append(kit.cyl("trackbolt", 0.014, 0.02, loc=(x, 0.84, 2.45), color=BOLT, segs=8, tone=0.0))
    for _ in range(70):
        x = rnd.uniform(-0.7, 0.7)
        P.append(kit.cyl("fbolt", 0.011, 0.012, loc=(x, rnd.uniform(-0.7, 0.7), 0.13),
                         color=BOLT, segs=8, tone=0.0))
    return P


# ---------------------------------------------------------------- 3. ore chute
def ore_chute():
    rnd = random.Random(101)
    P = []
    H = Vector((0, -1.35, 2.0))     # high loading end (back, -Y)
    L = Vector((0, 1.35, 0.78))     # low discharge end (front, +Y)
    u = (L - H).normalized()        # down-slope direction
    n = Vector((1, 0, 0)).cross(u).normalized()  # up normal out of the trough floor
    if n.z < 0:
        n = -n

    def floor_z(y):
        t = (y - H.y) / (L.y - H.y)
        return H.z + t * (L.z - H.z)

    # trough: floor + two side boards, iron-lined
    P.append(beam("chfloor", H, L, 0.6, WOOD, d=0.05, bev=0.01))
    for sx in (-1, 1):
        off = Vector((sx * 0.30, 0, 0)) + n * 0.17
        P.append(beam("chside", H + off, L + off, 0.045, WOOD_L, d=0.34, bev=0.008))
        loff = Vector((sx * 0.272, 0, 0)) + n * 0.17
        P.append(beam("chliner", H + loff + n * 0.0, L + loff, 0.012, STEEL, d=0.28, bev=0.004, tone=0.04))
    P.append(beam("chironfloor", H + n * 0.035, L + n * 0.035, 0.5, STEEL_D, d=0.012, bev=0.003, tone=0.04))
    # external clamp straps + bolts along the trough
    for k in range(6):
        y = -1.15 + k * 0.46
        zf = floor_z(y)
        c = Vector((0, y, zf))
        for sx in (-1, 1):
            p0 = c + Vector((sx * 0.335, 0, 0)) + n * 0.02
            p1 = c + Vector((sx * 0.335, 0, 0)) + n * 0.34
            P.append(beam("clamp", p0, p1, 0.03, IRON, d=0.05, bev=0.004))
            P.append(bolt((sx * 0.35, y, zf + 0.12), "x", r=0.012))
            P.append(bolt((sx * 0.35, y, zf + 0.28), "x", r=0.012))
    # support bents: vertical legs + crossbeam + feet, longitudinal braces
    stations = [-1.2, 0.0, 1.1]
    for y in stations:
        zf = floor_z(y)
        under = zf - 0.08
        for sx in (-1, 1):
            x = sx * 0.26
            P.append(post("chleg", x, y, 0.0, under, 0.09, WOOD_D))
            P.append(kit.box("chfoot", (0.2, 0.2, 0.05), loc=(x, y, 0.025), color=WOOD, bev=0.006))
            P.append(bolt((x + sx * 0.05, y, under - 0.1), "x", r=0.012))
        P.append(beam("chcross", (-0.32, y, under), (0.32, y, under), 0.1, WOOD_D, d=0.12))
    for sx in (-1, 1):
        x = sx * 0.26
        for a, b in zip(stations[:-1], stations[1:]):
            P.append(beam("chbrace", (x, a, floor_z(a) - 0.14), (x, b, floor_z(b) - 0.14),
                          0.06, WOOD, d=0.08, bev=0.008))
    # discharge gate across the low end + pivot shaft + long side lever with grip
    yg = 1.12
    zf = floor_z(yg)
    gc = Vector((0, yg, zf))
    P.append(beam("gate", gc + n * 0.04, gc + n * 0.34, 0.55, IRON_L, d=0.02, bev=0.005, tone=0.04))
    top = gc + n * 0.34
    P.append(kit.tube("gateshaft", (-0.42, top.y, top.z), (0.42, top.y, top.z), 0.025, IRON, segs=12))
    P.append(kit.cyl_x("gatehub", 0.06, 0.08, (0.42, top.y, top.z), IRON_L, segs=16, tone=0.04))
    lever_end = Vector((0.92, top.y + 0.18, top.z + 0.42))
    P.append(beam("lever", (0.42, top.y, top.z), lever_end, 0.035, IRON_L, d=0.035, bev=0.006))
    grip0 = lever_end - Vector((0.1, 0.036, 0.084))
    P.append(kit.tube("grip", grip0, lever_end + Vector((0.04, 0.014, 0.034)), 0.032, WOOD_L, segs=10, tone=0.06))
    P.append(kit.cyl_x("leverknob", 0.045, 0.05, (0.42, top.y, top.z - 0.12), RUST, segs=12, tone=0.04))
    # iron caps along the top edges
    for sx in (-1, 1):
        capoff = Vector((sx * 0.30, 0, 0)) + n * 0.35
        P.append(beam("chcap", H + capoff, L + capoff, 0.06, IRON_L, d=0.03, bev=0.004, tone=0.04))
    # ore backed up in the trough
    for _ in range(34):
        y = rnd.uniform(-1.1, 0.95)
        x = rnd.uniform(-0.2, 0.2)
        r = rnd.uniform(0.05, 0.09)
        zf = floor_z(y)
        pos = Vector((x, y, zf)) + n * (0.05 + r * 0.4)
        P.append(ore_rock("chore", pos, r, rnd))
    # spilled ore on the floor below/beyond the discharge lip
    for _ in range(30):
        y = rnd.uniform(1.4, 1.95)
        x = rnd.uniform(-0.32, 0.32)
        r = rnd.uniform(0.04, 0.085)
        P.append(ore_rock("spill", (x, y, r * 0.4), r, rnd))
    return P


# ---------------------------------------------------------------- 8. sorting table
def sorting_table():
    rnd = random.Random(109)
    P = []
    tz = 0.85
    # top planks along X
    for j in range(5):
        P.append(kit.box("top", (2.8, 0.15, 0.045), loc=(0, -0.32 + j * 0.16, tz),
                         color=wood_pick(rnd), bev=0.008, segs=2, tone=0.1))
    # six legs, aprons, lower shelf
    for x in (-1.25, 0.0, 1.25):
        for sy in (-1, 1):
            P.append(post("stleg", x, sy * 0.34, 0.0, tz - 0.02, 0.08, WOOD_D))
    for sy in (-1, 1):
        P.append(beam("apron", (-1.3, sy * 0.36, 0.78), (1.3, sy * 0.36, 0.78), 0.07, WOOD_D, d=0.12))
    for sx in (-1, 1):
        P.append(beam("apron", (sx * 1.3, -0.36, 0.78), (sx * 1.3, 0.36, 0.78), 0.07, WOOD_D, d=0.12))
    for j in range(4):
        P.append(kit.box("shelf", (2.5, 0.16, 0.035), loc=(0, -0.27 + j * 0.18, 0.28),
                         color=wood_pick(rnd), bev=0.006, tone=0.1))
    # raised lips so rocks do not roll off
    for sy in (-1, 1):
        P.append(beam("lip", (-1.38, sy * 0.4, tz + 0.07), (1.38, sy * 0.4, tz + 0.07),
                      0.04, WOOD_L, d=0.14, bev=0.006))
    for sx in (-1, 1):
        P.append(beam("lip", (sx * 1.38, -0.4, tz + 0.07), (sx * 1.38, 0.4, tz + 0.07),
                      0.04, WOOD_L, d=0.14, bev=0.006))
    for x in (-1.2, -0.6, 0.0, 0.6, 1.2):
        for sy in (-1, 1):
            P.append(nail((x, sy * 0.34, tz + 0.025), "z", r=0.008))

    def tray(cx, col):
        z0 = tz + 0.03
        P.append(kit.box("traybot", (0.46, 0.46, 0.02), loc=(cx, 0, z0), color=WOOD_D, bev=0.004))
        for s in (-1, 1):
            P.append(kit.box("trayside", (0.46, 0.02, 0.09), loc=(cx, s * 0.23, z0 + 0.045),
                             color=WOOD_L, bev=0.004))
            P.append(kit.box("trayside", (0.02, 0.46, 0.09), loc=(cx + s * 0.23, 0, z0 + 0.045),
                             color=WOOD_L, bev=0.004))
        for _ in range(12):
            r = rnd.uniform(0.04, 0.07)
            pos = (cx + rnd.uniform(-0.16, 0.16), rnd.uniform(-0.16, 0.16),
                   z0 + 0.04 + r * 0.5 + rnd.uniform(0, 0.05))
            P.append(ore_rock("trayore", pos, r, rnd, color=col))

    for cx, col in zip((-0.78, -0.22, 0.34), (C["ore_coal"], C["ore_copper"], C["ore_gold"])):
        tray(cx, col)

    # hand sieve lying flat at the left end: frame + mesh + handle
    sx, sz = -1.22, tz + 0.05
    for sy in (-1, 1):
        P.append(kit.box("sievef", (0.46, 0.03, 0.03), loc=(sx, sy * 0.18, sz), color=WOOD_L, bev=0.004))
    for sxx in (-0.22, 0.22):
        P.append(kit.box("sievef", (0.03, 0.39, 0.03), loc=(sx + sxx, 0, sz), color=WOOD_L, bev=0.004))
    for k in range(6):
        x = sx - 0.18 + k * 0.072
        P.append(kit.tube("sievew", (x, -0.16, sz), (x, 0.16, sz), 0.006, STEEL_L, segs=6, tone=0.02))
    for k in range(5):
        y = -0.14 + k * 0.07
        P.append(kit.tube("sievew", (sx - 0.2, y, sz), (sx + 0.2, y, sz), 0.006, STEEL_L, segs=6, tone=0.02))
    P.append(kit.tube("sieveh", (sx - 0.24, 0, sz), (sx - 0.42, 0, sz + 0.02), 0.018, WOOD_L, segs=8))

    # mechanical scale at the right: base, column, dial, pan
    scx, scz = 0.88, tz + 0.03
    P.append(kit.box("scalebase", (0.26, 0.24, 0.06), loc=(scx, 0, scz + 0.03), color=IRON, bev=0.01))
    P.append(post("scalepost", scx, 0, scz + 0.06, scz + 0.3, 0.04, IRON_L))
    P.append(kit.cyl("dialrim", 0.1, 0.025, loc=(scx, 0.05, scz + 0.32), rot=(PI / 2, 0, 0),
                     color=IRON_L, segs=24, tone=0.03))
    P.append(kit.cyl("dial", 0.085, 0.03, loc=(scx, 0.065, scz + 0.32), rot=(PI / 2, 0, 0),
                     color=GAUGE, segs=24, tone=0.02))
    P.append(beam("needle", (scx, 0.085, scz + 0.32), (scx + 0.045, 0.085, scz + 0.37),
                  0.008, IRON, d=0.008, bev=0))
    P.append(post("panstem", scx, 0, scz + 0.3, scz + 0.42, 0.025, IRON))
    P.append(kit.cyl("pan", 0.14, 0.03, loc=(scx, 0, scz + 0.44), color=STEEL_L, segs=20, tone=0.04))

    # lantern at the far right corner: glass + wire cage + caps + handle
    lx, ly, lz = 1.24, 0.12, tz + 0.03
    P.append(kit.cyl("lantbase", 0.07, 0.03, loc=(lx, ly, lz + 0.02), color=IRON, segs=12))
    P.append(kit.cyl("lantglass", 0.052, 0.16, loc=(lx, ly, lz + 0.11), color=BULB, segs=12, tone=0.0))
    for k in range(4):
        a = PI / 4 + k * PI / 2
        rx, ry = lx + 0.066 * math.cos(a), ly + 0.066 * math.sin(a)
        P.append(kit.tube("lantrod", (rx, ry, lz + 0.04), (rx, ry, lz + 0.2), 0.007, IRON, segs=6))
    P.append(kit.cyl("lanttop", 0.06, 0.04, loc=(lx, ly, lz + 0.21), color=IRON, segs=12))
    P.append(kit.pipe("lanthandle", [(lx - 0.05, ly, lz + 0.22), (lx - 0.05, ly, lz + 0.29),
                                     (lx, ly, lz + 0.32), (lx + 0.05, ly, lz + 0.29),
                                     (lx + 0.05, ly, lz + 0.22)], 0.008, IRON, segs=6))
    # a few loose rocks on the lower shelf
    for _ in range(10):
        r = rnd.uniform(0.04, 0.07)
        P.append(ore_rock("shelfrock", (rnd.uniform(-1.0, 1.0), rnd.uniform(-0.2, 0.2), 0.32 + r * 0.4),
                          r, rnd))
    for x in (-1.25, 0.0, 1.25):
        for sy in (-1, 1):
            P.append(bolt((x, sy * 0.39, 0.78), "y", r=0.011))
            P.append(bolt((x, sy * 0.39, 0.3), "y", r=0.01))
    return P


# ---------------------------------------------------------------- 6. generator
def generator():
    rnd = random.Random(113)
    P = []
    paint = OLD_PAINT
    # steel skids, crossmembers, base plate
    for sx in (-1, 1):
        P.append(beam("skid", (sx * 0.38, -0.78, 0.08), (sx * 0.38, 0.78, 0.08), 0.1, IRON, d=0.12, bev=0.01))
    for y in (-0.55, 0.0, 0.55):
        P.append(beam("xmember", (-0.42, y, 0.13), (0.42, y, 0.13), 0.08, STEEL_D, d=0.08))
    P.append(kit.box("baseplate", (1.5, 0.95, 0.05), loc=(0, 0, 0.18), color=STEEL_D, bev=0.01, segs=2, tone=0.05))
    # engine block, oil pan, head
    P.append(kit.box("block", (0.95, 0.6, 0.42), loc=(0, -0.08, 0.46), color=paint, bev=0.03, segs=2, tone=0.06))
    P.append(kit.box("oilpan", (0.7, 0.42, 0.16), loc=(0, -0.08, 0.26), color=STEEL_D, bev=0.02, tone=0.05))
    P.append(kit.box("head", (0.85, 0.34, 0.14), loc=(0, -0.08, 0.74), color=paint, bev=0.02, tone=0.06))
    # alternator / flywheel housing at the back (-Y) with cooling fins
    P.append(kit.cyl("alt", 0.23, 0.3, loc=(0, -0.5, 0.5), rot=(PI / 2, 0, 0), color=STEEL_D, segs=24, tone=0.05))
    for i in range(13):
        P.append(kit.cyl("altfin", 0.25, 0.012, loc=(0, -0.38 - i * 0.02, 0.5), rot=(PI / 2, 0, 0),
                         color=IRON_L, segs=24, tone=0.03))
    P.append(kit.cyl("altcap", 0.2, 0.04, loc=(0, -0.66, 0.5), rot=(PI / 2, 0, 0), color=IRON, segs=24, tone=0.04))
    # radiator at the front (+Y) with vertical grille slats and cap
    P.append(kit.box("rad", (0.74, 0.14, 0.52), loc=(0, 0.37, 0.5), color=IRON, bev=0.02, tone=0.05))
    for i in range(13):
        x = -0.31 + i * 0.052
        P.append(kit.box("grille", (0.02, 0.03, 0.42), loc=(x, 0.45, 0.5), color=STEEL_L, tone=0.03))
    P.append(kit.cyl("radcap", 0.035, 0.04, loc=(0.2, 0.37, 0.79), color=BOLT, segs=10))
    P.append(kit.pipe("tophose", [(0.2, 0.37, 0.76), (0.28, 0.2, 0.8), (0.2, 0.0, 0.78)], 0.022, CABLE, segs=8))
    # fuel tank across the top with straps and filler
    P.append(kit.cyl_x("fueltank", 0.15, 0.72, (0, -0.22, 0.95), paint, segs=20, tone=0.06))
    for x in (-0.24, 0.24):
        P.append(kit.cyl_x("tankstrap", 0.158, 0.03, (x, -0.22, 0.95), IRON, segs=20, tone=0.04))
    P.append(kit.cyl("filler", 0.04, 0.06, loc=(0.1, -0.22, 1.12), color=IRON_L, segs=10))
    # exhaust manifold + vertical pipe + muffler + curved tip
    P.append(kit.tube("manifold", (0.3, 0.05, 0.7), (0.34, 0.05, 0.95), 0.03, RUST, segs=10))
    P.append(kit.cyl("muffler", 0.07, 0.42, loc=(0.34, 0.05, 1.18), color=IRON, segs=16, tone=0.04))
    P.append(kit.pipe("exhaust", [(0.34, 0.05, 1.39), (0.34, 0.05, 1.62), (0.4, 0.05, 1.7),
                                  (0.5, 0.05, 1.72)], 0.028, IRON_L, segs=10, tone=0.04))
    # control panel on a bracket at the front-right, facing +Y
    P.append(beam("panelbr", (0.3, 0.3, 0.7), (0.42, 0.42, 0.92), 0.04, IRON, d=0.04))
    P.append(kit.box("panel", (0.42, 0.1, 0.34), loc=(0.42, 0.44, 0.98), color=paint, bev=0.015, tone=0.06))
    for i, gx in enumerate((0.3, 0.42, 0.54)):
        P.append(kit.cyl("gaugerim", 0.052, 0.02, loc=(gx, 0.5, 1.04), rot=(PI / 2, 0, 0),
                         color=IRON_L, segs=20, tone=0.03))
        P.append(kit.cyl("gauge", 0.044, 0.024, loc=(gx, 0.51, 1.04), rot=(PI / 2, 0, 0),
                         color=GAUGE, segs=20, tone=0.02))
        P.append(beam("needle", (gx, 0.525, 1.04), (gx + 0.02, 0.525, 1.065), 0.005, IRON, d=0.005, bev=0))
    P.append(kit.cyl("startbtn", 0.022, 0.02, loc=(0.34, 0.5, 0.9), rot=(PI / 2, 0, 0), color="#a83a2a", segs=12))
    P.append(kit.cyl("switch", 0.018, 0.02, loc=(0.44, 0.5, 0.9), rot=(PI / 2, 0, 0), color=BOLT, segs=10))
    P.append(kit.box("warnplate", (0.12, 0.012, 0.08), loc=(0.54, 0.5, 0.9), color=BRASS, tone=0.05))
    # battery, air filter, output cables
    P.append(kit.box("battery", (0.24, 0.2, 0.18), loc=(-0.5, 0.2, 0.3), color=STEEL_D, bev=0.01))
    P.append(kit.cyl("airfilter", 0.07, 0.2, loc=(-0.35, -0.2, 0.86), color=IRON_L, segs=14, tone=0.04))
    for k in range(2):
        pts = [(0.4 + 0.08 * k, 0.3, 0.3), (0.6 + 0.1 * k, 0.45, 0.12), (0.7, 0.7, 0.06),
               (0.5, 0.85, 0.05)]
        P.append(kit.pipe("cable", pts, 0.02, CABLE, segs=8, tone=0.0))
    # rust patches + bolt rows
    for (px, py, pz, sx, sy, sz) in [(-0.2, -0.39, 0.5, 0.2, 0.012, 0.12), (0.3, 0.23, 0.4, 0.14, 0.012, 0.1),
                                     (0.0, -0.22, 1.06, 0.3, 0.12, 0.012)]:
        P.append(kit.box("rust", (sx, sy, sz), loc=(px, py, pz), color=RUST, tone=0.12))
    for x in (-0.4, 0.0, 0.4):
        for z in (0.32, 0.6):
            P.append(bolt((x, 0.23, z), "y", r=0.012))
    for _ in range(40):
        x = rnd.uniform(-0.42, 0.42)
        z = rnd.uniform(0.3, 0.66)
        P.append(kit.cyl("pbolt", 0.011, 0.014, loc=(x, 0.225, z), rot=(PI / 2, 0, 0),
                         color=BOLT, segs=8, tone=0.0))
    for x in (-0.6, 0.6):
        for y in (-0.4, 0.4):
            P.append(bolt((x, y, 0.212), "z", r=0.013))
    # ---- dense hardware: organized fasteners ----
    for gx in (0.24, 0.6):
        for gz in (0.84, 1.12):
            P.append(bolt((gx, 0.5, gz), "y", r=0.011))
    for x in (-0.34, 0.34):
        for z in (0.3, 0.5, 0.7):
            P.append(bolt((x, 0.46, z), "y", r=0.012))
    for sx in (-1, 1):
        for yy in (-0.3, -0.1, 0.1):
            for zz in (0.34, 0.5, 0.64):
                P.append(kit.cyl("sbolt", 0.012, 0.014, loc=(sx * 0.48, yy, zz),
                                 rot=(0, PI / 2, 0), color=BOLT, segs=8, tone=0.0))
    for x in (-0.36, -0.18, 0.0, 0.18, 0.36):
        P.append(bolt((x, -0.08, 0.82), "z", r=0.011))
    for x in (-0.24, 0.24):
        P.append(bolt((x, -0.38, 0.95), "y", r=0.011))
    for i in range(10):
        a = 2 * PI * i / 10
        P.append(kit.cyl("altbolt", 0.011, 0.02,
                         loc=(0.24 * math.cos(a), -0.68, 0.5 + 0.24 * math.sin(a)),
                         rot=(PI / 2, 0, 0), color=BOLT, segs=8, tone=0.0))
    # ---- dense hardware: surface rivet fields ----
    for _ in range(130):  # base plate top
        P.append(kit.cyl("riv", 0.01, 0.012,
                         loc=(rnd.uniform(-0.68, 0.68), rnd.uniform(-0.4, 0.4), 0.212),
                         color=BOLT, segs=8, tone=0.0))
    for _ in range(110):  # engine block front face
        P.append(kit.cyl("riv", 0.01, 0.012,
                         loc=(rnd.uniform(-0.42, 0.42), 0.228, rnd.uniform(0.3, 0.66)),
                         rot=(PI / 2, 0, 0), color=BOLT, segs=8, tone=0.0))
    for _ in range(40):  # +X side face
        P.append(kit.cyl("riv", 0.01, 0.012,
                         loc=(0.486, rnd.uniform(-0.3, 0.15), rnd.uniform(0.32, 0.62)),
                         rot=(0, PI / 2, 0), color=BOLT, segs=8, tone=0.0))
    # wiring harness from panel to engine
    for k in range(4):
        x0 = 0.3 + k * 0.06
        P.append(kit.pipe("wire", [(x0, 0.42, 0.9), (x0 - 0.05, 0.3, 0.8), (0.1 + k * 0.05, 0.1, 0.72)],
                          0.008, CABLE, segs=6, tone=0.0))
    # louvered side cover on +X
    P.append(kit.box("louver", (0.02, 0.34, 0.2), loc=(0.49, -0.08, 0.5), color=STEEL_D, tone=0.05))
    for i in range(5):
        P.append(kit.box("louver_s", (0.03, 0.28, 0.018), loc=(0.505, -0.08, 0.43 + i * 0.035),
                         color=IRON_L, tone=0.03))
    # oil filter canister + dipstick
    P.append(kit.cyl("oilfilter", 0.05, 0.16, loc=(-0.4, 0.1, 0.34), color=STEEL_L, segs=14, tone=0.04))
    P.append(kit.tube("dipstick", (0.3, 0.15, 0.6), (0.37, 0.2, 0.74), 0.008, IRON_L, segs=6))
    return P


# ---------------------------------------------------------------- 1. hoist
def hoist():
    rnd = random.Random(127)
    P = []
    z0, z1 = 0.1, 3.7
    bx, by, tx, ty = 0.95, 0.75, 0.45, 0.35
    sy0 = -0.2  # shaft centre Y

    def legpt(sx, sy, z):
        t = (z - z0) / (z1 - z0)
        return (sx * (bx + (tx - bx) * t), sy * (by + (ty - by) * t), z)

    # skids + cross timbers
    for sx in (-1, 1):
        P.append(beam("skid", (sx * 1.0, -1.25, 0.1), (sx * 1.0, 0.85, 0.1), 0.18, WOOD_D, d=0.18, bev=0.02))
    for y in (-1.1, sy0, 0.7):
        P.append(beam("skidcross", (-1.05, y, 0.12), (1.05, y, 0.12), 0.14, WOOD, d=0.14))
    # shaft mouth: dark opening + timber curbs
    P.append(kit.box("shaft", (1.4, 1.4, 0.06), loc=(0, sy0, 0.05), color=CABLE, tone=0.0))
    for s in (-1, 1):
        P.append(beam("curb", (-0.8, sy0 + s * 0.75, 0.16), (0.8, sy0 + s * 0.75, 0.16), 0.16, WOOD_D, d=0.18))
        P.append(beam("curb", (s * 0.75, sy0 - 0.75, 0.16), (s * 0.75, sy0 + 0.75, 0.16), 0.16, WOOD_D, d=0.18))
    # four tapered legs
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(beam("leg", legpt(sx, sy, z0), legpt(sx, sy, z1), 0.17, WOOD, bev=0.02))
    # horizontal girts at three levels
    levels = [1.2, 2.3, 3.4]
    for z in levels:
        P.append(beam("girt", legpt(-1, 1, z), legpt(1, 1, z), 0.12, WOOD_D, d=0.14))
        P.append(beam("girt", legpt(-1, -1, z), legpt(1, -1, z), 0.12, WOOD_D, d=0.14))
        P.append(beam("girt", legpt(1, -1, z), legpt(1, 1, z), 0.12, WOOD_D, d=0.14))
        P.append(beam("girt", legpt(-1, -1, z), legpt(-1, 1, z), 0.12, WOOD_D, d=0.14))
    # diagonal X-ish braces on all four faces between levels
    faces = [[(-1, 1), (1, 1)], [(-1, -1), (1, -1)], [(1, -1), (1, 1)], [(-1, -1), (-1, 1)]]
    for li, (za, zb) in enumerate([(1.2, 2.3), (2.3, 3.4)]):
        for fi, (cA, cB) in enumerate(faces):
            if (li + fi) % 2 == 0:
                p0, p1 = legpt(*cA, za), legpt(*cB, zb)
            else:
                p0, p1 = legpt(*cB, za), legpt(*cA, zb)
            P.append(beam("brace", p0, p1, 0.07, WOOD, d=0.05, bev=0.008))
    # iron straps + bolts at every leg/girt joint
    for sx in (-1, 1):
        for sy in (-1, 1):
            for z in levels:
                p = legpt(sx, sy, z)
                P.append(kit.box("strap", (0.12, 0.02, 0.18), loc=(p[0], p[1] + sy * 0.09, z), color=IRON, tone=0.04))
                for dz in (-0.05, 0.05):
                    P.append(bolt((p[0], p[1] + sy * 0.105, z + dz), "y", r=0.011))
    # top cap frame
    P.append(beam("cap", legpt(-1, 1, z1), legpt(1, 1, z1), 0.16, WOOD_D, d=0.16))
    P.append(beam("cap", legpt(-1, -1, z1), legpt(1, -1, z1), 0.16, WOOD_D, d=0.16))
    P.append(beam("cap", legpt(1, -1, z1), legpt(1, 1, z1), 0.16, WOOD_D, d=0.16))
    P.append(beam("cap", legpt(-1, -1, z1), legpt(-1, 1, z1), 0.16, WOOD_D, d=0.16))
    # sheave support beam + bearings + axle
    P.append(beam("sheavebeam", (-0.55, sy0, 3.32), (0.55, sy0, 3.32), 0.14, WOOD_D, d=0.16))
    for sx in (-1, 1):
        P.append(kit.box("bearing", (0.12, 0.16, 0.14), loc=(sx * 0.4, sy0, 3.38), color=IRON, bev=0.01))
    P.append(kit.cyl_x("axle", 0.045, 0.95, (0, sy0, 3.45), STEEL_L, segs=12))
    # big spoked sheave wheel
    wx, wy, wz, R = 0, sy0, 3.45, 0.48
    P.append(vring_x(wx - 0.05, wy, wz, R, 0.03, IRON_L))
    P.append(vring_x(wx + 0.05, wy, wz, R, 0.03, IRON_L))
    P.append(kit.cyl_x("rimbarrel", R, 0.1, (wx, wy, wz), STEEL_D, segs=32, cap=False, tone=0.04))
    P.append(kit.cyl_x("wheelhub", 0.1, 0.18, (wx, wy, wz), IRON, segs=14))
    for k in range(12):
        a = 2 * PI * k / 12
        P.append(kit.tube("spoke", (wx, wy + 0.1 * math.cos(a), wz + 0.1 * math.sin(a)),
                          (wx, wy + R * math.cos(a), wz + R * math.sin(a)), 0.018, STEEL_L, segs=8))
    # cable: down the shaft and over to the drum
    P.append(kit.pipe("shaftcable", [(0, wy, wz - R), (0, sy0, 0.12)], 0.014, CABLE, segs=8, tone=0.0))
    P.append(kit.pipe("drumcable", [(0, wy + 0.22, wz - 0.2), (0, 0.55, 1.18)], 0.014, CABLE, segs=8, tone=0.0))
    # winch drum + timber frame at the front
    dy = 0.62
    for sx in (-1, 1):
        P.append(post("drumupright", sx * 0.38, dy, 0.15, 1.12, 0.1, WOOD_D))
        P.append(beam("drumdiag", (sx * 0.38, dy - 0.25, 0.2), (sx * 0.38, dy, 0.9), 0.07, WOOD, d=0.07))
    P.append(beam("drumbase", (-0.5, dy, 0.2), (0.5, dy, 0.2), 0.12, WOOD_D, d=0.12))
    P.append(kit.cyl_x("drum", 0.2, 0.55, (0, dy, 0.95), STEEL_D, segs=24, tone=0.05))
    P.append(kit.cyl_x("cablecoil", 0.225, 0.42, (0, dy, 0.95), CABLE, segs=24, tone=0.0))
    for sx in (-1, 1):
        P.append(kit.cyl_x("flange", 0.28, 0.04, (sx * 0.29, dy, 0.95), IRON_L, segs=24, tone=0.04))
    P.append(kit.cyl_x("drumaxle", 0.04, 0.9, (0, dy, 0.95), STEEL_L, segs=12))
    # toothed gear on the +X end
    gx = 0.37
    P.append(kit.cyl_x("gear", 0.19, 0.05, (gx, dy, 0.95), IRON, segs=20, tone=0.04))
    for k in range(14):
        a = 2 * PI * k / 14
        P.append(kit.box("tooth", (0.06, 0.09, 0.05),
                         loc=(gx, dy + 0.22 * math.cos(a), 0.95 + 0.22 * math.sin(a)),
                         rot=(a, 0, 0), color=IRON_L, tone=0.04))
    P.append(kit.cyl_x("gearhub", 0.07, 0.09, (gx, dy, 0.95), STEEL, segs=12))
    # brake lever + wood grip + pivot
    P.append(kit.tube("brakepivot", (0.3, dy + 0.02, 0.82), (0.3, dy + 0.14, 0.82), 0.03, IRON, segs=10))
    P.append(beam("brakelever", (0.3, dy + 0.12, 0.82), (0.56, dy + 0.36, 1.42), 0.035, IRON_L, d=0.035))
    P.append(kit.tube("brakegrip", (0.52, dy + 0.32, 1.34), (0.62, dy + 0.42, 1.5), 0.03, WOOD_L, segs=10))
    for sx in (-1, 1):
        for z in (0.3, 0.6, 0.95):
            P.append(bolt((sx * 0.38, dy + 0.06, z), "y", r=0.012))
    # carriage bolts along every leg (both outer faces), computed on the taper
    for sx in (-1, 1):
        for sy in (-1, 1):
            for k in range(12):
                z = 0.5 + k * 0.25
                if z > 3.4:
                    break
                p = legpt(sx, sy, z)
                P.append(bolt((p[0] + sx * 0.09, p[1], z), "x", r=0.011))
                P.append(bolt((p[0], p[1] + sy * 0.09, z), "y", r=0.011))
    # girt bolts: front/back (axis y) and side (axis x)
    for z in levels:
        t = (z - z0) / (z1 - z0)
        lx = bx + (tx - bx) * t
        ly = by + (ty - by) * t
        for sy in (-1, 1):
            for fx in (-0.5, 0.0, 0.5):
                P.append(bolt((fx * lx, sy * (ly + 0.08), z), "y", r=0.011))
        for sx in (-1, 1):
            for fy in (-0.5, 0.0, 0.5):
                P.append(bolt((sx * (lx + 0.08), fy * ly, z), "x", r=0.011))
    # sheave hub + drum flange fasteners
    for k in range(8):
        a = 2 * PI * k / 8
        P.append(kit.cyl_x("whubbolt", 0.012, 0.03,
                           (wx + 0.1, wy + 0.07 * math.cos(a), wz + 0.07 * math.sin(a)),
                           BOLT, segs=8, tone=0.0))
    for k in range(6):
        a = 2 * PI * k / 6
        P.append(kit.cyl_x("flbolt", 0.011, 0.03,
                           (0.32, dy + 0.2 * math.cos(a), 0.95 + 0.2 * math.sin(a)),
                           BOLT, segs=8, tone=0.0))
    return P


# ---------------------------------------------------------------- 2. office
def office():
    rnd = random.Random(131)
    P = []
    yF, yB, xL, xR = 1.25, -1.25, -1.5, 1.5
    H = 2.6
    # floor: skids + boards
    for sy in (-1, 1):
        P.append(beam("oskid", (-1.4, sy * 1.0, 0.06), (1.4, sy * 1.0, 0.06), 0.12, WOOD_D, d=0.12))
    for j in range(13):
        P.append(kit.box("floor", (2.9, 0.18, 0.04), loc=(0, -1.15 + j * 0.19, 0.09),
                         color=wood_pick(rnd), bev=0.005, tone=0.1))

    def wall(orient, fixed, hmin, hmax, openings):
        ph, pitch, thick = 0.18, 0.192, 0.05
        out = 1 if fixed > 0 else -1
        n = int((H - 0.08) / pitch)
        for i in range(n):
            zc = 0.08 + ph / 2 + i * pitch
            if zc + ph / 2 > H:
                break
            z0c, z1c = zc - ph / 2, zc + ph / 2
            cuts = [(oh0, oh1) for (oh0, oh1, oz0, oz1) in openings if z1c > oz0 and z0c < oz1]
            iv = [(hmin, hmax)]
            for c0, c1 in cuts:
                nv = []
                for a, b in iv:
                    if c1 <= a or c0 >= b:
                        nv.append((a, b))
                    else:
                        if c0 > a:
                            nv.append((a, min(c0, b)))
                        if c1 < b:
                            nv.append((max(c1, a), b))
                iv = nv
            for a, b in iv:
                if b - a < 0.06:
                    continue
                col = wood_pick(rnd)
                if orient == "x":
                    P.append(kit.box("wplank", (b - a, thick, ph), loc=((a + b) / 2, fixed, zc),
                                     color=col, bev=0.006, segs=2, tone=0.1))
                    if b - a > 0.18:
                        for hh in (a + 0.06, b - 0.06):
                            P.append(mk.bolt("nail", (hh, fixed + out * 0.03, zc), "y", r=0.008,
                                             depth=0.012, color=IRON_L))
                else:
                    P.append(kit.box("wplank", (thick, b - a, ph), loc=(fixed, (a + b) / 2, zc),
                                     color=col, bev=0.006, segs=2, tone=0.1))
                    if b - a > 0.18:
                        for hh in (a + 0.06, b - 0.06):
                            P.append(mk.bolt("nail", (fixed + out * 0.03, hh, zc), "x", r=0.008,
                                             depth=0.012, color=IRON_L))

    door_open = (-0.975, -0.125, 0.0, 2.0)
    win_open = (0.17, 1.07, 1.1, 1.95)
    wall("x", yF, xL, xR, [door_open, win_open])
    wall("x", yB, xL, xR, [])
    wall("y", xL, yB, yF, [])
    wall("y", xR, yB, yF, [])
    # corner posts + top plates
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(post("opost", sx * 1.5, sy * 1.25, 0.08, H, 0.12, WOOD_D))
    for z in (H - 0.05,):
        P.append(beam("oplate", (-1.5, yF, z), (1.5, yF, z), 0.1, WOOD_D, d=0.12))
        P.append(beam("oplate", (-1.5, yB, z), (1.5, yB, z), 0.1, WOOD_D, d=0.12))
        P.append(beam("oplate", (xL, -1.25, z), (xL, 1.25, z), 0.1, WOOD_D, d=0.12))
        P.append(beam("oplate", (xR, -1.25, z), (xR, 1.25, z), 0.1, WOOD_D, d=0.12))

    # ---- door jambs + header, then a leaf posed ajar (explicit hinge trig, no pivot ops) ----
    hx, hy = -0.95, yF
    P.append(post("djamb", -0.975, yF, 0.08, 2.06, 0.09, WOOD_D))
    P.append(post("djamb", -0.125, yF, 0.08, 2.06, 0.09, WOOD_D))
    P.append(beam("dheader", (-1.02, yF, 2.06), (-0.08, yF, 2.06), 0.1, WOOD_D, d=0.12))
    th = 1.25  # open angle: leaf swings out wide, clearing the doorway
    dv = Vector((math.cos(th), math.sin(th), 0))     # door local +X (hinge -> free edge)
    nv = Vector((-math.sin(th), math.cos(th), 0))    # door local +Y (outer face normal)

    def dpt(s, t, z):
        return (hx + dv.x * s + nv.x * t, hy + dv.y * s + nv.y * t, z)

    for i in range(5):
        P.append(kit.box("dplank", (0.155, 0.05, 1.9), loc=dpt(0.08 + i * 0.16, 0, 1.02),
                         rot=(0, 0, th), color=wood_pick(rnd), bev=0.006, tone=0.1))
    for z in (0.45, 1.6):
        P.append(kit.box("dbatten", (0.78, 0.04, 0.12), loc=dpt(0.4, 0.035, z),
                         rot=(0, 0, th), color=WOOD_D, bev=0.005))
    for z in (0.4, 1.6):
        P.append(kit.box("dhinge", (0.1, 0.03, 0.08), loc=dpt(0.03, 0.03, z),
                         rot=(0, 0, th), color=IRON, tone=0.04))
    hp0, hp1 = Vector(dpt(0.78, 0.05, 1.0)), Vector(dpt(0.78, 0.14, 1.0))
    P.append(kit.tube("dhandle", hp0, hp1, 0.02, IRON_L, segs=10))

    # ---- window: trim, mullions, four panes, crack, sill ----
    wx0, wx1, wz0, wz1 = 0.17, 1.07, 1.1, 1.95
    wxc, wzc = (wx0 + wx1) / 2, (wz0 + wz1) / 2
    P.append(kit.box("wtrim", (0.07, 0.09, wz1 - wz0 + 0.1), loc=(wx0 - 0.03, yF, wzc), color=WOOD_L, bev=0.005))
    P.append(kit.box("wtrim", (0.07, 0.09, wz1 - wz0 + 0.1), loc=(wx1 + 0.03, yF, wzc), color=WOOD_L, bev=0.005))
    P.append(kit.box("wtrim", (wx1 - wx0 + 0.16, 0.09, 0.07), loc=(wxc, yF, wz1 + 0.03), color=WOOD_L, bev=0.005))
    P.append(kit.box("wsill", (wx1 - wx0 + 0.2, 0.14, 0.06), loc=(wxc, yF + 0.03, wz0 - 0.03), color=WOOD_L, bev=0.005))
    P.append(kit.box("wmull", (0.04, 0.06, wz1 - wz0), loc=(wxc, yF, wzc), color=WOOD_D))
    P.append(kit.box("wmull", (wx1 - wx0, 0.06, 0.04), loc=(wxc, yF, wzc), color=WOOD_D))
    for px in (wx0 + 0.22, wx1 - 0.22):
        for pz in (wz0 + 0.21, wz1 - 0.21):
            P.append(kit.box("pane", (0.4, 0.02, 0.38), loc=(px, yF, pz), color=GLASS, tone=0.02))
    ix, iz = wx1 - 0.22, wz1 - 0.21
    for k in range(5):
        a = k * 2 * PI / 5 + 0.3
        P.append(kit.pipe("crack", [(ix, yF + 0.02, iz),
                                   (ix + 0.16 * math.cos(a), yF + 0.02, iz + 0.16 * math.sin(a))],
                          0.006, STEEL_D, segs=5, tone=0.0))

    # ---- flat tin roof with corrugation ribs + boxed fascia (no gable gaps) ----
    P.append(kit.box("tinroof", (3.3, 2.85, 0.04), loc=(0, 0, 2.72), color=TIN, bev=0.008, tone=0.05))
    for k in range(18):
        P.append(beam("rib", (-1.5 + k * 0.176, -1.4, 2.75), (-1.5 + k * 0.176, 1.4, 2.75),
                      0.02, STEEL_L, d=0.02, bev=0.003))
    for sy in (-1, 1):
        P.append(kit.box("fascia", (3.34, 0.06, 0.22), loc=(0, sy * 1.43, 2.62), color=WOOD_D, bev=0.006))
    for sx in (-1, 1):
        P.append(kit.box("fascia", (0.06, 2.9, 0.22), loc=(sx * 1.65, 0, 2.62), color=WOOD_D, bev=0.006))
    for rx, ry in ((-0.8, 0.3), (0.7, -0.5), (0.2, 0.9)):
        P.append(kit.box("rpatch", (0.4, 0.3, 0.012), loc=(rx, ry, 2.745), color=RUST, tone=0.12))

    # ---- interior: desk + chair + shelves, placed behind the door sightline ----
    P.append(kit.box("desk", (1.1, 0.5, 0.05), loc=(-0.4, -0.95, 0.75), color=WOOD_L, bev=0.008))
    for dx in (-0.45, 0.45):
        for ddy in (-0.18, 0.18):
            P.append(post("deskleg", -0.4 + dx, -0.95 + ddy, 0.09, 0.73, 0.06, WOOD_D))
    P.append(kit.box("drawer", (0.5, 0.04, 0.12), loc=(-0.4, -0.68, 0.66), color=WOOD, bev=0.004))
    P.append(kit.cyl("dknob", 0.015, 0.03, loc=(-0.4, -0.65, 0.66), rot=(PI / 2, 0, 0), color=IRON_L, segs=10))
    cx, cy = -0.4, -0.4
    P.append(kit.box("seat", (0.42, 0.4, 0.04), loc=(cx, cy, 0.45), color=WOOD, bev=0.008))
    for dx in (-0.17, 0.17):
        for ddy in (-0.15, 0.15):
            P.append(post("chleg", cx + dx, cy + ddy, 0.09, 0.44, 0.04, WOOD_D))
        P.append(post("chback", cx + dx, cy + 0.17, 0.45, 0.85, 0.04, WOOD_D))
    P.append(kit.box("chrest", (0.4, 0.04, 0.12), loc=(cx, cy + 0.17, 0.78), color=WOOD_L, bev=0.006))
    for sx in (0.3, 0.85):
        P.append(post("shstd", sx, -1.16, 0.09, 1.7, 0.05, WOOD_D))
    for z in (0.6, 1.1, 1.6):
        P.append(kit.box("shelf", (0.66, 0.24, 0.03), loc=(0.575, -1.12, z), color=WOOD_L, bev=0.005))
    P.append(kit.box("box1", (0.16, 0.14, 0.14), loc=(0.42, -1.1, 0.69), color=BOARD, bev=0.004))
    P.append(kit.cyl("can1", 0.05, 0.12, loc=(0.62, -1.1, 0.69), color=IRON_L, segs=12))
    for _ in range(5):
        r = rnd.uniform(0.04, 0.07)
        P.append(ore_rock("shore", (rnd.uniform(0.37, 0.78), -1.1, rnd.choice((0.66, 1.16, 1.66)) + r * 0.4), r, rnd))
    P.append(kit.cyl("bottle", 0.04, 0.18, loc=(0.78, -1.1, 1.72), color=GLASS, segs=10))
    # lamp hook by the door inside, with a small hanging lantern
    P.append(kit.pipe("hook", [(-1.2, 1.18, 2.3), (-1.2, 1.1, 2.3), (-1.2, 1.08, 2.22), (-1.2, 1.14, 2.18)],
                      0.012, IRON, segs=8))
    P.append(kit.cyl("hlglass", 0.05, 0.12, loc=(-1.2, 1.12, 2.08), color=BULB, segs=10, tone=0.0))
    P.append(kit.cyl("hlcap", 0.055, 0.03, loc=(-1.2, 1.12, 2.16), color=IRON, segs=10))
    return P


# ---------------------------------------------------------------- run / views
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
    ("mine_walkway", walkway, [FRONT, Q34]),
    ("mine_stairs", stairs, [FRONT, Q34]),
    ("mine_cage", cage, [FRONT, Q34]),
    ("mine_ore_chute", ore_chute, [FRONT, Q34]),
    ("mine_sorting_table", sorting_table, [FRONT, Q34]),
    ("mine_generator", generator, [FRONT, Q34]),
    ("mine_hoist", hoist, [FRONT, Q34]),
    ("mine_office", office, [FRONT, Q34,
                            ("door", (0.0, 1, 0.08), dict(size=800, lens=42,
                                                          target=((-0.4, -0.55, 1.0), 1.5)))]),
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
