"""Detailed low-poly horse mesh (R51-01).

Every part is rigidly skinned (weight 1.0) to exactly one bone.
- Torso joins (`hips<->spine`, `spine<->chest`) use exact axial cross-sections at the joint plane
  and deep inner overlap sleeves (+/-0.14 m) so rest and +/-15 deg bends stay seamless.
- Chest breast swellings and groove are sculpted directly on the chest mesh surface (no knobs).
- Eyes sit in shallow orbital sockets under brow ridges with flat highlights; nostrils sit flush
  behind slightly raised rims.
- Continuous mane on `neck` overlaps >30% at the root, hugs within 2 cm of the neck, and ends in
  varied hair-like tips.
- `dapple` adds >=50 varied 4-9 cm grey dapple spots (<=4 tris each, no white) on rump/barrel/shoulder.
"""
import math
import random

import bmesh
import common  # noqa: E402
from mathutils import Vector

DAPPLE_SEED = 5151  # fixed seed: every build gives the same dapples

COATS = {
    "bay": {
        "body": "horse_brown",
        "shade": "leather",
        "mane": "tire_black",
        "points": "tire_black",
        "hoof": "tire_black",
        "muzzle": "horse_dark",
        "marking": "white",
        "ear_inner": "dog_cream",
        "eye": "tire_black",
        "eyelid": "horse_brown",
        "socks": {"FR": 0.25, "BL": 0.28},
        "blaze": "star_blaze",
        "dapple": False,
    },
    "chestnut": {
        "body": "rust",
        "shade": "horse_brown",
        "mane": "leaf_orange",
        "points": "rust",
        "hoof": "bark_dark",
        "muzzle": "horse_brown",
        "marking": "white",
        "ear_inner": "dog_cream",
        "eye": "tire_black",
        "eyelid": "rust",
        "socks": {"FL": 0.25, "BL": 0.28, "BR": 0.28},
        "blaze": "full_blaze",
        "dapple": False,
    },
    "black": {
        "body": "horse_dark",
        "shade": "tire_black",
        "mane": "hair_dark",
        "points": "tire_black",
        "hoof": "shoe_dark",
        "muzzle": "horse_dark",
        "marking": "white",
        "ear_inner": "rock_dark",
        "eye": "tire_black",
        "eyelid": "rock_dark",
        "socks": {},
        "blaze": "star_snip",
        "dapple": False,
    },
    "dapple": {
        "body": "rock_light",
        "shade": "concrete_grey",
        "mane": "white",
        "points": "concrete_grey",
        "hoof": "rock_dark",
        "muzzle": "concrete_grey",
        "marking": "white",
        "ear_inner": "concrete_grey",
        "eye": "tire_black",
        "eyelid": "rock_light",
        "socks": {},
        "blaze": "full_blaze",
        "dapple": True,
    },
}


def _tangent_frame(pts, i):
    """Sagittal-friendly orthonormal frame (side, up, tangent) at station i."""
    if i == 0:
        t = pts[1] - pts[0]
    elif i == len(pts) - 1:
        t = pts[-1] - pts[-2]
    else:
        t = pts[i + 1] - pts[i - 1]
    t = t.normalized() if t.length > 1e-6 else Vector((0.0, 1.0, 0.0))
    ref_x = Vector((1.0, 0.0, 0.0))
    if abs(t.dot(ref_x)) > 0.92:
        ref_x = Vector((0.0, 1.0, 0.0))
    up = ref_x.cross(t).normalized()
    side = t.cross(up).normalized()
    return side, up, t


def _loft(stations, default_color, segs=10, face_color=None, cap_start=True, cap_end=True, axial_y=False):
    """Build a lofted bmesh. Hidden internal caps can be disabled with cap_start/cap_end."""
    pts = [Vector(s[0]) for s in stations]
    bm = common.new_bm()
    rings = []
    for idx, st in enumerate(stations):
        pos = pts[idx]
        rx, r_top, r_bot = st[1], st[2], st[3]
        if axial_y:
            side, up = Vector((1.0, 0.0, 0.0)), Vector((0.0, 0.0, 1.0))
        else:
            side, up, _ = _tangent_frame(pts, idx)
        ring = []
        for s_i in range(segs):
            ang = 2.0 * math.pi * (s_i + 0.5) / segs
            ca = math.cos(ang)
            sa = math.sin(ang)
            ry = r_top if sa >= 0.0 else r_bot
            offset = side * (ca * max(rx, 0.002)) + up * (sa * max(ry, 0.002))
            ring.append(bm.verts.new(pos + offset))
        rings.append(ring)

    import palette  # noqa: E402
    layer = bm.faces.layers.int[common.LAYER]

    def set_col(face, col):
        face[layer] = palette.key_of(col)

    for r_idx, (r0, r1) in enumerate(zip(rings, rings[1:])):
        for s_i in range(segs):
            s_j = (s_i + 1) % segs
            f = bm.faces.new([r0[s_i], r0[s_j], r1[s_j], r1[s_i]])
            col = default_color
            if face_color is not None:
                ang = 2.0 * math.pi * (s_i + 1.0) / segs
                c = f.calc_center_median()
                col = face_color(r_idx, s_i, ang, c) or default_color
            set_col(f, col)

    if cap_start:
        f_start = bm.faces.new(list(reversed(rings[0])))
        c = f_start.calc_center_median()
        col = face_color(-1, 0, 0.0, c) if face_color else default_color
        set_col(f_start, col or default_color)
    if cap_end:
        f_end = bm.faces.new(rings[-1])
        c = f_end.calc_center_median()
        col = face_color(len(rings) - 1, 0, 0.0, c) if face_color else default_color
        set_col(f_end, col or default_color)

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def _symmetric_loft(pts_radii, color, segs=10, face_color=None, cap_start=True, cap_end=True):
    stations = [(p, rx, rz, rz) for p, rx, rz in pts_radii]
    return _loft(stations, color, segs=segs, face_color=face_color, cap_start=cap_start, cap_end=cap_end)


def _bilinear(vs, u, v):
    """Point on a quad's surface at (u, v) in 0..1 (vs in ring order)."""
    a = vs[0].co.lerp(vs[1].co, u)
    b = vs[3].co.lerp(vs[2].co, u)
    return a.lerp(b, v)


def _band_tris(outer_uv, inner_uv):
    """Triangles (as ('o'|'i', index) triples) that fill the band between two ccw cycles."""
    n, m = len(outer_uv), len(inner_uv)

    def d2(p, q):
        return (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2

    _, bi, bj = min((d2(outer_uv[a], inner_uv[b]), a, b) for a in range(n) for b in range(m))
    oo = [(bi + k) % n for k in range(n)]
    ii = [(bj + k) % m for k in range(m)]
    tris = []
    i = j = 0
    while i < n or j < m:
        if i < n and (j >= m or d2(outer_uv[oo[(i + 1) % n]], inner_uv[ii[j % m]])
                      <= d2(inner_uv[ii[(j + 1) % m]], outer_uv[oo[i % n]])):
            tris.append((("o", oo[i % n]), ("o", oo[(i + 1) % n]), ("i", ii[j % m])))
            i += 1
        else:
            tris.append((("o", oo[i % n]), ("i", ii[(j + 1) % m]), ("i", ii[j % m])))
            j += 1
    return tris


def _band_is_valid(outer_uv, inner_uv, tris):
    """Every band triangle must be real and the band must fill the square minus the spot exactly."""
    def coord(ref):
        return outer_uv[ref[1]] if ref[0] == "o" else inner_uv[ref[1]]

    def area(a, b, c):
        return 0.5 * abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))

    total = 0.0
    for tri in tris:
        ap = [coord(r) for r in tri]
        ar = area(*ap)
        if ar < 1e-9:
            return False
        total += ar
    poly = 0.5 * abs(sum(
        inner_uv[k][0] * inner_uv[(k + 1) % len(inner_uv)][1] - inner_uv[(k + 1) % len(inner_uv)][0] * inner_uv[k][1]
        for k in range(len(inner_uv))))
    return abs(total - (1.0 - poly)) < 1e-6


def _emit_band(bm, tris, outer, inner, normal, base_col, spot_col, layer):
    """Make the spot face (spot colour) and the band faces (base colour), all facing like the quad."""
    f_spot = bm.faces.new(inner)
    if f_spot.normal.dot(normal) < 0:
        f_spot.normal_flip()
    f_spot[layer] = spot_col
    for tri in tris:
        pts = [outer[ref[1]] if ref[0] == "o" else inner[ref[1]] for ref in tri]
        f = bm.faces.new(pts)
        if f.normal.dot(normal) < 0:
            f.normal_flip()
        f[layer] = base_col


def _place_spot(bm, vs, normal, base_col, rng, layer, spot_col):
    """Replace one quad by a 5- or 6-sided grey spot inside it (3-4 spot tris, never overlapping).

    Spot centre, size, angle and rounding are random (seeded), so the spots do not sit on a grid.
    Every spot point lies on the quad's own surface (bilinear), and the band between the quad
    border and the spot is checked in (u, v) space first, so nothing folds, overlaps or floats.
    Returns False (quad left unchanged) when the spot cannot be placed cleanly.
    """
    e_u = 0.5 * ((vs[1].co - vs[0].co).length + (vs[2].co - vs[3].co).length)
    e_v = 0.5 * ((vs[3].co - vs[0].co).length + (vs[2].co - vs[1].co).length)
    if min(e_u, e_v) < 0.05:
        return False
    radius_m = rng.uniform(0.022, 0.045)  # 4.4-9 cm across
    ru = min(0.28, radius_m / e_u)
    rv = min(0.28, radius_m / e_v)
    cu = 0.5 + rng.uniform(-0.06, 0.06)
    cv = 0.5 + rng.uniform(-0.06, 0.06)
    n = rng.choice((5, 6))
    step = 2.0 * math.pi / n
    theta0 = rng.uniform(0.0, 2.0 * math.pi)
    angles = sorted(theta0 + k * step + rng.uniform(-0.3, 0.3) * step for k in range(n))
    inner_uv = []
    for a in angles:
        r = rng.uniform(0.75, 1.0)
        inner_uv.append((cu + ru * r * math.cos(a), cv + rv * r * math.sin(a)))
    outer_uv = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
    tris = _band_tris(outer_uv, inner_uv)
    if not _band_is_valid(outer_uv, inner_uv, tris):
        return False

    inner = [bm.verts.new(_bilinear(vs, u, v)) for u, v in inner_uv]
    _emit_band(bm, tris, list(vs), inner, normal, base_col, spot_col, layer)
    return True


def _apply_dapple_spots(bm, z_min=0.96, y_min=-0.88, y_max=0.52, x_min=0.065, skip_rings=(), dense=True, tag="part"):
    """Replace some quads with 5-6 sided grey dapple spots (3-4 tris each, no white).

    Seeded random choice of quads and spot shapes, so every build is the same. Dense on rump
    and barrel, thinning toward shoulder, belly and neck. Returns the number of spots added.
    """
    import palette  # noqa: E402

    rng = random.Random(f"{DAPPLE_SEED}-{tag}")
    layer = bm.faces.layers.int[common.LAYER]
    col_mid = palette.key_of("rock_mid")
    col_concrete = palette.key_of("concrete_grey")
    col_light = palette.key_of("rock_light")

    # Base coat gradient: rock_mid in dense core fading to concrete_grey and rock_light near edges
    for f in bm.faces:
        c = f.calc_center_median()
        if c.z < z_min - 0.06:
            f[layer] = col_light if c.z < 0.80 else col_concrete
        elif c.z < z_min or c.y > 0.44 or c.y < -0.82 or abs(c.x) < x_min:
            f[layer] = col_concrete
        else:
            f[layer] = col_mid

    open_before = {tuple(sorted((e.verts[0].index, e.verts[1].index))) for e in bm.edges if not e.is_manifold}

    spot_count = 0
    for f in list(bm.faces):
        if len(f.verts) != 4:
            continue
        c = f.calc_center_median()
        if c.z < z_min or c.y < y_min or c.y > y_max or abs(c.x) < x_min:
            continue
        if any(abs(c.y - sy) < 0.04 for sy in skip_rings):
            continue
        in_core = (-0.82 <= c.y <= 0.14) and (c.z >= 1.02) and (abs(c.x) >= 0.11)
        if dense:
            take = 0.80 if in_core else 0.40
        else:
            take = 0.45
        if rng.random() > take:
            continue
        base_col = f[layer]
        vs = list(f.verts)
        normal = f.normal.copy()
        # Real dapples are LIGHTER than the coat around them; on the lighter edges they fade out.
        spot_col = col_light if rng.random() < 0.6 else col_concrete
        bm.faces.remove(f)
        if _place_spot(bm, vs, normal, base_col, rng, layer, spot_col):
            spot_count += 1
        else:
            bm.faces.new(vs)[layer] = base_col

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.verts.index_update()
    open_after = {tuple(sorted((e.verts[0].index, e.verts[1].index))) for e in bm.edges if not e.is_manifold}
    if open_after != open_before:
        raise RuntimeError(f"Dapple split altered open boundary edges: {len(open_after)} != {len(open_before)}")
    return spot_count


def _body_color_fn(coat, allow_shade=True):
    def fn(r_idx, s_i, ang, c):
        if coat["dapple"]:
            return "concrete_grey" if c.z < 0.96 else "rock_mid"
        if allow_shade and math.sin(ang) < -0.68:
            return coat["shade"]
        return coat["body"]
    return fn


def _make_hoof(x, y_center, hoof_col, wall_col):
    """Flared equine hoof resting flat on z = 0.000."""
    stations = [
        ((x, y_center - 0.022, 0.080), 0.035, 0.036, 0.035),
        ((x, y_center - 0.008, 0.062), 0.043, 0.048, 0.040),
        ((x, y_center + 0.008, 0.030), 0.052, 0.062, 0.046),
        ((x, y_center + 0.018, 0.000), 0.058, 0.074, 0.050),
    ]
    bm = common.new_bm()
    segs = 8
    rings = []
    for pos, rx, ry_f, ry_b in stations:
        cx, cy, cz = pos
        ring = []
        for s_i in range(segs):
            ang = 2.0 * math.pi * (s_i + 0.5) / segs
            ca = math.cos(ang)
            sa = math.sin(ang)
            ry = ry_f if sa >= 0.0 else ry_b
            ring.append(bm.verts.new((cx + ca * rx, cy + sa * ry, cz)))
        rings.append(ring)

    import palette  # noqa: E402
    layer = bm.faces.layers.int[common.LAYER]
    for r_idx, (r0, r1) in enumerate(zip(rings, rings[1:])):
        col = wall_col if r_idx == 0 else hoof_col
        key = palette.key_of(col)
        for s_i in range(segs):
            s_j = (s_i + 1) % segs
            f = bm.faces.new([r0[s_i], r0[s_j], r1[s_j], r1[s_i]])
            f[layer] = key
    # Keep sole closed on z=0.000; top cap is buried inside pastern
    f_bot = bm.faces.new(rings[-1])
    f_bot[layer] = palette.key_of(hoof_col)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def _make_leg_parts(coat):
    """Build upper, lower, and hoof parts for all 4 legs with rounded joint domes."""
    parts = []
    spots = 0
    for leg, x in (("FL", -0.160), ("FR", 0.160)):
        upper_col = _body_color_fn(coat, allow_shade=False)
        bm_up = _loft([
            ((x, 0.37, 1.15), 0.068, 0.095, 0.095),
            ((x, 0.37, 1.00), 0.092, 0.125, 0.118),
            ((x, 0.35, 0.84), 0.080, 0.095, 0.108),
            ((x, 0.37, 0.68), 0.060, 0.066, 0.066),
            ((x, 0.38, 0.54), 0.050, 0.052, 0.052),
            ((x, 0.38, 0.50), 0.048, 0.050, 0.050),
            ((x, 0.38, 0.456), 0.024, 0.026, 0.026),
        ], coat["body"], segs=8, face_color=upper_col, cap_start=False, cap_end=False)
        if coat["dapple"]:
            spots += _apply_dapple_spots(bm_up, z_min=0.86, y_min=0.22, y_max=0.50, x_min=0.14, dense=False, tag="up_" + leg)
        parts.append((f"upper_{leg}", bm_up))

        sock_z = coat["socks"].get(leg, -1.0)

        def lower_col_front(r_idx, s_i, ang, c, sz=sock_z):
            if c.z < sz:
                return coat["marking"]
            if coat["dapple"]:
                return "rock_light" if c.z > 0.32 else "concrete_grey"
            return coat["points"] if c.z < 0.48 else coat["body"]

        parts.append((f"lower_{leg}", _loft([
            ((x, 0.38, 0.544), 0.024, 0.026, 0.026),
            ((x, 0.38, 0.50), 0.047, 0.049, 0.049),
            ((x, 0.38, 0.44), 0.038, 0.040, 0.042),
            ((x, 0.375, 0.30), 0.031, 0.034, 0.036),
            ((x, 0.37, 0.17), 0.038, 0.040, 0.042),
            ((x, 0.37, 0.14), 0.042, 0.044, 0.045),
            ((x, 0.37, 0.105), 0.024, 0.026, 0.026),
        ], coat["points"], segs=8, face_color=lower_col_front, cap_start=False, cap_end=False)))

        pastern_col = coat["marking"] if sock_z > 0.0 else coat["points"]
        parts.append((f"paw_{leg}", _loft([
            ((x, 0.37, 0.175), 0.022, 0.024, 0.024),
            ((x, 0.37, 0.14), 0.041, 0.043, 0.043),
            ((x, 0.40, 0.095), 0.035, 0.037, 0.037),
            ((x, 0.425, 0.062), 0.040, 0.042, 0.040),
        ], pastern_col, segs=8, cap_start=False, cap_end=False)))
        parts.append((f"paw_{leg}", _make_hoof(x, 0.435, coat["hoof"], pastern_col)))

    # Hind legs: hock under point of buttock, near-vertical hind cannon
    for leg, x in (("BL", -0.175), ("BR", 0.175)):
        upper_col = _body_color_fn(coat, allow_shade=False)
        bm_hind = _loft([
            ((x, -0.58, 1.28), 0.090, 0.140, 0.140),
            ((x, -0.58, 1.13), 0.122, 0.185, 0.185),
            ((x, -0.51, 0.90), 0.098, 0.155, 0.135),
            ((x, -0.66, 0.72), 0.068, 0.095, 0.105),
            ((x, -0.82, 0.56), 0.050, 0.056, 0.072),
            ((x, -0.82, 0.54), 0.048, 0.050, 0.052),
            ((x, -0.815, 0.496), 0.024, 0.026, 0.026),
        ], coat["body"], segs=8, face_color=upper_col, cap_start=False, cap_end=False)
        if coat["dapple"]:
            spots += _apply_dapple_spots(bm_hind, z_min=0.88, y_min=-0.80, y_max=-0.40, x_min=0.14, dense=False, tag="hind_" + leg)
        parts.append((f"upper_{leg}", bm_hind))

        sock_z = coat["socks"].get(leg, -1.0)

        def lower_col_hind(r_idx, s_i, ang, c, sz=sock_z):
            if c.z < sz:
                return coat["marking"]
            if coat["dapple"]:
                return "rock_light" if c.z > 0.32 else "concrete_grey"
            return coat["points"] if c.z < 0.48 else coat["body"]

        parts.append((f"lower_{leg}", _loft([
            ((x, -0.82, 0.584), 0.024, 0.026, 0.026),
            ((x, -0.82, 0.54), 0.047, 0.049, 0.056),
            ((x, -0.815, 0.44), 0.036, 0.040, 0.042),
            ((x, -0.81, 0.28), 0.032, 0.035, 0.036),
            ((x, -0.802, 0.17), 0.038, 0.040, 0.042),
            ((x, -0.80, 0.14), 0.042, 0.044, 0.045),
            ((x, -0.80, 0.105), 0.024, 0.026, 0.026),
        ], coat["points"], segs=8, face_color=lower_col_hind, cap_start=False, cap_end=False)))

        pastern_col = coat["marking"] if sock_z > 0.0 else coat["points"]
        parts.append((f"paw_{leg}", _loft([
            ((x, -0.80, 0.175), 0.022, 0.024, 0.024),
            ((x, -0.80, 0.14), 0.041, 0.043, 0.043),
            ((x, -0.78, 0.095), 0.035, 0.037, 0.037),
            ((x, -0.76, 0.062), 0.040, 0.042, 0.040),
        ], pastern_col, segs=8, cap_start=False, cap_end=False)))
        parts.append((f"paw_{leg}", _make_hoof(x, -0.75, coat["hoof"], pastern_col)))

    return parts, spots


def _head_color_fn(coat):
    blaze = coat["blaze"]

    def fn(r_idx, s_i, ang, c):
        on_top = math.sin(ang) > 0.72 and abs(c.x) < 0.044
        if blaze == "full_blaze" and on_top and r_idx in (1, 2, 3, 4, 5):
            return coat["marking"]
        if blaze == "star_blaze" and on_top and r_idx in (1, 2, 3, 4):
            return coat["marking"]
        if blaze == "star_snip" and on_top and (r_idx == 1 or r_idx == 5):
            return coat["marking"]
        if coat["dapple"]:
            return "rock_light"
        return coat["body"]

    return fn


def _neck_right_x(y, z):
    """Approximate outer +X surface of the neck loft at (y, z) so mane hugs <=2 cm off it."""
    # Neck centerline goes (0.35, 1.24) -> (0.80, 1.70); rx goes 0.175 -> 0.092
    t = max(0.0, min(1.0, (y - 0.35) / 0.45))
    rx = 0.170 * (1.0 - t) + 0.092 * t
    cz = 1.24 * (1.0 - t) + 1.70 * t
    dz = max(0.0, min(1.0, abs(z - cz) / 0.22))
    return rx * math.sqrt(max(0.08, 1.0 - dz * dz * 0.75))


def _make_head_and_neck(coat):
    parts = []
    spots = 0
    body_fn = _body_color_fn(coat)

    bm_neck = _loft([
        ((0.0, 0.25, 1.14), 0.120, 0.135, 0.135),
        ((0.0, 0.35, 1.24), 0.175, 0.240, 0.235),
        ((0.0, 0.46, 1.38), 0.150, 0.215, 0.195),
        ((0.0, 0.59, 1.54), 0.122, 0.180, 0.155),
        ((0.0, 0.71, 1.65), 0.102, 0.145, 0.115),
        ((0.0, 0.80, 1.70), 0.092, 0.112, 0.098),
        ((0.0, 0.85, 1.73), 0.055, 0.062, 0.058),
    ], coat["body"], segs=10, face_color=body_fn, cap_start=False, cap_end=False)
    if coat["dapple"]:
        spots += _apply_dapple_spots(bm_neck, z_min=1.28, y_min=0.34, y_max=0.56, x_min=0.085, dense=False, tag="neck")
    parts.append(("neck", bm_neck))

    # Continuous upper mane sheet hugging outside the right neck surface from withers to poll
    # so zero bare neck or neck-skin clipping ever appears between roots at rest or when grazing.
    mane_sheet = []
    sheet_pts = [
        (0.28, 1.47, 0.090),
        (0.35, 1.52, 0.115),
        (0.43, 1.59, 0.125),
        (0.51, 1.66, 0.125),
        (0.59, 1.72, 0.115),
        (0.67, 1.77, 0.105),
        (0.74, 1.79, 0.090),
        (0.79, 1.80, 0.070),
    ]
    for y_s, z_s, drape_h in sheet_pts:
        z_mid = z_s - drape_h * 0.45
        cx = _neck_right_x(y_s - 0.008, z_mid) + 0.003
        cz = z_mid + 0.006
        mane_sheet.append(((cx, y_s - 0.008, cz), 0.014, drape_h * 0.56, drape_h * 0.54))
    parts.append(("neck", _loft(mane_sheet, coat["mane"], segs=6, cap_start=False)))

    # 12 wide overlapping flat hair locks hanging from the continuous mane sheet (<=1.8 cm off neck)
    strand_specs = [
        # (y_root, z_crest, drop, half_w_root, half_w_tip, y_flow)
        (0.290, 1.48, 0.13, 0.036, 0.018, -0.020),
        (0.335, 1.51, 0.19, 0.038, 0.024, -0.030),
        (0.380, 1.55, 0.15, 0.037, 0.020, -0.026),
        (0.425, 1.59, 0.21, 0.038, 0.024, -0.034),
        (0.470, 1.63, 0.16, 0.037, 0.018, -0.028),
        (0.515, 1.67, 0.22, 0.038, 0.022, -0.036),
        (0.560, 1.70, 0.16, 0.037, 0.018, -0.026),
        (0.605, 1.73, 0.20, 0.037, 0.022, -0.032),
        (0.650, 1.76, 0.14, 0.035, 0.017, -0.024),
        (0.695, 1.78, 0.18, 0.034, 0.020, -0.030),
        (0.735, 1.79, 0.14, 0.032, 0.016, -0.022),
        (0.775, 1.80, 0.12, 0.030, 0.014, -0.016),
    ]
    for y0, z0, drop, rw, tw, yf in strand_specs:
        z_start = z0 - drop * 0.30
        y_start = y0 + yf * 0.30
        z_mid = z0 - drop * 0.66
        y_mid = y0 + yf * 0.66
        z_tip = z0 - drop
        y_tip = y0 + yf
        x_start = _neck_right_x(y_start, z_start) + 0.012
        x_mid = _neck_right_x(y_mid, z_mid) + 0.013
        x_tip = _neck_right_x(y_tip, z_tip) + 0.011
        parts.append(("neck", _loft([
            ((x_start, y_start, z_start), 0.011, rw, rw),
            ((x_mid, y_mid, z_mid), 0.009, rw * 0.88, rw * 0.88),
            ((x_tip, y_tip, z_tip), 0.005, tw, tw),
        ], coat["mane"], segs=4, cap_start=False)))

    # Noble equine head with shallow orbital eye sockets indented at the eyes
    bm_head = _loft([
        ((0.0, 0.73, 1.74), 0.060, 0.060, 0.060),
        ((0.0, 0.80, 1.71), 0.096, 0.095, 0.095),
        ((0.0, 0.89, 1.65), 0.106, 0.100, 0.145),
        ((0.0, 0.99, 1.57), 0.082, 0.078, 0.112),
        ((0.0, 1.08, 1.48), 0.062, 0.062, 0.076),
        ((0.0, 1.16, 1.40), 0.064, 0.056, 0.056),
        ((0.0, 1.21, 1.36), 0.052, 0.040, 0.036),
        ((0.0, 1.235, 1.345), 0.028, 0.020, 0.018),
    ], coat["body"], segs=10, face_color=_head_color_fn(coat), cap_start=False)
    for v in bm_head.verts:
        # Indent shallow eye socket under brow ridge and shallow nostril pocket on muzzle
        if abs(v.co.x) > 0.065 and 0.87 <= v.co.y <= 0.96 and 1.62 <= v.co.z <= 1.69:
            v.co.x -= math.copysign(0.012, v.co.x)
        elif abs(v.co.x) > 0.040 and 1.14 <= v.co.y <= 1.21 and 1.37 <= v.co.z <= 1.43:
            v.co.x -= math.copysign(0.008, v.co.x)
    bmesh.ops.recalc_face_normals(bm_head, faces=list(bm_head.faces))
    parts.append(("head", bm_head))

    # Jaw + crisp mouth line
    parts.append(("jaw", _loft([
        ((0.0, 0.84, 1.59), 0.072, 0.054, 0.064),
        ((0.0, 0.94, 1.51), 0.062, 0.042, 0.054),
        ((0.0, 1.05, 1.42), 0.046, 0.030, 0.038),
        ((0.0, 1.15, 1.335), 0.038, 0.022, 0.028),
        ((0.0, 1.195, 1.315), 0.024, 0.014, 0.016),
    ], coat["body"], segs=6, face_color=lambda r, s, a, c: "rock_light" if coat["dapple"] else coat["body"], cap_start=False)))

    parts.append(("jaw", _symmetric_loft([
        ((0.0, 1.12, 1.385), 0.046, 0.008),
        ((0.0, 1.18, 1.345), 0.042, 0.008),
        ((0.0, 1.215, 1.325), 0.030, 0.007),
    ], "tire_black", segs=6, cap_start=False)))

    # Fuller 3-strand forelock
    forelock_strands = [
        ((0.0, 0.77, 1.81), (0.0, 0.87, 1.79), (0.0, 0.96, 1.66), 0.034),
        ((-0.022, 0.78, 1.80), (-0.030, 0.86, 1.77), (-0.024, 0.93, 1.68), 0.024),
        ((0.022, 0.78, 1.80), (0.030, 0.86, 1.77), (0.024, 0.93, 1.68), 0.024),
    ]
    for p0, p1, p2, w in forelock_strands:
        parts.append(("head", _symmetric_loft([
            (p0, w * 0.75, 0.024),
            (p1, w, 0.022),
            (p2, 0.008, 0.010),
        ], coat["mane"], segs=6, cap_start=False)))

    # Eyes recessed in sockets (<=0.6 cm protrusion) with flat white highlight on eye face,
    # flush angled dark nostrils framed by slightly raised coat-colored nostril rims, and ears.
    for side, s in (("L", -1.0), ("R", 1.0)):
        parts.append(("head", _symmetric_loft([
            ((s * 0.072, 0.875, 1.708), 0.020, 0.014),
            ((s * 0.088, 0.915, 1.700), 0.022, 0.014),
            ((s * 0.082, 0.955, 1.680), 0.014, 0.010),
        ], coat["body"] if not coat["dapple"] else "rock_light", segs=6, cap_start=False)))

        # Dark almond eye with a lighter eyelid rim (black coat: grey rim) and one tiny highlight.
        eye_y, eye_z = 0.915, 1.662
        parts.append(("head", _symmetric_loft([
            ((s * 0.070, eye_y - 0.030, eye_z - 0.002), 0.012, 0.015),
            ((s * 0.070, eye_y, eye_z), 0.024, 0.026),
            ((s * 0.070, eye_y + 0.030, eye_z - 0.002), 0.012, 0.015),
        ], coat["eyelid"], segs=8)))
        parts.append(("head", _symmetric_loft([
            ((s * 0.084, eye_y - 0.024, eye_z), 0.009, 0.011),
            ((s * 0.084, eye_y, eye_z), 0.014, 0.018),
            ((s * 0.084, eye_y + 0.024, eye_z), 0.009, 0.011),
        ], coat["eye"], segs=8)))
        # One flat white highlight spot in the upper front of the eye (about 4% of the eye)
        parts.append(("head", _symmetric_loft([
            ((s * 0.0975, eye_y + 0.008, eye_z + 0.008), 0.0035, 0.0035),
            ((s * 0.0980, eye_y + 0.012, eye_z + 0.010), 0.0025, 0.0025),
        ], "white", segs=4)))

        # Slightly raised nostril rim arching ABOVE/BEHIND the pocket
        rim_col = coat["body"] if not coat["dapple"] else "rock_light"
        parts.append(("head", _symmetric_loft([
            ((s * 0.050, 1.150, 1.428), 0.006, 0.006),
            ((s * 0.056, 1.174, 1.416), 0.007, 0.007),
            ((s * 0.052, 1.196, 1.398), 0.005, 0.005),
        ], rim_col, segs=5)))

        # Flush dark angled nostril opening clearly visible inside the muzzle pocket below the rim
        parts.append(("head", _loft([
            ((s * 0.051, 1.164, 1.404), 0.005, 0.007, 0.007),
            ((s * 0.055, 1.180, 1.394), 0.006, 0.009, 0.009),
            ((s * 0.050, 1.196, 1.384), 0.004, 0.006, 0.006),
        ], "tire_black", segs=5)))

        # Pointed equine ear
        parts.append((f"ear_{side}", _loft([
            ((s * 0.060, 0.765, 1.725), 0.028, 0.024, 0.024),
            ((s * 0.074, 0.780, 1.790), 0.032, 0.024, 0.020),
            ((s * 0.080, 0.795, 1.855), 0.018, 0.014, 0.012),
            ((s * 0.072, 0.805, 1.890), 0.005, 0.004, 0.004),
        ], rim_col, segs=6, face_color=lambda r, si, a, c: coat["ear_inner"] if (math.sin(a) > 0.35 and r in (1, 2)) else (coat["points"] if r == 2 else rim_col), cap_start=False)))

    return parts, spots


def _torso_profile(y):
    """Continuous outer torso cross-section `(center_z, rx, r_top, r_bot)` along Y."""
    pts = [
        (-0.90, 1.24, 0.095, 0.115, 0.115),
        (-0.78, 1.23, 0.220, 0.220, 0.235),
        (-0.58, 1.22, 0.255, 0.250, 0.245),
        (-0.38, 1.20, 0.245, 0.228, 0.225),
        (-0.22, 1.18, 0.242, 0.230, 0.238),  # hips / spine exact join plane
        (-0.08, 1.16, 0.258, 0.250, 0.275),
        (0.04, 1.15, 0.262, 0.268, 0.302),
        (0.14, 1.145, 0.254, 0.295, 0.330),  # spine / chest exact join plane
        (0.28, 1.15, 0.246, 0.342, 0.350),
        (0.41, 1.13, 0.220, 0.302, 0.302),
        (0.50, 1.08, 0.180, 0.225, 0.235),
        (0.56, 1.03, 0.130, 0.145, 0.155),
        (0.575, 1.015, 0.100, 0.118, 0.126),
        (0.590, 1.00, 0.050, 0.068, 0.072),
    ]
    if y <= pts[0][0]:
        _, z, rx, rt, rb = pts[0]
        return z, rx, rt, rb
    if y >= pts[-1][0]:
        _, z, rx, rt, rb = pts[-1]
        return z, rx, rt, rb
    for (y0, z0, rx0, rt0, rb0), (y1, z1, rx1, rt1, rb1) in zip(pts, pts[1:]):
        if y0 <= y <= y1:
            t = (y - y0) / (y1 - y0)
            return (
                z0 + (z1 - z0) * t,
                rx0 + (rx1 - rx0) * t,
                rt0 + (rt1 - rt0) * t,
                rb0 + (rb1 - rb0) * t,
            )
    raise AssertionError("unreachable")


def _station(y, scale=1.0):
    z, rx, rt, rb = _torso_profile(y)
    return ((0.0, y, z), rx * scale, rt * scale, rb * scale)


def _sculpt_chest_pectorals(bm_chest):
    """Shape the chest front surface directly: two broad low swellings with a shallow groove."""
    for v in bm_chest.verts:
        if v.co.y > 0.38 and 0.84 <= v.co.z <= 1.24:
            ax = abs(v.co.x)
            z_w = math.sin(max(0.0, min(1.0, (v.co.z - 0.84) / 0.40)) * math.pi)
            y_w = max(0.0, min(1.0, (v.co.y - 0.38) / 0.16))
            w = z_w * y_w
            if ax < 0.048:
                v.co.y -= 0.022 * w * (1.0 - ax / 0.048)
            elif ax < 0.175:
                swell = math.sin(((ax - 0.048) / 0.127) * math.pi)
                v.co.y += 0.018 * w * swell
                v.co.x += math.copysign(0.012 * w * swell, v.co.x)
    bmesh.ops.recalc_face_normals(bm_chest, faces=list(bm_chest.faces))


def _make_torso_and_tail(coat):
    parts = []
    spots = 0
    body_fn = _body_color_fn(coat)

    bm_hips = _loft([
        _station(-0.90),
        _station(-0.78),
        _station(-0.58),
        _station(-0.38),
        _station(-0.22),
        _station(-0.18, 0.994),
        _station(-0.13, 0.972),
        _station(-0.08, 0.930),
    ], coat["body"], segs=12, face_color=body_fn, cap_end=False, axial_y=True)
    if coat["dapple"]:
        spots += _apply_dapple_spots(bm_hips, z_min=1.00, y_min=-0.84, y_max=-0.24, x_min=0.07, skip_rings=(-0.22,), dense=True, tag="hips")
    parts.append(("hips", bm_hips))

    bm_spine = _loft([
        _station(-0.36, 0.930),
        _station(-0.31, 0.972),
        _station(-0.26, 0.994),
        _station(-0.22),
        _station(-0.08),
        _station(0.04),
        _station(0.14),
        _station(0.18, 0.994),
        _station(0.23, 0.972),
        _station(0.28, 0.930),
    ], coat["body"], segs=12, face_color=body_fn, cap_start=False, cap_end=False, axial_y=True)
    if coat["dapple"]:
        spots += _apply_dapple_spots(bm_spine, z_min=0.98, y_min=-0.20, y_max=0.12, x_min=0.08, skip_rings=(-0.22, 0.14), dense=True, tag="spine")
    parts.append(("spine", bm_spine))

    # Concealed 2-tri marker inside spine so glTF always exports `saddle` in skin.joints
    saddle_bm = common.make_box((0.008, 0.008, 0.002), loc=(0.0, 0.00, 1.22), color=coat["body"])
    parts.append(("saddle", saddle_bm))

    bm_chest = _loft([
        _station(0.00, 0.930),
        _station(0.05, 0.972),
        _station(0.10, 0.994),
        _station(0.14),
        _station(0.28),
        _station(0.41),
        _station(0.50),
        _station(0.56),
        _station(0.575),
        _station(0.590),
    ], coat["body"], segs=12, face_color=body_fn, cap_start=False, axial_y=True)
    _sculpt_chest_pectorals(bm_chest)
    if coat["dapple"]:
        spots += _apply_dapple_spots(bm_chest, z_min=0.98, y_min=0.16, y_max=0.50, x_min=0.08, skip_rings=(0.14,), dense=False, tag="chest")
    parts.append(("chest", bm_chest))

    # Clear withers ridge
    parts.append(("chest", _symmetric_loft([
        ((0.0, 0.17, 1.41), 0.065, 0.036),
        ((0.0, 0.27, 1.462), 0.072, 0.036),
        ((0.0, 0.37, 1.41), 0.065, 0.036),
    ], coat["body"], segs=6, face_color=body_fn, cap_start=False, cap_end=False)))

    # Arched tail dock + upper dock-hair strands
    parts.append(("tail_1", _symmetric_loft([
        ((0.0, -0.82, 1.37), 0.056, 0.056),
        ((0.0, -0.92, 1.35), 0.055, 0.054),
        ((0.0, -0.99, 1.25), 0.050, 0.050),
        ((0.0, -1.01, 1.18), 0.034, 0.034),
    ], coat["mane"], segs=8, cap_start=False, cap_end=False)))
    for s in (-1.0, 1.0):
        parts.append(("tail_1", _symmetric_loft([
            ((s * 0.016, -0.90, 1.34), 0.022, 0.024),
            ((s * 0.034, -0.99, 1.24), 0.026, 0.028),
            ((s * 0.042, -1.03, 1.06), 0.010, 0.012),
        ], coat["mane"], segs=5, cap_start=False)))

    # 6 overlapping, tapered tail strands of varied lengths attached to tail_2
    tail_strands = [
        ((0.0, -0.98, 1.27), (0.0, -1.06, 1.02), (0.0, -1.08, 0.58), 0.034),
        ((-0.024, -0.98, 1.25), (-0.044, -1.06, 0.98), (-0.038, -1.09, 0.66), 0.028),
        ((0.024, -0.98, 1.25), (0.044, -1.06, 0.98), (0.038, -1.09, 0.66), 0.028),
        ((-0.014, -0.99, 1.24), (-0.026, -1.10, 0.94), (-0.020, -1.13, 0.74), 0.024),
        ((0.014, -0.99, 1.24), (0.026, -1.10, 0.94), (0.020, -1.13, 0.74), 0.024),
        ((0.0, -0.97, 1.23), (0.0, -1.02, 1.00), (0.0, -1.04, 0.84), 0.026),
    ]
    for p0, p1, p2, r in tail_strands:
        parts.append(("tail_2", _symmetric_loft([
            (p0, r * 0.85, r * 0.85),
            (p1, r, r * 0.95),
            (p2, 0.008, 0.008),
        ], coat["mane"], segs=4, cap_start=False)))

    return parts, spots


def build_mesh(arm_obj, name, coat_name):
    """Build the skinned horse mesh parented to `arm_obj`."""
    coat = COATS[coat_name]
    torso_parts, s1 = _make_torso_and_tail(coat)
    head_parts, s2 = _make_head_and_neck(coat)
    leg_parts, s3 = _make_leg_parts(coat)
    parts = torso_parts + head_parts + leg_parts
    total_spots = s1 + s2 + s3

    ranges = []
    start = 0
    for bone, bm in parts:
        count = len(bm.verts)
        ranges.append((bone, start, start + count))
        start += count

    combined = common.combine([bm for _, bm in parts])
    bmesh.ops.triangulate(combined, faces=list(combined.faces))
    mesh_obj = common.object_from_bm(combined, name)
    mesh_obj.parent = arm_obj

    for bone, v0, v1 in ranges:
        group = mesh_obj.vertex_groups.get(bone) or mesh_obj.vertex_groups.new(name=bone)
        group.add(list(range(v0, v1)), 1.0, "REPLACE")

    mod = mesh_obj.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = arm_obj
    return mesh_obj, len(parts), total_spots


def triangle_count(mesh_obj):
    return len(mesh_obj.data.polygons)
