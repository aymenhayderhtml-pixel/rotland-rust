"""Detailed low-poly horse mesh (R51-01).

Every part is a closed mesh rigidly skinned (weight 1.0) to exactly one bone.
- Torso joins (`hips<->spine`, `spine<->chest`) use exact axial cross-sections at the joint plane
  and deep inner overlap sleeves (+/-0.14 m) so rest and +/-15 deg bends stay seamless.
- Limb/neck/head joints use overlapping rounded caps centered on the bone pivots.
- Four coats (`bay`, `chestnut`, `black`, `dapple`) share the base anatomy within 2500-4000 tris;
  `dapple` splits flank/rump/shoulder/neck quads into rounded octagonal light spots with darker
  surrounding rings using existing palette colors.
"""
import math

import bmesh
import common  # noqa: E402
from mathutils import Vector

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
        "eye": "shoe_dark",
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
    """Build a closed asymmetric lofted bmesh.

    Each station is `(pos, rx, r_top, r_bot)`. When `axial_y=True`, all rings lie strictly in
    vertical `Y = const` planes (`side=+X`, `up=+Z`) so abutting torso parts match with zero step.
    """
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


def _symmetric_loft(pts_radii, color, segs=10, face_color=None):
    stations = [(p, rx, rz, rz) for p, rx, rz in pts_radii]
    return _loft(stations, color, segs=segs, face_color=face_color)


def _apply_dapple_spots(bm, z_min=1.00, y_min=-0.86, y_max=0.56, x_min=0.085, skip_rings=()):
    """Split selected quads into staggered rounded light dapple spots in a cohesive darker coat."""
    import palette  # noqa: E402

    layer = bm.faces.layers.int[common.LAYER]
    ring_col_mid = palette.key_of("rock_mid")
    ring_col_dark = palette.key_of("rock_dark")
    spot_light = palette.key_of("rock_light")
    spot_white = palette.key_of("white")
    base_grey = palette.key_of("concrete_grey")

    # Cohesive dappled surround: core rump/barrel/shoulder in rock_mid (so quad borders vanish),
    # fading smoothly to concrete_grey and rock_light toward belly, legs, chest front, and neck.
    for f in bm.faces:
        c = f.calc_center_median()
        if c.z < z_min - 0.08:
            f[layer] = spot_light if c.z < 0.80 else base_grey
        elif c.z < z_min or c.y > 0.44 or c.y < -0.82 or abs(c.x) < x_min:
            f[layer] = base_grey
        else:
            f[layer] = ring_col_mid

    candidates = []
    for f in list(bm.faces):
        if len(f.verts) != 4:
            continue
        c = f.calc_center_median()
        if c.z < z_min or c.y < y_min or c.y > y_max or abs(c.x) < x_min:
            continue
        if any(abs(c.y - sy) < 0.04 for sy in skip_rings):
            continue
        h_band = int(round((c.z - 0.90) / 0.13))
        y_band = int(round((c.y + 0.90) / 0.16))
        if (h_band + y_band) % 2 != 0:
            continue
        candidates.append((f, h_band, y_band))

    for f, h_band, y_band in candidates:
        c = f.calc_center_median()
        vs = list(f.verts)
        normal = f.normal.copy()
        shift = ((vs[1].co - vs[0].co) * (0.07 if (h_band % 2) else -0.07)
                 + (vs[2].co - vs[1].co) * (0.06 if (y_band % 2) else -0.06))
        spot_c = c + shift

        # Rounded 6-gon inside the quad: shrink 4 edge midpoints (0.56) and 2 opposite corners (0.45)
        mids = [((vs[i].co + vs[(i + 1) % 4].co) * 0.5) for i in range(4)]
        flip = (h_band + y_band) % 4 == 0
        if flip:
            hex_pts = [
                spot_c + (vs[0].co - spot_c) * 0.45,
                spot_c + (mids[0] - spot_c) * 0.56,
                spot_c + (mids[1] - spot_c) * 0.56,
                spot_c + (vs[2].co - spot_c) * 0.45,
                spot_c + (mids[2] - spot_c) * 0.56,
                spot_c + (mids[3] - spot_c) * 0.56,
            ]
        else:
            hex_pts = [
                spot_c + (mids[0] - spot_c) * 0.56,
                spot_c + (vs[1].co - spot_c) * 0.45,
                spot_c + (mids[1] - spot_c) * 0.56,
                spot_c + (mids[2] - spot_c) * 0.56,
                spot_c + (vs[3].co - spot_c) * 0.45,
                spot_c + (mids[3] - spot_c) * 0.56,
            ]
        bm.faces.remove(f)

        hv = [bm.verts.new(p) for p in hex_pts]
        is_bright = (c.z > 1.12 and -0.78 <= c.y <= 0.36 and (h_band + y_band) % 4 == 0)
        c_col = spot_white if is_bright else spot_light
        r_col = ring_col_mid

        f_center = bm.faces.new(hv)
        if f_center.normal.dot(normal) < 0:
            f_center.normal_flip()
        f_center[layer] = c_col

        if flip:
            outer_tris = [
                (vs[0], vs[1], hv[1]), (vs[0], hv[1], hv[0]),
                (vs[1], vs[2], hv[2]), (vs[1], hv[2], hv[1]),
                (vs[2], hv[3], hv[2]), (vs[2], vs[3], hv[3]),
                (vs[3], hv[4], hv[3]), (vs[3], hv[5], hv[4]),
                (vs[3], vs[0], hv[5]), (vs[0], hv[5], hv[0]),
            ]
        else:
            outer_tris = [
                (vs[0], vs[1], hv[0]), (vs[1], hv[1], hv[0]),
                (vs[1], vs[2], hv[2]), (vs[1], hv[2], hv[1]),
                (vs[2], vs[3], hv[3]), (vs[2], hv[3], hv[2]),
                (vs[3], hv[4], hv[3]), (vs[3], vs[0], hv[5]),
                (vs[3], hv[5], hv[4]), (vs[0], hv[5], hv[0]),
            ]
        for tri in outer_tris:
            nf = bm.faces.new(tri)
            if nf.normal.dot(normal) < 0:
                nf.normal_flip()
            nf[layer] = r_col

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bad_edges = [e for e in bm.edges if not e.is_manifold]
    if bad_edges:
        raise RuntimeError(f"Dapple split produced non-manifold edges: {len(bad_edges)}")
    return bm


def _body_color_fn(coat, allow_shade=True):
    def fn(r_idx, s_i, ang, c):
        if coat["dapple"]:
            if c.z < 0.72:
                return "concrete_grey" if c.z < 0.48 else "rock_light"
            return "concrete_grey"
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
    f_top = bm.faces.new(list(reversed(rings[0])))
    f_top[layer] = palette.key_of(wall_col)
    f_bot = bm.faces.new(rings[-1])
    f_bot[layer] = palette.key_of(hoof_col)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def _make_leg_parts(coat):
    """Build upper, lower, and hoof parts for all 4 legs with rounded joint domes."""
    parts = []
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
        ], coat["body"], segs=8, face_color=upper_col)
        if coat["dapple"]:
            _apply_dapple_spots(bm_up, z_min=0.88, y_min=0.22, y_max=0.50, x_min=0.14)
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
        ], coat["points"], segs=8, face_color=lower_col_front)))

        pastern_col = coat["marking"] if sock_z > 0.0 else coat["points"]
        parts.append((f"paw_{leg}", _loft([
            ((x, 0.37, 0.175), 0.022, 0.024, 0.024),
            ((x, 0.37, 0.14), 0.041, 0.043, 0.043),
            ((x, 0.40, 0.095), 0.035, 0.037, 0.037),
            ((x, 0.425, 0.062), 0.040, 0.042, 0.040),
        ], pastern_col, segs=8)))
        parts.append((f"paw_{leg}", _make_hoof(x, 0.435, coat["hoof"], pastern_col)))

    # Hind legs: hock roughly under point of buttock (y=-0.82), nearly vertical cannon (-0.82 -> -0.80)
    for leg, x in (("BL", -0.175), ("BR", 0.175)):
        upper_col = _body_color_fn(coat, allow_shade=False)
        bm_hind = _loft([
            ((x, -0.58, 1.28), 0.090, 0.140, 0.140),
            ((x, -0.58, 1.13), 0.122, 0.185, 0.185), # broad muscled thigh
            ((x, -0.51, 0.90), 0.098, 0.155, 0.135), # forward stifle
            ((x, -0.66, 0.72), 0.068, 0.095, 0.105), # gaskin sweeping back to hock
            ((x, -0.82, 0.56), 0.050, 0.056, 0.072), # point of hock under buttock
            ((x, -0.82, 0.54), 0.048, 0.050, 0.052), # hock pivot center
            ((x, -0.815, 0.496), 0.024, 0.026, 0.026),
        ], coat["body"], segs=8, face_color=upper_col)
        if coat["dapple"]:
            _apply_dapple_spots(bm_hind, z_min=0.90, y_min=-0.78, y_max=-0.42, x_min=0.14)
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
            ((x, -0.82, 0.54), 0.047, 0.049, 0.056),  # hock pivot + calcaneal point
            ((x, -0.815, 0.44), 0.036, 0.040, 0.042),
            ((x, -0.81, 0.28), 0.032, 0.035, 0.036),  # near-vertical hind cannon
            ((x, -0.802, 0.17), 0.038, 0.040, 0.042),
            ((x, -0.80, 0.14), 0.042, 0.044, 0.045),  # fetlock pivot
            ((x, -0.80, 0.105), 0.024, 0.026, 0.026),
        ], coat["points"], segs=8, face_color=lower_col_hind)))

        pastern_col = coat["marking"] if sock_z > 0.0 else coat["points"]
        parts.append((f"paw_{leg}", _loft([
            ((x, -0.80, 0.175), 0.022, 0.024, 0.024),
            ((x, -0.80, 0.14), 0.041, 0.043, 0.043),
            ((x, -0.78, 0.095), 0.035, 0.037, 0.037),
            ((x, -0.76, 0.062), 0.040, 0.042, 0.040),
        ], pastern_col, segs=8)))
        parts.append((f"paw_{leg}", _make_hoof(x, -0.75, coat["hoof"], pastern_col)))

    return parts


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


def _make_head_and_neck(coat):
    parts = []
    body_fn = _body_color_fn(coat)

    # Arched muscled equine neck starting deeply inside chest
    bm_neck = _loft([
        ((0.0, 0.25, 1.14), 0.120, 0.135, 0.135),
        ((0.0, 0.35, 1.24), 0.175, 0.240, 0.235),
        ((0.0, 0.46, 1.38), 0.150, 0.215, 0.195),
        ((0.0, 0.59, 1.54), 0.122, 0.180, 0.155),
        ((0.0, 0.71, 1.65), 0.102, 0.145, 0.115),
        ((0.0, 0.80, 1.70), 0.092, 0.112, 0.098),
        ((0.0, 0.85, 1.73), 0.055, 0.062, 0.058),
    ], coat["body"], segs=10, face_color=body_fn)
    if coat["dapple"]:
        _apply_dapple_spots(bm_neck, z_min=1.28, y_min=0.34, y_max=0.54, x_min=0.09)
    parts.append(("neck", bm_neck))

    # Continuous closed crest strip from withers (0.28, 1.48) to poll (0.79, 1.79) — all on `neck`
    # so the mane stays attached from poll to withers with zero gap when lowering to graze.
    crest_stations = [
        ((0.012, 0.28, 1.48), 0.024, 0.036, 0.028),
        ((0.018, 0.34, 1.52), 0.028, 0.040, 0.032),
        ((0.022, 0.41, 1.58), 0.030, 0.042, 0.034),
        ((0.022, 0.49, 1.65), 0.030, 0.042, 0.034),
        ((0.022, 0.57, 1.71), 0.028, 0.040, 0.032),
        ((0.020, 0.65, 1.76), 0.026, 0.038, 0.030),
        ((0.016, 0.73, 1.79), 0.024, 0.034, 0.026),
        ((0.012, 0.79, 1.80), 0.018, 0.026, 0.022),
    ]
    parts.append(("neck", _loft(crest_stations, coat["mane"], segs=6)))

    # Continuous overlapping draped mane strands hugging the right side (+X) of the neck
    strand_specs = [
        (0.30, 1.50, 0.16, 0.058),
        (0.37, 1.55, 0.24, 0.066),
        (0.44, 1.61, 0.20, 0.064),
        (0.51, 1.67, 0.26, 0.066),
        (0.58, 1.73, 0.21, 0.064),
        (0.65, 1.77, 0.24, 0.060),
        (0.72, 1.80, 0.18, 0.054),
        (0.78, 1.80, 0.14, 0.046),
    ]
    for y0, z0, drop, width in strand_specs:
        p0 = (0.024, y0, z0 + 0.006)
        p1 = (0.094, y0 - 0.020, z0 - drop * 0.45)
        p2 = (0.114, y0 - 0.045, z0 - drop)
        parts.append(("neck", _loft([
            (p0, 0.016, 0.045, 0.045),
            (p1, 0.014, width, width),
            (p2, 0.005, 0.012, 0.012),
        ], coat["mane"], segs=4)))

    # Noble equine head: deep cheek/jowl, distinct brow, tapered nasal bridge, clean muzzle
    parts.append(("head", _loft([
        ((0.0, 0.73, 1.74), 0.060, 0.060, 0.060),
        ((0.0, 0.80, 1.71), 0.096, 0.095, 0.095),
        ((0.0, 0.89, 1.65), 0.106, 0.100, 0.145),
        ((0.0, 0.99, 1.57), 0.082, 0.078, 0.112),
        ((0.0, 1.08, 1.48), 0.062, 0.062, 0.076),
        ((0.0, 1.16, 1.40), 0.064, 0.056, 0.056),  # nostril flare kept light in center
        ((0.0, 1.21, 1.36), 0.052, 0.040, 0.036),
        ((0.0, 1.235, 1.345), 0.028, 0.020, 0.018),
    ], coat["body"], segs=10, face_color=_head_color_fn(coat))))

    # Jaw: nested cleanly inside cheek, slightly separated at lips for crisp mouth line
    parts.append(("jaw", _loft([
        ((0.0, 0.84, 1.59), 0.072, 0.054, 0.064),
        ((0.0, 0.94, 1.51), 0.062, 0.042, 0.054),
        ((0.0, 1.05, 1.42), 0.046, 0.030, 0.038),
        ((0.0, 1.15, 1.335), 0.038, 0.022, 0.028),
        ((0.0, 1.195, 1.315), 0.024, 0.014, 0.016),
    ], coat["body"], segs=6, face_color=lambda r, s, a, c: "rock_light" if coat["dapple"] else coat["body"])))

    # Crisp dark mouth line between upper lip and lower jaw
    parts.append(("jaw", _symmetric_loft([
        ((0.0, 1.12, 1.385), 0.046, 0.008),
        ((0.0, 1.18, 1.345), 0.042, 0.008),
        ((0.0, 1.215, 1.325), 0.030, 0.007),
    ], "tire_black", segs=6)))

    # Fuller 3-strand forelock sweeping from behind poll between ears onto upper forehead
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
        ], coat["mane"], segs=6)))

    # Brow ridges, larger eyes with pale highlights, two separate nostrils, pointed curved ears
    for side, s in (("L", -1.0), ("R", 1.0)):
        # Sculpted brow ridge arching over the eye
        parts.append(("head", _symmetric_loft([
            ((s * 0.072, 0.88, 1.705), 0.022, 0.016),
            ((s * 0.088, 0.92, 1.695), 0.022, 0.016),
            ((s * 0.082, 0.955, 1.675), 0.014, 0.012),
        ], coat["body"] if not coat["dapple"] else "rock_light", segs=6)))
        # Larger rounded eye + bright highlight dot on upper front edge
        parts.append(("head", _symmetric_loft([
            ((s * 0.082, 0.892, 1.662), 0.014, 0.016),
            ((s * 0.088, 0.915, 1.662), 0.024, 0.024),
            ((s * 0.082, 0.938, 1.662), 0.014, 0.016),
        ], coat["eye"], segs=6)))
        parts.append(("head", common.make_icosphere(
            subdiv=0, radius=(0.008, 0.010, 0.009), loc=(s * 0.098, 0.926, 1.672), color="white"
        )))
        # Two clearly separate nostrils flanking the lighter muzzle bridge
        parts.append(("head", common.make_icosphere(
            subdiv=0, radius=(0.016, 0.020, 0.018), loc=(s * 0.048, 1.182, 1.402), color="tire_black"
        )))
        # Pointed equine ear with inner recess
        parts.append((f"ear_{side}", _loft([
            ((s * 0.060, 0.765, 1.725), 0.028, 0.024, 0.024),
            ((s * 0.074, 0.780, 1.790), 0.032, 0.024, 0.020),
            ((s * 0.080, 0.795, 1.855), 0.018, 0.014, 0.012),
            ((s * 0.072, 0.805, 1.890), 0.005, 0.004, 0.004),
        ], coat["body"] if not coat["dapple"] else "rock_light", segs=6, face_color=lambda r, si, a, c: coat["ear_inner"] if (math.sin(a) > 0.35 and r in (1, 2)) else (coat["points"] if r == 2 else ("rock_light" if coat["dapple"] else coat["body"])))))

    return parts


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
        (0.41, 1.13, 0.218, 0.302, 0.302),
        (0.50, 1.09, 0.165, 0.205, 0.205),
        (0.55, 1.05, 0.105, 0.125, 0.125),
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


def _make_torso_and_tail(coat):
    parts = []
    body_fn = _body_color_fn(coat)

    # Hips: matches spine exactly at y=-0.22 and extends spherical-taper sleeve forward to y=-0.08
    bm_hips = _loft([
        _station(-0.90),
        _station(-0.78),
        _station(-0.58),
        _station(-0.38),
        _station(-0.22),
        _station(-0.18, 0.994),
        _station(-0.13, 0.972),
        _station(-0.08, 0.930),
    ], coat["body"], segs=12, face_color=body_fn, axial_y=True)
    if coat["dapple"]:
        _apply_dapple_spots(bm_hips, z_min=1.02, y_min=-0.84, y_max=-0.25, x_min=0.08, skip_rings=(-0.22,))
    parts.append(("hips", bm_hips))

    # Spine: matching rings at -0.22 and +0.14, with smooth +/-0.14 m inner sleeves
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
    ], coat["body"], segs=12, face_color=body_fn, axial_y=True)
    if coat["dapple"]:
        _apply_dapple_spots(bm_spine, z_min=0.98, y_min=-0.20, y_max=0.12, x_min=0.09, skip_rings=(-0.22, 0.14))
    parts.append(("spine", bm_spine))

    # Concealed 2-tri marker inside spine so glTF always exports `saddle` in skin.joints
    saddle_bm = common.make_box((0.008, 0.008, 0.002), loc=(0.0, 0.00, 1.22), color=coat["body"])
    parts.append(("saddle", saddle_bm))

    # Chest: deep sleeve backward to y=0.00, exact match at y=0.14, smooth front ending behind twin pectorals
    bm_chest = _loft([
        _station(0.00, 0.930),
        _station(0.05, 0.972),
        _station(0.10, 0.994),
        _station(0.14),
        _station(0.28),
        _station(0.41),
        _station(0.50),
        _station(0.54),
    ], coat["body"], segs=12, face_color=body_fn, axial_y=True)
    if coat["dapple"]:
        _apply_dapple_spots(bm_chest, z_min=0.98, y_min=0.16, y_max=0.48, x_min=0.09, skip_rings=(0.14,))
    parts.append(("chest", bm_chest))

    # Twin sculpted pectoral breast muscles blended smoothly into chest with central groove
    for s in (-1.0, 1.0):
        parts.append(("chest", _loft([
            ((s * 0.075, 0.38, 1.06), 0.110, 0.145, 0.145),
            ((s * 0.075, 0.48, 1.05), 0.100, 0.135, 0.135),
            ((s * 0.068, 0.540, 1.04), 0.078, 0.100, 0.100),
            ((s * 0.054, 0.562, 1.03), 0.042, 0.052, 0.052),
        ], coat["body"], segs=8, face_color=body_fn)))

    # Clear withers ridge (starts at y=0.17 so y=0.14 spine/chest join stays flush)
    parts.append(("chest", _symmetric_loft([
        ((0.0, 0.17, 1.41), 0.065, 0.036),
        ((0.0, 0.27, 1.462), 0.072, 0.036),
        ((0.0, 0.37, 1.41), 0.065, 0.036),
    ], coat["body"], segs=6, face_color=body_fn)))

    # Arched tail dock (tail_1) + upper dock-hair strands
    parts.append(("tail_1", _symmetric_loft([
        ((0.0, -0.82, 1.37), 0.056, 0.056),
        ((0.0, -0.92, 1.35), 0.055, 0.054),
        ((0.0, -0.99, 1.25), 0.050, 0.050),
        ((0.0, -1.01, 1.18), 0.034, 0.034),
    ], coat["mane"], segs=8)))
    for s in (-1.0, 1.0):
        parts.append(("tail_1", _symmetric_loft([
            ((s * 0.016, -0.90, 1.34), 0.022, 0.024),
            ((s * 0.034, -0.99, 1.24), 0.026, 0.028),
            ((s * 0.042, -1.03, 1.06), 0.010, 0.012),
        ], coat["mane"], segs=5)))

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
        ], coat["mane"], segs=4)))

    return parts


def build_mesh(arm_obj, name, coat_name):
    """Build the skinned horse mesh parented to `arm_obj`."""
    coat = COATS[coat_name]
    parts = _make_torso_and_tail(coat) + _make_head_and_neck(coat) + _make_leg_parts(coat)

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
    return mesh_obj, len(parts)


def triangle_count(mesh_obj):
    return len(mesh_obj.data.polygons)
