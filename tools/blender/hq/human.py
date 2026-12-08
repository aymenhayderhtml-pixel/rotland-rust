"""HQ humanoid body (rigid parts on the RIG_CONTRACT bones), built from the owner's reference.

`build_body(look, arm_points, scale, fingers)` returns one mesh object with a vertex group per bone
(every vertex 100% on one bone) and the face-atlas material. The armature, pose tables and clips
stay in tools/blender/characters/ (humanoid.py / build_characters.py), unchanged.

Rest pose (A-pose) joints, unscaled: hips 0.90, chest 1.22-1.46, neck 1.46-1.54, head top 1.80;
shoulder (+-0.19, 0, 1.42); arms point (+-0.866, 0, -0.5); legs at x +-0.10, knee 0.50, ankle 0.08.
"""
import math
import random

import bpy
from mathutils import Vector

import kit

PI = math.pi

PLAYER = {
    "skin": "#c4936f", "skin_dark": "#a87658", "lip": "#9c6454", "eye": "#ece6dc", "iris": "#4a3626",
    "hair": "#3b2a1d", "hair_light": "#4d3826", "beard": "#5a4231",
    "shirt": "#2f3135", "jacket": "#5b593a", "jacket_dark": "#47462d", "jacket_light": "#6a6744",
    "pants": "#4b4139", "pants_dark": "#3b332c", "pad": "#5c5a3a",
    "boot": "#6b4a30", "boot_dark": "#4b3322", "sole": "#2a221c", "lace": "#c9b896",
    "belt": "#4a3323", "metal": "#8f8d88", "pouch": "#55402c", "glove": "#2b2725", "strap": "#4b3424",
    "button": "#2a2622",
}


# ---------------------------------------------------------------- helpers
def tag(obj, bone):
    """Put every vertex of obj on `bone` (rigid weight)."""
    g = obj.vertex_groups.new(name=bone)
    g.add(list(range(len(obj.data.vertices))), 1.0, "REPLACE")
    return obj


def superellipse(t, rx, ry_f, ry_b, p=2.6):
    c, s = math.cos(t), math.sin(t)
    x = rx * math.copysign(abs(c) ** (2.0 / p), c)
    ry = ry_f if s > 0 else ry_b
    y = ry * math.copysign(abs(s) ** (2.0 / p), s)
    return x, y


def ring_z(z, rx, ry_f, ry_b, n=20, p=2.6, cx=0.0, cy=0.0, a0=0.0, a1=2 * PI, closed=True):
    pts = []
    count = n if closed else n + 1
    for i in range(count):
        t = a0 + (a1 - a0) * i / n
        x, y = superellipse(t, rx, ry_f, ry_b, p)
        pts.append((cx + x, cy + y, z))
    return pts


def loft_z(name, sections, color, n=20, p=2.6, tone=0.05):
    """sections: [(z, rx, ry_front, ry_back[, cx, cy])] bottom->top, closed rings."""
    rings = []
    for s in sections:
        z, rx, yf, yb = s[:4]
        cx = s[4] if len(s) > 4 else 0.0
        cy = s[5] if len(s) > 5 else 0.0
        rings.append(ring_z(z, rx, yf, yb, n, p, cx, cy))
    return kit.loft(name, rings, color, tone=tone)


def shell_z(name, sections, color, gap_deg=40.0, thick=0.012, n=24, p=2.6, tone=0.05):
    """Open-front thick shell (jacket): rings skip `gap_deg` around +Y. C-shaped cross section."""
    g = math.radians(gap_deg) / 2
    a0, a1 = PI / 2 + g, PI / 2 + 2 * PI - g
    rings = []
    for s in sections:
        z, rx, yf, yb = s[:4]
        outer = ring_z(z, rx, yf, yb, n, p, a0=a0, a1=a1, closed=False)
        inner = ring_z(z, rx - thick, yf - thick, yb - thick, n, p, a0=a0, a1=a1, closed=False)
        rings.append(outer + list(reversed(inner)))
    return kit.loft(name, rings, color, tone=tone)


def frame_axis(a):
    a = Vector(a).normalized()
    ref = Vector((0, 1, 0)) if abs(a.y) < 0.9 else Vector((1, 0, 0))
    side = ref.cross(a).normalized()
    up = a.cross(side).normalized()
    return a, side, up


def limb(name, p0, p1, radii, color, n=12, up_hint=None, tone=0.05, rounded=True):
    """Round tube from p0 to p1; radii = [(t, r_side, r_up)] along the length. Rounded end caps."""
    p0, p1 = Vector(p0), Vector(p1)
    a, side, up = frame_axis(p1 - p0)
    if up_hint is not None:
        up = Vector(up_hint).normalized()
        up = (up - a * up.dot(a)).normalized()
        side = up.cross(a).normalized()
    L = (p1 - p0).length
    secs = list(radii)
    if rounded:
        t0, rs0, ru0 = secs[0]
        t1, rs1, ru1 = secs[-1]
        secs = [(t0 - 0.6 * ru0 / L, rs0 * 0.45, ru0 * 0.45)] + secs + [(t1 + 0.6 * ru1 / L, rs1 * 0.45, ru1 * 0.45)]
    rings = []
    for t, rs, ru in secs:
        c = p0 + (p1 - p0) * t
        rings.append([c + side * (math.cos(2 * PI * k / n) * rs) + up * (math.sin(2 * PI * k / n) * ru)
                      for k in range(n)])
    return kit.loft(name, rings, color, tone=tone)


def blob(name, center, radii, color, n=12, rings=7, tone=0.05):
    """Ellipsoid."""
    c = Vector(center)
    rs = []
    for k in range(1, rings):
        th = PI * k / rings
        rs.append([c + Vector((radii[0] * math.sin(th) * math.cos(2 * PI * i / n),
                               radii[1] * math.sin(th) * math.sin(2 * PI * i / n),
                               -radii[2] * math.cos(th))) for i in range(n)])
    v = [c + Vector((0, 0, -radii[2]))] + [p for r in rs for p in r] + [c + Vector((0, 0, radii[2]))]
    f = []
    for i in range(n):
        f.append((0, 1 + (i + 1) % n, 1 + i))
    for k in range(len(rs) - 1):
        b0, b1 = 1 + k * n, 1 + (k + 1) * n
        for i in range(n):
            j = (i + 1) % n
            f.append((b0 + i, b0 + j, b1 + j, b1 + i))
    top = len(v) - 1
    last = 1 + (len(rs) - 1) * n
    for i in range(n):
        f.append((last + i, last + (i + 1) % n, top))
    return kit.mesh_obj(name, v, f, color, tone)


# ---------------------------------------------------------------- head
HEAD_PROFILE = [  # z, half width, front depth, back depth
    (1.552, 0.026, 0.060, 0.030),
    (1.566, 0.046, 0.083, 0.052),
    (1.582, 0.062, 0.093, 0.068),
    (1.600, 0.073, 0.099, 0.080),
    (1.622, 0.080, 0.101, 0.090),
    (1.648, 0.085, 0.103, 0.097),
    (1.676, 0.087, 0.100, 0.103),
    (1.705, 0.088, 0.101, 0.106),
    (1.738, 0.085, 0.097, 0.104),
    (1.765, 0.076, 0.085, 0.095),
    (1.785, 0.060, 0.066, 0.078),
    (1.797, 0.036, 0.040, 0.048),
]
HEAD_Y = 0.008


def head_ring(z, hw, yf, yb, n=22, grow=0.0):
    pts = []
    for i in range(n):
        t = 2 * PI * i / n
        # flatter face (higher exponent at the front), rounder skull at the back
        p = 3.0 if math.sin(t) > 0 else 2.2
        x, y = superellipse(t, hw + grow, yf + grow, yb + grow, p)
        # cheekbones: widen the front-side corners a little at eye level
        if 1.62 < z < 1.69 and 0.2 < math.sin(t) < 0.9:
            x *= 1.03
        pts.append((x, y + HEAD_Y, z))
    return pts


def head(c):
    P = []
    rings = [head_ring(*row) for row in HEAD_PROFILE]
    P.append(kit.loft("head", rings, c["skin"], tone=0.035))
    # nose (bridge, tip, wings)
    nv = [(0, 0.103 + HEAD_Y, 1.708), (0, 0.131 + HEAD_Y, 1.650), (0, 0.118 + HEAD_Y, 1.632),
          (-0.019, 0.104 + HEAD_Y, 1.634), (0.019, 0.104 + HEAD_Y, 1.634),
          (-0.011, 0.100 + HEAD_Y, 1.690), (0.011, 0.100 + HEAD_Y, 1.690)]
    nf = [(0, 5, 3, 1), (0, 1, 4, 6), (1, 3, 2), (1, 2, 4), (3, 5, 6, 4, 2)]
    P.append(kit.mesh_obj("nose", nv, nf, c["skin"], tone=0.04))
    for s in (-1, 1):
        P.append(kit.box("nostril", (0.008, 0.004, 0.004), loc=(s * 0.008, 0.113 + HEAD_Y, 1.6315), rot=(0.4, 0, 0),
                         color="#6a4434", tone=0.0))
    # brow ridge + eyebrows (slightly angled: a determined look)
    for s in (-1, 1):
        P.append(kit.box("brow_ridge", (0.046, 0.016, 0.014), loc=(s * 0.036, 0.100 + HEAD_Y, 1.708),
                         rot=(0.25, s * 0.10, s * -0.08), color=c["skin"], bev=0.004, tone=0.03))
        P.append(kit.box("eyebrow", (0.046, 0.010, 0.011), loc=(s * 0.037, 0.107 + HEAD_Y, 1.713),
                         rot=(0.2, 0, s * 0.20), color=c["hair"], bev=0.003, tone=0.03))
        # eye: socket shadow, white, iris, upper lid
        P.append(kit.box("socket", (0.036, 0.006, 0.020), loc=(s * 0.035, 0.097 + HEAD_Y, 1.688),
                         color=c["skin_dark"], tone=0.02))
        P.append(blob("eye", (s * 0.035, 0.0985 + HEAD_Y, 1.688), (0.0145, 0.005, 0.0075), c["eye"], n=10, rings=4,
                      tone=0.0))
        P.append(blob("iris", (s * 0.034, 0.1025 + HEAD_Y, 1.6885), (0.0058, 0.002, 0.0058), c["iris"], n=8, rings=4,
                      tone=0.0))
        P.append(kit.box("lid", (0.032, 0.008, 0.005), loc=(s * 0.035, 0.1015 + HEAD_Y, 1.6965), rot=(0.3, 0, 0),
                         color=c["skin_dark"], tone=0.02))
        # ears
        P.append(blob("ear", (s * 0.090, -0.006 + HEAD_Y, 1.672), (0.011, 0.024, 0.034), c["skin"], n=10, rings=5))
        P.append(blob("ear_in", (s * 0.096, -0.002 + HEAD_Y, 1.672), (0.004, 0.014, 0.022), c["skin_dark"], n=8,
                      rings=4))
    # lips
    P.append(kit.box("lip_top", (0.040, 0.010, 0.006), loc=(0, 0.1015 + HEAD_Y, 1.6135), color=c["lip"], bev=0.002,
                     tone=0.02))
    P.append(kit.box("lip_low", (0.036, 0.010, 0.007), loc=(0, 0.0995 + HEAD_Y, 1.6035), color=c["lip"], bev=0.002,
                     tone=0.02))
    P.append(kit.box("mouth", (0.044, 0.006, 0.002), loc=(0, 0.1045 + HEAD_Y, 1.6075), color="#4a2a26", tone=0.0))
    # stubble beard: thin shell over jaw + chin + upper lip (front arc only)
    brings = []
    for z, hw, yf, yb in HEAD_PROFILE[:5]:
        n = 22
        pts = head_ring(z, hw, yf, yb, n, grow=0.0025)
        keep = [p for i, p in enumerate(pts) if math.sin(2 * PI * i / n) > -0.25]
        brings.append(keep)
    m = min(len(r) for r in brings)
    brings = [r[:m] for r in brings]
    inner = [[(p[0] * 0.96, (p[1] - HEAD_Y) * 0.96 + HEAD_Y, p[2]) for p in r] for r in brings]
    shell_rings = [o + list(reversed(i)) for o, i in zip(brings, inner)]
    P.append(kit.loft("beard", shell_rings[1:], c["beard"], tone=0.07))
    P.append(kit.box("mustache", (0.050, 0.008, 0.008), loc=(0, 0.1045 + HEAD_Y, 1.6215), rot=(0.15, 0, 0),
                     color=c["beard"], bev=0.003, tone=0.05))
    # hair cap: skull shell with a hairline (front rings pulled in below the hairline)
    hrings = []
    for z, hw, yf, yb in HEAD_PROFILE[6:]:
        pts = head_ring(z, hw, yf, yb, 22, grow=0.010)
        out = []
        for i, p in enumerate(pts):
            front = math.sin(2 * PI * i / 22)
            if z < 1.750 and front > 0.15:
                k = 0.80 if front > 0.45 else 0.92
                p = (p[0] * k, (p[1] - HEAD_Y) * k + HEAD_Y, p[2])
            out.append(p)
        hrings.append(out)
    top = [(p[0] * 0.3, (p[1] - HEAD_Y) * 0.3 + HEAD_Y, 1.812) for p in hrings[-1]]
    hrings.append(top)
    P.append(kit.loft("hair_cap", hrings, c["hair"], tone=0.06))
    # sideburns
    for s in (-1, 1):
        P.append(kit.box("sideburn", (0.010, 0.022, 0.050), loc=(s * 0.087, 0.030 + HEAD_Y, 1.668), color=c["hair"],
                         tone=0.05))
    # spiky messy tufts
    rnd = random.Random(42)
    for k in range(58):
        u = rnd.uniform(0, 2 * PI)
        v = rnd.uniform(0.05, 0.85)
        if math.sin(u) < -0.2 and v > 0.7:
            continue
        x = math.cos(u) * 0.088 * math.sin(v * PI / 2 + 0.2)
        y = math.sin(u) * 0.100 * math.sin(v * PI / 2 + 0.2) + HEAD_Y
        z = 1.81 - 0.075 * v ** 1.4
        if math.sin(u) > 0.3:
            z = max(z, 1.745)
        base = Vector((x, y, z))
        outward = Vector((x, y - HEAD_Y, (z - 1.68) * 1.6)).normalized()
        sweep = Vector((rnd.uniform(-0.4, 0.4), -0.45 if math.sin(u) < 0.5 else 0.25, 0.9)).normalized()
        d = (outward * 0.55 + sweep * 0.45).normalized()
        length = rnd.uniform(0.030, 0.055)
        w = rnd.uniform(0.016, 0.026)
        P.append(tuft(base, d, length, w, c["hair"] if k % 3 else c["hair_light"]))
    return P


def tuft(base, d, length, w, color):
    a, side, up = frame_axis(d)
    tip = base + d * length
    pts = [base + side * w + up * w * 0.5, base - side * w + up * w * 0.5, base - side * w * 0.6 - up * w * 0.6,
           base + side * w * 0.6 - up * w * 0.6]
    v = pts + [tip]
    f = [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (3, 2, 1, 0)]
    return kit.mesh_obj("tuft", v, f, color, tone=0.08)


# ---------------------------------------------------------------- torso
TORSO = [  # z, half width, front, back (t-shirt body)
    (0.98, 0.150, 0.098, 0.105),
    (1.06, 0.148, 0.100, 0.103),
    (1.16, 0.152, 0.108, 0.104),
    (1.26, 0.166, 0.118, 0.108),
    (1.34, 0.186, 0.122, 0.112),
    (1.41, 0.196, 0.114, 0.106),
    (1.46, 0.165, 0.092, 0.092),
    (1.50, 0.090, 0.065, 0.068),
]


def torso_at(z):
    for (z0, *a), (z1, *b) in zip(TORSO, TORSO[1:]):
        if z0 <= z <= z1:
            t = (z - z0) / (z1 - z0)
            return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))
    return TORSO[-1][1:] if z > TORSO[-1][0] else TORSO[0][1:]


def front_y(x, z, grow=0.0, p=2.6):
    hw, yf, _ = torso_at(z)
    hw += grow
    yf += grow
    u = min(abs(x) / hw, 0.999)
    return yf * (1 - u ** p) ** (1.0 / p)


def torso(c):
    P = []
    low = [r for r in TORSO if r[0] <= 1.22] + [(1.24,) + torso_at(1.24)]
    high = [(1.18,) + torso_at(1.18)] + [r for r in TORSO if r[0] > 1.22]
    P.append(tag(loft_z("shirt_low", low, c["shirt"], n=24), "spine"))
    P.append(tag(loft_z("shirt_high", high, c["shirt"], n=24), "chest"))
    # shirt collar ring
    P.append(tag(loft_z("shirt_neck", [(1.47, 0.075, 0.066, 0.066), (1.50, 0.068, 0.060, 0.062)], c["shirt"], n=16),
                 "chest"))
    # open jacket: lower (hem below the belt) and upper parts, thick open-front shells
    g = 0.020
    jl = [(0.86, 0.172, 0.118, 0.128)] + [(z, hw + g, yf + g, yb + g) for z, hw, yf, yb in TORSO if 0.98 <= z <= 1.16] \
        + [(1.24,) + tuple(v + g for v in torso_at(1.24))]
    ju = [(1.18,) + tuple(v + g for v in torso_at(1.18))] + \
         [(z, hw + g, yf + g, yb + g) for z, hw, yf, yb in TORSO if 1.26 <= z <= 1.46] + [(1.49, 0.105, 0.078, 0.085)]
    P.append(tag(shell_z("jacket_low", jl, c["jacket"], gap_deg=58, n=28), "spine"))
    P.append(tag(shell_z("jacket_high", ju, c["jacket"], gap_deg=50, n=28), "chest"))
    # collar standing up at the back + lapels folded on the chest
    P.append(tag(shell_z("collar", [(1.47, 0.110, 0.085, 0.092), (1.53, 0.098, 0.078, 0.088),
                                    (1.56, 0.094, 0.076, 0.088)], c["jacket_dark"], gap_deg=95, n=20, thick=0.010),
                 "chest"))
    for s in (-1, 1):
        lv = []
        for x, z in ((0.040, 1.47), (0.085, 1.45), (0.075, 1.33), (0.052, 1.29)):
            xx = s * x
            yy = front_y(xx, z, g) + 0.006
            lv.append((xx, yy, z))
        back = [(p[0], p[1] - 0.010, p[2]) for p in lv]
        f = [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]
        P.append(tag(kit.mesh_obj("lapel", lv + back, f, c["jacket_light"], tone=0.05), "chest"))
        # jacket front edge seam (button strip) and buttons
        for z in (1.02, 1.12, 1.22, 1.32):
            x = s * 0.070
            P.append(tag(kit.cyl("jbutton", 0.007, 0.006, loc=(x, front_y(x, z, g) + 0.004, z), rot=(PI / 2, 0, 0),
                                 color=c["button"], segs=8, tone=0.0), "spine" if z < 1.2 else "chest"))
        # chest flap pockets
        px, pz = s * 0.115, 1.335
        py = front_y(px, pz, g) + 0.006
        P.append(tag(kit.box("pocket", (0.080, 0.012, 0.090), loc=(px, py, pz), rot=(0, 0, -s * 0.25),
                             color=c["jacket_dark"], bev=0.004, tone=0.04), "chest"))
        P.append(tag(kit.box("flap", (0.086, 0.016, 0.030), loc=(px, py + 0.006, pz + 0.040), rot=(0.2, 0, -s * 0.25),
                             color=c["jacket"], bev=0.004, tone=0.04), "chest"))
        P.append(tag(kit.cyl("pbutton", 0.006, 0.005, loc=(px, py + 0.016, pz + 0.030), rot=(PI / 2, 0, 0),
                             color=c["button"], segs=8, tone=0.0), "chest"))
        # lower hip pockets on the jacket
        hx, hz = s * 0.135, 1.00
        hy = front_y(hx, hz, g) + 0.004
        P.append(tag(kit.box("hflap", (0.090, 0.012, 0.028), loc=(hx, hy, hz), rot=(0.1, 0, -s * 0.35),
                             color=c["jacket_dark"], bev=0.003, tone=0.04), "spine"))
        # shoulder seam yoke
        P.append(tag(kit.box("yoke", (0.12, 0.10, 0.012), loc=(s * 0.13, -0.01, 1.462), rot=(0, s * 0.35, 0),
                             color=c["jacket_dark"], tone=0.04), "chest"))
    # back seam / pleat
    P.append(tag(kit.box("back_seam", (0.010, 0.010, 0.40), loc=(0, -(torso_at(1.17)[2] + g) - 0.002, 1.17),
                         color=c["jacket_dark"], tone=0.0), "spine"))
    return P


def strap(c):
    """Cross-body strap: right shoulder over the chest to the left hip, plus the back run."""
    P = []
    g = 0.032
    for front in (1, -1):
        rings = []
        for i in range(17):
            t = i / 16
            x = 0.12 - 0.29 * t
            z = 1.47 - 0.50 * t
            hw, yf, yb = torso_at(z)
            u = min(abs(x) / (hw + g), 0.98)
            depth = (yf if front > 0 else yb) + g
            y = front * depth * (1 - u ** 2.6) ** (1 / 2.6)
            c0 = Vector((x, y, z))
            along = Vector((-0.29, 0, -0.50)).normalized()
            n = Vector((0, front, 0))
            side = along.cross(n).normalized()
            w, th = 0.022, 0.004
            rings.append([c0 + side * w + n * th, c0 - side * w + n * th, c0 - side * w - n * th,
                          c0 + side * w - n * th])
        # over the shoulder: join the front and back runs
        P.append(tag(kit.loft("strap", rings, c["strap"], tone=0.04), "chest"))
    P.append(tag(kit.box("strap_top", (0.046, 0.17, 0.008), loc=(0.12, 0.0, 1.478), rot=(0, 0.0, 0),
                         color=c["strap"], tone=0.04), "chest"))
    # metal slider on the chest
    z, x = 1.30, 0.12 - 0.29 * (0.34)
    y = front_y(x, z, g) + 0.008
    for dz, sz in ((0.0, (0.050, 0.008, 0.010)), (0.03, (0.050, 0.008, 0.010))):
        P.append(tag(kit.box("slider", sz, loc=(x, y, z + dz), rot=(0, -0.53, 0), color=c["metal"], tone=0.0), "chest"))
    for dx in (-0.022, 0.022):
        P.append(tag(kit.box("slider_s", (0.008, 0.008, 0.034), loc=(x + dx * 0.86, y, z + 0.015 + dx * 0.5),
                             rot=(0, -0.53, 0), color=c["metal"], tone=0.0), "chest"))
    return P


# ---------------------------------------------------------------- hips, belt, legs
def hips_and_belt(c):
    P = []
    pel = [(0.80, 0.130, 0.080, 0.090), (0.85, 0.175, 0.100, 0.115), (0.91, 0.178, 0.104, 0.118),
           (0.97, 0.160, 0.100, 0.110), (1.02, 0.152, 0.098, 0.105)]
    P.append(tag(loft_z("pelvis", pel, c["pants"], n=24), "hips"))
    # belt outside the jacket at the sides
    belt = [(0.925, 0.196, 0.135, 0.150), (0.975, 0.194, 0.135, 0.148)]
    P.append(tag(loft_z("belt", belt, c["belt"], n=28, p=2.4), "hips"))
    # square buckle
    by = 0.139
    for (sx, sz, lx, lz) in ((0.054, 0.010, 0, 0.022), (0.054, 0.010, 0, -0.022), (0.010, 0.054, 0.022, 0),
                             (0.010, 0.054, -0.022, 0)):
        P.append(tag(kit.box("buckle", (sx, 0.010, sz), loc=(lx, by, 0.95 + lz), color=c["metal"], tone=0.02), "hips"))
    P.append(tag(kit.box("buckle_pin", (0.006, 0.012, 0.040), loc=(0.0, by + 0.002, 0.95), color=c["metal"], tone=0.0),
                 "hips"))
    # two pouches on the hips + one at the back
    for s in (-1, 1):
        P.append(tag(kit.box("pouch", (0.075, 0.050, 0.085), loc=(s * 0.165, 0.095, 0.915), rot=(0, 0, s * 0.55),
                             color=c["pouch"], bev=0.008, tone=0.05), "hips"))
        P.append(tag(kit.box("pouch_flap", (0.080, 0.054, 0.028), loc=(s * 0.167, 0.098, 0.952), rot=(0.05, 0, s * 0.55),
                             color=c["belt"], bev=0.006, tone=0.04), "hips"))
        P.append(tag(kit.cyl("pouch_snap", 0.006, 0.006, loc=(s * 0.180, 0.124, 0.945), rot=(PI / 2, 0, s * 0.55),
                             color=c["metal"], segs=6, tone=0.0), "hips"))
    P.append(tag(kit.box("back_pouch", (0.11, 0.045, 0.07), loc=(0.0, -0.165, 0.93), color=c["pouch"], bev=0.008),
                 "hips"))
    return P


def leg(c, s):
    side = "R" if s > 0 else "L"
    x = s * 0.10
    P = []
    # baggy thigh (pants), wider at the top
    P.append(tag(limb("thigh", (x, 0, 0.92), (x, 0, 0.49),
                      [(0.0, 0.102, 0.108), (0.25, 0.106, 0.110), (0.55, 0.098, 0.102), (0.85, 0.084, 0.088),
                       (1.0, 0.078, 0.082)], c["pants"], n=14, up_hint=(0, 1, 0)), "thigh_" + side))
    # cargo pocket on the outer thigh: body, flap, button, side pleat
    ox = x + s * 0.100
    P.append(tag(kit.box("cargo", (0.030, 0.115, 0.135), loc=(ox, 0.010, 0.665), color=c["pants_dark"], bev=0.008,
                         tone=0.05), "thigh_" + side))
    P.append(tag(kit.box("cargo_flap", (0.036, 0.120, 0.038), loc=(ox + s * 0.004, 0.010, 0.735), rot=(0, s * 0.08, 0),
                         color=c["pants"], bev=0.006, tone=0.05), "thigh_" + side))
    P.append(tag(kit.cyl("cargo_btn", 0.007, 0.006, loc=(ox + s * 0.022, 0.010, 0.722), rot=(0, PI / 2, 0),
                         color=c["button"], segs=6, tone=0.0), "thigh_" + side))
    # seam + folds
    for z, rot in ((0.80, 0.25), (0.58, -0.2)):
        P.append(tag(kit.box("fold", (0.11, 0.012, 0.010), loc=(x, 0.094, z), rot=(0, 0, rot), color=c["pants_dark"],
                             tone=0.03), "thigh_" + side))
    # shin (pants) bunching above the boot
    P.append(tag(limb("shin", (x, 0, 0.51), (x, 0, 0.24),
                      [(0.0, 0.080, 0.084), (0.4, 0.074, 0.078), (0.85, 0.070, 0.074), (1.0, 0.074, 0.078)],
                      c["pants"], n=14, up_hint=(0, 1, 0)), "shin_" + side))
    for z in (0.30, 0.27):
        P.append(tag(limb("bunch", (x, 0, z + 0.012), (x, 0, z - 0.012), [(0, 0.078, 0.082), (1, 0.078, 0.082)],
                          c["pants_dark"], n=14, up_hint=(0, 1, 0), rounded=False), "shin_" + side))
    # knee pad with strap
    P.append(tag(blob("knee_pad", (x, 0.078, 0.50), (0.058, 0.026, 0.068), c["pad"], n=12, rings=6, tone=0.06),
                 "shin_" + side))
    P.append(tag(limb("pad_strap", (x, 0, 0.465), (x, 0, 0.445), [(0, 0.080, 0.086), (1, 0.080, 0.086)], c["strap"],
                      n=14, up_hint=(0, 1, 0), rounded=False), "shin_" + side))
    # boot shaft up to mid-shin, top cuff, laces
    P.append(tag(limb("boot_shaft", (x, 0.008, 0.07), (x, 0.004, 0.27),
                      [(0.0, 0.066, 0.078), (0.5, 0.064, 0.072), (1.0, 0.070, 0.076)], c["boot"], n=14,
                      up_hint=(0, 1, 0), rounded=False), "shin_" + side))
    P.append(tag(limb("boot_cuff", (x, 0.004, 0.255), (x, 0.004, 0.285), [(0, 0.075, 0.081), (1, 0.073, 0.079)],
                      c["boot_dark"], n=14, up_hint=(0, 1, 0), rounded=False), "shin_" + side))
    P.append(tag(kit.box("tongue", (0.040, 0.012, 0.19), loc=(x, 0.080, 0.175), rot=(-0.05, 0, 0),
                         color=c["boot_dark"], tone=0.03), "shin_" + side))
    for i in range(6):
        z = 0.10 + i * 0.03
        for d in (-1, 1):
            P.append(tag(kit.box("lace", (0.050, 0.006, 0.006), loc=(x, 0.088, z), rot=(0, d * 0.45, 0),
                                 color=c["lace"], tone=0.0), "shin_" + side))
        for d in (-1, 1):
            P.append(tag(kit.cyl("eyelet", 0.005, 0.004, loc=(x + d * 0.024, 0.086, z), rot=(PI / 2, 0, 0),
                                 color=c["metal"], segs=6, tone=0.0), "shin_" + side))
    # foot: chunky boot body (heel to ball), sole with lugs, toe cap on the toe bone
    foot = [(-0.085, 0.060, 0.050, 0.085), (-0.04, 0.064, 0.055, 0.110), (0.02, 0.066, 0.058, 0.105),
            (0.075, 0.068, 0.060, 0.080), (0.11, 0.066, 0.058, 0.066)]
    rings = []
    for y, hw, _, h in foot:
        z0 = 0.035
        rings.append([(x + hw * math.cos(a) * (1.0 if math.sin(a) > -0.2 else 1.02), y, z0 + h * 0.5 + h * 0.5 * math.sin(a))
                      for a in [2 * PI * k / 14 for k in range(14)]])
    rings = [[(p[0], p[1], max(p[2], z0)) for p in r] for r in rings]
    P.append(tag(kit.loft("boot_foot", [[(px, py, pz) for px, py, pz in r] for r in rings], c["boot"], tone=0.05),
                 "foot_" + side))
    P.append(tag(blob("toe_cap", (x, 0.135, 0.068), (0.066, 0.075, 0.040), c["boot"], n=14, rings=6), "toe_" + side))
    P.append(tag(blob("toe_scuff", (x, 0.165, 0.072), (0.050, 0.045, 0.030), c["boot_dark"], n=12, rings=5),
                 "toe_" + side))
    P.append(tag(kit.box("sole_heel", (0.140, 0.140, 0.038), loc=(x, -0.025, 0.019), color=c["sole"], bev=0.006),
                 "foot_" + side))
    P.append(tag(kit.box("sole_toe", (0.140, 0.125, 0.034), loc=(x, 0.135, 0.017), color=c["sole"], bev=0.010),
                 "toe_" + side))
    for i in range(7):
        y = -0.08 + i * 0.045
        bone = "foot_" + side if y < 0.08 else "toe_" + side
        P.append(tag(kit.box("lug", (0.146, 0.014, 0.012), loc=(x, y, 0.004), color=c["sole"], tone=0.02), bone))
    P.append(tag(kit.box("welt", (0.148, 0.30, 0.008), loc=(x, 0.04, 0.040), color=c["boot_dark"], tone=0.02),
                 "foot_" + side))
    return P


# ---------------------------------------------------------------- arms and hands
def arm(c, s, arm_points, fingers=True):
    side = "R" if s > 0 else "L"
    sh, el, wr, tip = arm_points(s, 0.0, 1.42)
    P = []
    d = (el - sh).normalized()
    # shoulder cap (jacket) on the upper arm
    P.append(tag(blob("shoulder_cap", sh + d * 0.02 + Vector((0, 0, 0.01)), (0.082, 0.080, 0.072), c["jacket"], n=14,
                      rings=7), "upper_arm_" + side))
    P.append(tag(limb("sleeve_up", sh + d * 0.01, el, [(0.0, 0.074, 0.076), (0.35, 0.072, 0.075), (0.8, 0.064, 0.067),
                                                         (1.0, 0.060, 0.063)], c["jacket"], n=14, up_hint=(0, 1, 0)),
                 "upper_arm_" + side))
    P.append(tag(limb("sleeve_seam", sh + d * 0.06, el - d * 0.02, [(0, 0.066, 0.008), (1, 0.056, 0.008)],
                      c["jacket_dark"], n=8, up_hint=(0, 1, 0), rounded=False), "upper_arm_" + side))
    # forearm: rolled sleeve (fat cuff) then bare skin to the glove
    fd = (wr - el).normalized()
    P.append(tag(limb("sleeve_low", el - fd * 0.01, el + fd * 0.070, [(0, 0.060, 0.063), (1, 0.057, 0.060)],
                      c["jacket"], n=14, up_hint=(0, 1, 0)), "forearm_" + side))
    P.append(tag(limb("roll", el + fd * 0.060, el + fd * 0.105, [(0, 0.064, 0.067), (0.5, 0.068, 0.071), (1, 0.062, 0.065)],
                      c["jacket_light"], n=14, up_hint=(0, 1, 0)), "forearm_" + side))
    P.append(tag(limb("forearm", el + fd * 0.08, wr + fd * 0.01, [(0, 0.047, 0.049), (0.6, 0.041, 0.043), (1, 0.034, 0.036)],
                      c["skin"], n=12, up_hint=(0, 1, 0)), "forearm_" + side))
    # hand: fingerless glove (palm + knuckle band), skin finger ends
    a = (tip - wr).normalized()
    back = Vector((s * 0.5, 0.0, 0.866))
    across = Vector((0.0, 1.0, 0.0))
    P.append(tag(limb("glove_cuff", wr - a * 0.006, wr + a * 0.014, [(0, 0.036, 0.037), (1, 0.035, 0.036)], c["glove"],
                      n=12, up_hint=back, rounded=False), "hand_" + side))
    palm_c = wr + a * 0.040
    P.append(tag(limb("palm", wr + a * 0.004, wr + a * 0.080, [(0, 0.020, 0.038), (0.6, 0.022, 0.045), (1, 0.018, 0.043)],
                      c["glove"], n=10, up_hint=across), "hand_" + side))
    P.append(tag(kit.box("glove_strap", (0.01, 0.01, 0.01), loc=palm_c + back * 0.021, color=c["metal"], tone=0.0),
                 "hand_" + side))
    f_base = wr + a * 0.072
    fb1 = "fingers_1_" + side if fingers else "hand_" + side
    fb2 = "fingers_2_" + side if fingers else "hand_" + side
    for k, off in enumerate((0.027, 0.009, -0.009, -0.026)):
        base = f_base + across * off - back * 0.002
        L1 = 0.036 - (0.004 if k == 3 else 0.0)
        mid = base + a * L1 - back * 0.004
        L2 = 0.034 - (0.008 if k == 3 else 0.0) + (0.002 if k == 1 else 0.0)
        end = mid + a * L2 - back * 0.010
        P.append(tag(limb("finger1", base, mid, [(0, 0.0105, 0.0105), (1, 0.0098, 0.0098)], c["glove"], n=8), fb1))
        P.append(tag(limb("finger2", mid, end, [(0, 0.0092, 0.0092), (1, 0.0080, 0.0080)], c["skin"], n=8), fb2))
        P.append(tag(blob("knuckle", base + back * 0.010, (0.008, 0.008, 0.008), c["glove"], n=6, rings=4), "hand_" + side))
    t0 = wr + a * 0.022 + across * 0.028 - back * 0.006
    t1 = wr + a * 0.064 + across * 0.046 - back * 0.012
    tm = (t0 + t1) * 0.5
    tb1 = "thumb_1_" + side if fingers else "hand_" + side
    tb2 = "thumb_2_" + side if fingers else "hand_" + side
    P.append(tag(limb("thumb1", t0, tm, [(0, 0.013, 0.013), (1, 0.011, 0.011)], c["glove"], n=8), tb1))
    P.append(tag(limb("thumb2", tm, t1 + (t1 - tm) * 0.2, [(0, 0.0105, 0.0105), (1, 0.0090, 0.0090)], c["skin"], n=8), tb2))
    return P


def neck(c):
    return [tag(limb("neck", (0, 0.0, 1.45), (0, 0.008, 1.60), [(0, 0.056, 0.056), (0.6, 0.052, 0.054), (1, 0.050, 0.054)],
                     c["skin"], n=14, up_hint=(0, 1, 0)), "neck"),
            tag(kit.box("adam", (0.020, 0.012, 0.020), loc=(0, 0.052, 1.53), rot=(0.3, 0, 0), color=c["skin"], bev=0.004,
                        tone=0.02), "neck")]


# ---------------------------------------------------------------- assembly
def build_body(look, arm_points, scale=(1.0, 1.0, 1.0), fingers=True, name="body"):
    c = dict(PLAYER)
    c.update(look or {})
    parts = []
    import head as hq_head
    parts += [tag(o, "head") for o in hq_head.build(c)]
    parts += neck(c)
    parts += torso(c)
    parts += strap(c)
    parts += hips_and_belt(c)
    for s in (-1, 1):
        parts += leg(c, s)
        parts += arm(c, s, arm_points, fingers)
    obj = kit.join(parts, name)
    if scale != (1.0, 1.0, 1.0):
        for v in obj.data.vertices:
            v.co = Vector((v.co.x * scale[0], v.co.y * scale[1], v.co.z * scale[2]))
    kit.atlas(obj)
    return obj


def bone_of_vertex(obj):
    """Debug helper: count vertices per bone group."""
    counts = {}
    for v in obj.data.vertices:
        for g in v.groups:
            name = obj.vertex_groups[g.group].name
            counts[name] = counts.get(name, 0) + 1
    return counts


if __name__ == "__main__":
    pass
