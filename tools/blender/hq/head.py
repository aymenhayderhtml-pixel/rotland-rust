"""HQ head for the player: one dense sculpted surface (~10k triangles) plus eyes, lids, brows, ears, hair.

The face is a grid of rings (z) x segments (angle) whose shape comes from HEAD_PROFILE; nose, eye
sockets, brow ridge, cheekbones, lips and chin are smooth bumps/dents on it. Faces are painted skin,
stubble, lip or nostril by position, and the skin is smooth-shaded. Everything goes on the `head` bone.
"""
import math
import random

import bpy
from mathutils import Vector

import kit

PI = math.pi
HEAD_Y = 0.008
RINGS, SEGS = 80, 100

HEAD_PROFILE = [  # z, half width, front depth, back depth
    (1.548, 0.020, 0.052, 0.024),
    (1.560, 0.042, 0.078, 0.048),
    (1.575, 0.058, 0.090, 0.064),
    (1.592, 0.069, 0.097, 0.076),
    (1.612, 0.077, 0.100, 0.087),
    (1.636, 0.083, 0.101, 0.095),
    (1.662, 0.086, 0.100, 0.101),
    (1.690, 0.087, 0.099, 0.105),
    (1.720, 0.086, 0.097, 0.106),
    (1.748, 0.081, 0.090, 0.102),
    (1.770, 0.071, 0.078, 0.092),
    (1.788, 0.054, 0.058, 0.073),
    (1.799, 0.030, 0.032, 0.042),
    (1.803, 0.004, 0.004, 0.005),
]


def _catmull(p0, p1, p2, p3, t):
    return 0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3)


def profile_at(z):
    P = HEAD_PROFILE
    if z <= P[0][0]:
        return P[0][1:]
    if z >= P[-1][0]:
        return P[-1][1:]
    for i in range(len(P) - 1):
        if P[i][0] <= z <= P[i + 1][0]:
            t = (z - P[i][0]) / (P[i + 1][0] - P[i][0])
            a, b = P[max(i - 1, 0)], P[i]
            c, d = P[i + 1], P[min(i + 2, len(P) - 1)]
            return tuple(max(0.002, _catmull(a[k], b[k], c[k], d[k], t)) for k in (1, 2, 3))
    return P[-1][1:]


def g2(x, z, cx, cz, sx, sz):
    return math.exp(-(((x - cx) / sx) ** 2 + ((z - cz) / sz) ** 2))


def face_offset(x, z):
    """Outward displacement (metres) of the front of the face at (x, z)."""
    ax = abs(x)
    d = 0.0
    # nose: bridge -> tip -> base, narrow at the bridge, wider at the wings
    if 1.622 < z < 1.712:
        t = (1.712 - z) / 0.090
        h = 0.004 + 0.030 * math.sin(min(t, 0.78) / 0.78 * PI / 2) ** 1.6
        if t > 0.78:
            h *= max(0.0, 1 - (t - 0.78) / 0.22) ** 0.7
        w = 0.0095 + 0.0095 * t
        d += h * math.exp(-(x / w) ** 2)
    d += 0.009 * g2(ax, z, 0.016, 1.637, 0.008, 0.007)          # nose wings
    d -= 0.004 * g2(ax, z, 0.024, 1.645, 0.007, 0.012)          # groove beside the wings
    d -= 0.012 * g2(ax, z, 0.034, 1.688, 0.017, 0.011)          # eye sockets
    d += 0.007 * g2(ax, z, 0.034, 1.709, 0.026, 0.006)          # brow ridge
    d += 0.004 * g2(ax, z, 0.000, 1.712, 0.012, 0.010)          # glabella
    d += 0.006 * g2(ax, z, 0.057, 1.660, 0.016, 0.016)          # cheekbones
    d -= 0.003 * g2(ax, z, 0.045, 1.628, 0.012, 0.014)          # cheek hollow
    d += 0.006 * g2(ax, z, 0.000, 1.6145, 0.022, 0.0042)        # upper lip
    d -= 0.0035 * g2(ax, z, 0.000, 1.6082, 0.026, 0.0016)       # mouth line
    d += 0.0065 * g2(ax, z, 0.000, 1.6015, 0.019, 0.0045)       # lower lip
    d -= 0.004 * g2(ax, z, 0.000, 1.592, 0.018, 0.004)          # under-lip dip
    d += 0.008 * g2(ax, z, 0.000, 1.574, 0.020, 0.010)          # chin
    d += 0.002 * g2(ax, z, 0.000, 1.622, 0.005, 0.006)          # philtrum ridge
    d -= 0.002 * g2(ax, z, 0.026, 1.612, 0.004, 0.004)          # mouth corners
    return d


def point(z, t):
    hw, yf, yb = profile_at(z)
    s, c = math.sin(t), math.cos(t)
    p = 2.2 + 0.9 * max(0.0, s) ** 1.5
    x = hw * math.copysign(abs(c) ** (2.0 / p), c)
    y = (yf if s > 0 else yb) * math.copysign(abs(s) ** (2.0 / p), s)
    # jaw: a little squarer at the corners low on the face
    if z < 1.63 and s > 0.1:
        x *= 1.0 + 0.05 * math.exp(-((z - 1.592) / 0.02) ** 2) * (1 - s)
    front = max(0.0, s) ** 1.2
    off = face_offset(x, z) * front
    # ears cut nothing; temples slightly flat
    n = Vector((x / max(hw, 1e-4), y / max(yf if s > 0 else yb, 1e-4), 0.0))
    if n.length > 0:
        n.normalize()
    return Vector((x, y + HEAD_Y, z)) + n * off


def _warp(n, lo, hi, dens, periodic=False):
    """n+1 samples (n if periodic) of [lo, hi] spaced by the inverse of the density function."""
    m = 2000
    xs = [lo + (hi - lo) * i / m for i in range(m + 1)]
    cum = [0.0]
    for i in range(m):
        cum.append(cum[-1] + dens(0.5 * (xs[i] + xs[i + 1])))
    out, j = [], 0
    count = n if periodic else n + 1
    for k in range(count):
        target = cum[-1] * k / n
        while j < m - 1 and cum[j + 1] < target:
            j += 1
        f = (target - cum[j]) / max(cum[j + 1] - cum[j], 1e-12)
        out.append(xs[j] + f * (xs[j + 1] - xs[j]))
    return out


def _hash(*v):
    x = math.sin(sum(a * b for a, b in zip(v, (127.1, 311.7, 74.7, 19.3)))) * 43758.5453
    return x - math.floor(x)


def _mix(a, b, f):
    ca, cb = kit.rgb(a), kit.rgb(b)
    return "#" + "".join(f"{int(round((x * (1 - f) + y * f) * 255)):02x}" for x, y in zip(ca, cb))


def hairline(front, side):
    """z of the hairline at a point on the head (front = sin of angle, side = |cos|)."""
    if front > 0.42:
        return 1.744 - 0.016 * (1 - front)              # forehead, slightly lower at the temples
    if front > 0.22:
        return 1.735 - 0.03 * (0.42 - front) / 0.20      # temple corner
    if front > 0.06:
        return 1.648                                     # sideburn in front of the ear
    if front > -0.35:
        return 1.700                                     # over the ear
    return 1.635                                         # back of the head / nape


def upper_lip_top(x):
    ax = abs(x)
    return 1.6178 - 0.0040 * (ax / 0.024) ** 2 - 0.0011 * math.exp(-(x / 0.0035) ** 2) + 0.0006 * math.exp(
        -((ax - 0.0055) / 0.003) ** 2)


def region(x, z, front, side, seed):
    """Paint: 'skin', 'beard', 'lip', 'mouth', 'hair'."""
    ax = abs(x)
    jit = (_hash(x * 900, z * 900, seed) - 0.5) * 0.008
    if z > hairline(front, side) + 0.002:
        return "hair"
    if front > 0.55:
        if ax < 0.0225 and abs(z - 1.6082) < 0.0008:
            return "mouth"
        if ax < 0.0245 and 1.6082 <= z < upper_lip_top(x):
            return "lip"
        if ax < 0.0215 and 1.5985 + 0.0045 * (ax / 0.0215) ** 2 < z < 1.6082:
            return "lip"
    if beard_cover(x, z, front) > 0.002:
        return "fade"          # skin under the stubble shell: a darker shadow so no light gaps show
    return "skin"


def beard_top(ax, front):
    if front >= 0.0:
        base = 1.648 + 0.006 * (1 - front)
        if front > 0.5:
            base = min(base, 1.6235 + max(0.0, ax - 0.022) * 1.4)
        return base
    if front > -0.10:
        return 1.652
    f = min(1.0, (-0.10 - front) / 0.45)
    return 1.652 + (1.598 - 1.652) * _smooth01(f)


def beard_cover(x, z, front):
    """Signed distance (m) inside the stubble area: below its top line, outside the lips, off the back."""
    ax = abs(x)
    d = beard_top(ax, front) - z
    if front > 0.3:
        e = math.sqrt((x / 0.0262) ** 2 + ((z - 1.6080) / 0.0098) ** 2)
        d = min(d, (e - 1) * 0.011)
    d = min(d, (front + 0.62) * 0.06)
    return d


def beard_shell(c, face):
    """Stubble: a thin skin over the face grid that rises 1.4 mm where the beard is and sinks below the skin at
    its edge, so the edge is a clean curved line instead of square steps."""
    me = face.data
    n_rings = next(i for i in range(RINGS + 1) if me.vertices[i * SEGS].co.z > 1.685)
    rings = []
    for i in range(n_rings + 1):
        ring = []
        for k in range(SEGS):
            v = me.vertices[i * SEGS + k]
            p = v.co
            t = math.atan2(p.y - HEAD_Y, p.x)
            cov = beard_cover(p.x, p.z, math.sin(t))
            grow = -0.0018 + 0.0032 * _smooth01((cov + 0.0006) / 0.0035)
            ring.append(Vector(p) + Vector(v.normal) * grow)
        rings.append(ring)
    return kit.loft("stubble", rings, c["beard"], closed_ends=False, tone=0.10, smooth=True)


def face_mesh(c):
    zs = _warp(RINGS, 1.548, 1.803, lambda z: 1 + 1.3 * math.exp(-((z - 1.645) / 0.055) ** 2))
    ts = _warp(SEGS, -PI / 2, 1.5 * PI, lambda t: 1 + 2.2 * math.exp(-((t - PI / 2) / 0.75) ** 2), periodic=True)
    verts, faces, mats = [], [], []
    for z in zs:
        for t in ts:
            verts.append(point(z, t))
    bottom = len(verts)
    verts.append(Vector((0, 0.010 + HEAD_Y, 1.545)))
    top = len(verts)
    verts.append(Vector((0, -0.004 + HEAD_Y, 1.8045)))
    names = ["skin", "beard", "lip", "mouth", "hair", "fade"]
    for i in range(RINGS):
        for k in range(SEGS):
            k2 = (k + 1) % SEGS
            f = (i * SEGS + k, i * SEGS + k2, (i + 1) * SEGS + k2, (i + 1) * SEGS + k)
            faces.append(f)
            cx = sum(verts[j].x for j in f) / 4
            cz = sum(verts[j].z for j in f) / 4
            tm = ts[k] + 0.5 * (((ts[k2] - ts[k]) % (2 * PI)))
            mats.append(names.index(region(cx, cz, math.sin(tm), abs(math.cos(tm)), i * SEGS + k)))
    for k in range(SEGS):
        faces.append((bottom, (k + 1) % SEGS, k))
        mats.append(1)
        faces.append(((RINGS) * SEGS + k, (RINGS) * SEGS + (k + 1) % SEGS, top))
        mats.append(4)
    me = bpy.data.meshes.new("face")
    me.from_pydata([tuple(v) for v in verts], [], faces)
    me.validate()
    for col, tone in ((c["skin"], 0.012), (c["beard"], 0.09), (_mix(c["skin"], c["lip"], 0.75), 0.015), ("#4a2a24", 0.0),
                      (c["hair"], 0.06), (_mix(c["skin"], c["beard"], 0.6), 0.03)):
        me.materials.append(kit.mat(col, tone, smooth=True))
    for poly, m in zip(me.polygons, mats):
        poly.material_index = m
    obj = bpy.data.objects.new("face", me)
    bpy.context.scene.collection.objects.link(obj)
    kit._fix_normals(obj)
    me.update()
    return obj, verts


def surface_y(verts, x, z):
    """Front surface y near (x, z), from the face grid."""
    best, by = 1e9, 0.1
    for v in verts:
        if v.y < 0.03:
            continue
        d = (v.x - x) ** 2 + (v.z - z) ** 2
        if d < best:
            best, by = d, v.y
    return by


def blob(name, center, radii, color, n=16, rings=10, tone=0.02, smooth=False):
    c = Vector(center)
    rs = []
    for k in range(1, rings):
        th = PI * k / rings
        rs.append([c + Vector((radii[0] * math.sin(th) * math.cos(2 * PI * i / n),
                               radii[1] * math.sin(th) * math.sin(2 * PI * i / n),
                               -radii[2] * math.cos(th))) for i in range(n)])
    v = [c + Vector((0, 0, -radii[2]))] + [p for r in rs for p in r] + [c + Vector((0, 0, radii[2]))]
    f = [(0, 1 + (i + 1) % n, 1 + i) for i in range(n)]
    for k in range(len(rs) - 1):
        b0, b1 = 1 + k * n, 1 + (k + 1) * n
        for i in range(n):
            j = (i + 1) % n
            f.append((b0 + i, b0 + j, b1 + j, b1 + i))
    top = len(v) - 1
    last = 1 + (len(rs) - 1) * n
    f += [(last + i, last + (i + 1) % n, top) for i in range(n)]
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(p) for p in v], [], f)
    me.materials.append(kit.mat(color, tone, smooth=smooth))
    obj = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(obj)
    kit._fix_normals(obj)
    return obj


def strand(base, d, length, w, color, bend=None, sides=5, tone=0.08):
    """Tapered hair strand: base -> mid (bent) -> tip."""
    d = Vector(d).normalized()
    bend = Vector(bend) if bend is not None else Vector((0, 0, 0))
    ref = Vector((0, 0, 1)) if abs(d.z) < 0.9 else Vector((1, 0, 0))
    s1 = d.cross(ref).normalized()
    s2 = d.cross(s1).normalized()
    mid = base + d * length * 0.55 + bend * length * 0.25
    tip = base + d * length + bend * length * 0.6
    rings = []
    for c, r in ((base, w), (mid, w * 0.6)):
        rings.append([c + (s1 * math.cos(2 * PI * k / sides) + s2 * math.sin(2 * PI * k / sides) * 0.55) * r
                      for k in range(sides)])
    v = rings[0] + rings[1] + [tip]
    f = [tuple(reversed(range(sides)))]
    for k in range(sides):
        k2 = (k + 1) % sides
        f.append((k, k2, sides + k2, sides + k))
        f.append((sides + k, sides + k2, 2 * sides))
    return kit.mesh_obj("strand", v, f, color, tone, smooth=True)


def head_parts(c):
    P = []
    face, verts = face_mesh(c)
    P.append(face)
    P.append(beard_shell(c, face))
    # eyes: eyeball, iris, pupil, a catch light; upper and lower lids; lash line
    for s in (-1, 1):
        ex, ez = s * 0.0340, 1.6885
        ey = surface_y(verts, ex, ez) - 0.0058
        P.append(blob("eyeball", (ex, ey, ez), (0.0125, 0.0105, 0.0105), c["eye"], tone=0.0, smooth=True))
        P.append(blob("iris", (ex - s * 0.0006, ey + 0.0098, ez - 0.0004), (0.0060, 0.0016, 0.0060), c["iris"], n=14,
                      rings=6, tone=0.0, smooth=True))
        P.append(blob("pupil", (ex - s * 0.0006, ey + 0.0110, ez - 0.0004), (0.0026, 0.0008, 0.0026), "#121010", n=10,
                      rings=5, tone=0.0, smooth=True))
        P.append(blob("glint", (ex + s * 0.0016, ey + 0.0116, ez + 0.0022), (0.0010, 0.0005, 0.0010), "#ffffff", n=6,
                      rings=4, tone=0.0))
        P.append(blob("lid_up", (ex, ey + 0.0012, ez + 0.0086), (0.0142, 0.0118, 0.0078), c["skin"], tone=0.01,
                      smooth=True))
        P.append(blob("lash", (ex, ey + 0.0030, ez + 0.0030), (0.0138, 0.0105, 0.0016), c["hair"], n=14, rings=6,
                      tone=0.0, smooth=True))
        P.append(blob("lid_low", (ex, ey + 0.0006, ez - 0.0082), (0.0136, 0.0112, 0.0050), c["skin"], tone=0.01,
                      smooth=True))
        # nostrils: two dark openings under the nose tip
        nx = s * 0.0085
        ny = surface_y(verts, nx, 1.6335) - 0.0028
        P.append(blob("nostril", (nx, ny, 1.6315), (0.0036, 0.0050, 0.0018), "#3a2420", n=10, rings=5, tone=0.0,
                      smooth=True))
        # eyebrow: two rows of short strands lying along the brow, thicker at the inner end
        rnd = random.Random(7 + s)
        for row in range(2):
            for k in range(24):
                u = (k + 0.5 * row) / 24
                bx = s * (0.011 + 0.050 * u)
                bz = 1.7065 + 0.0055 * math.sin(u * PI * 0.85) - 0.003 * u + (row - 0.5) * 0.0028 \
                    + rnd.uniform(-0.0008, 0.0008)
                by = surface_y(verts, bx, bz) - 0.0006
                d = Vector((s * (0.85 + 0.15 * u), 0.10, 0.45 - 0.75 * u + rnd.uniform(-0.15, 0.15))).normalized()
                w = 0.0026 * (1.15 - 0.45 * u)
                P.append(strand(Vector((bx, by, bz)), d, rnd.uniform(0.008, 0.012), w, c["hair"],
                                bend=(0, 0.35, -0.25), sides=4, tone=0.05))
        # ear: outer shell, rim, inner bowl, lobe
        ax, ay, az = s * 0.088, -0.004 + HEAD_Y, 1.670
        P.append(blob("ear", (ax, ay, az), (0.010, 0.024, 0.033), c["skin"], n=14, rings=9, smooth=True))
        rim = [Vector((ax + s * 0.004, ay + 0.022 * math.cos(a), az + 0.031 * math.sin(a))) for a in
               [PI * (-0.30 + 1.35 * i / 14) for i in range(15)]]
        P.append(kit.pipe("ear_rim", rim, 0.0038, c["skin"], segs=6, tone=0.01))
        P.append(blob("ear_bowl", (ax + s * 0.0058, ay + 0.003, az - 0.002), (0.0035, 0.013, 0.017), c["skin_dark"],
                      n=12, rings=7, tone=0.0, smooth=True))
        P.append(blob("lobe", (ax + s * 0.002, ay + 0.004, az - 0.030), (0.007, 0.010, 0.009), c["skin"], n=10, rings=6,
                      smooth=True))
    return P, verts


def _smooth01(x):
    x = max(0.0, min(1.0, x))
    return x * x * (3 - 2 * x)


def hair(c, verts):
    """Short hair as one smooth, dense shell that grows out of the hairline (no separate locks)."""
    rings = []
    zs = [1.630 + (1.806 - 1.630) * i / 44 for i in range(45)]
    for z in zs:
        ring = []
        for k in range(96):
            t = 2 * PI * k / 96
            front, side = math.sin(t), abs(math.cos(t))
            p = point(z, t)
            n = Vector((p.x, p.y - HEAD_Y, 0.0))
            n = n.normalized() if n.length > 1e-6 else Vector((0, 0, 1))
            hl = hairline(front, side)
            lift = _smooth01((z - hl + 0.004) / 0.016)
            # thickness: thin at the edge, fuller on top, a little extra at the front (soft swept-back shape)
            body = 0.008 + 0.006 * _smooth01((z - 1.70) / 0.08) + 0.003 * max(0.0, front) * _smooth01((z - 1.75) / 0.04)
            grow = -0.0015 + lift * body
            q = p + n * grow + Vector((0, 0, 0.010 * _smooth01((z - 1.74) / 0.066)))
            sink = 1 - _smooth01((z - (hl - 0.024)) / 0.020)     # well below the hairline: tucked inside the skull
            inner = Vector((p.x * 0.72, (p.y - HEAD_Y) * 0.72 + HEAD_Y, z))
            ring.append(q.lerp(inner, sink))
        rings.append(ring)
    # dome the crown: replace the top rings by a smooth cap over the last full ring (no nub at the pole)
    base_i = next(i for i, z in enumerate(zs) if z > 1.778)
    base = rings[base_i]
    cx = sum(v.x for v in base) / len(base)
    cy = sum(v.y for v in base) / len(base)
    bz = sum(v.z for v in base) / len(base)
    top_z = max(v.z for r in rings for v in r) + 0.002
    dome = []
    for j in range(1, 7):
        a = (PI / 2) * j / 7
        dome.append([Vector((cx + (v.x - cx) * math.cos(a), cy + (v.y - cy) * math.cos(a),
                             bz + (top_z - bz) * math.sin(a))) for v in base])
    rings = rings[:base_i + 1] + dome
    return [kit.loft("hair_cap", rings, c["hair"], tone=0.03, smooth=True)]


def build(c):
    parts, verts = head_parts(c)
    return parts + hair(c, verts)
