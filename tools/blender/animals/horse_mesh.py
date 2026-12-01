"""Detailed low-poly horse mesh (R51-01).

Every part is a closed mesh rigidly skinned (weight 1.0) to exactly one bone.
Joints use overlapping rounded caps centered on the bone pivots so 60-degree bends stay sealed.
Four coats (`bay`, `chestnut`, `black`, `dapple`) share the same topology and triangle budget
(2500-4000 tris) with coat-specific palette coloring for markings, dapples, socks, mane, and hooves.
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
        "muzzle": "tire_black",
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
        "muzzle": "rock_dark",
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


def _loft(stations, default_color, segs=10, face_color=None, cap_start=True, cap_end=True):
    """Build a closed asymmetric lofted bmesh.

    Each station is `(pos, rx, r_top, r_bot)` where `rx` is half-width along `side`,
    `r_top` is extent along `+up`, and `r_bot` is extent along `-up`.
    """
    pts = [Vector(s[0]) for s in stations]
    bm = common.new_bm()
    rings = []
    for idx, st in enumerate(stations):
        pos = pts[idx]
        rx, r_top, r_bot = st[1], st[2], st[3]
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


def _dapple_patch(c, coat):
    """Smooth mottled dapple clusters on a silver-grey coat."""
    if not coat["dapple"]:
        return None
    if c.z < 0.52:
        return "rock_mid" if c.z < 0.36 else "concrete_grey"
    d1 = math.sin(c.y * 9.5 + 0.3) * math.cos(c.z * 9.5 - 0.2) + 0.5 * math.cos(abs(c.x) * 11.0 - c.y * 4.5)
    if d1 > 0.58:
        return "rock_mid"
    if d1 > 0.22:
        return "concrete_grey"
    if d1 < -0.58 and c.y < 0.45:
        return "rock_mid"
    return coat["body"]


def _body_color_fn(coat, allow_shade=True):
    def fn(r_idx, s_i, ang, c):
        if coat["dapple"]:
            return _dapple_patch(c, coat)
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
        parts.append((f"upper_{leg}", _loft([
            ((x, 0.37, 1.15), 0.068, 0.095, 0.095),
            ((x, 0.37, 1.00), 0.092, 0.125, 0.118),  # shoulder pivot inside chest
            ((x, 0.35, 0.84), 0.080, 0.095, 0.108),  # elbow / muscled forearm
            ((x, 0.37, 0.68), 0.060, 0.066, 0.066),
            ((x, 0.38, 0.54), 0.050, 0.052, 0.052),
            ((x, 0.38, 0.50), 0.048, 0.050, 0.050),  # knee pivot center
            ((x, 0.38, 0.465), 0.035, 0.036, 0.036),
            ((x, 0.38, 0.452), 0.016, 0.018, 0.018),
        ], coat["body"], segs=8, face_color=upper_col)))

        sock_z = coat["socks"].get(leg, -1.0)
        def lower_col_front(r_idx, s_i, ang, c, sz=sock_z):
            if c.z < sz:
                return coat["marking"]
            if coat["dapple"]:
                return _dapple_patch(c, coat)
            return coat["points"] if c.z < 0.48 else coat["body"]

        parts.append((f"lower_{leg}", _loft([
            ((x, 0.38, 0.548), 0.016, 0.018, 0.018),
            ((x, 0.38, 0.535), 0.035, 0.036, 0.036),
            ((x, 0.38, 0.50), 0.047, 0.049, 0.049),  # knee pivot center
            ((x, 0.38, 0.44), 0.038, 0.040, 0.042),
            ((x, 0.375, 0.30), 0.031, 0.034, 0.036), # slim cannon bone
            ((x, 0.37, 0.17), 0.038, 0.040, 0.042),
            ((x, 0.37, 0.14), 0.042, 0.044, 0.045),  # fetlock pivot center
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

    # Hind legs: powerful muscled thigh -> stifle -> gaskin -> visible hock angle -> slim cannon
    for leg, x in (("BL", -0.175), ("BR", 0.175)):
        upper_col = _body_color_fn(coat, allow_shade=False)
        parts.append((f"upper_{leg}", _loft([
            ((x, -0.58, 1.28), 0.090, 0.140, 0.140), # deep inside rump
            ((x, -0.58, 1.13), 0.122, 0.185, 0.180), # broad muscled thigh at hip
            ((x, -0.52, 0.91), 0.098, 0.160, 0.130), # stifle bulge forward
            ((x, -0.64, 0.72), 0.068, 0.092, 0.098), # gaskin sweeping back
            ((x, -0.76, 0.56), 0.050, 0.056, 0.072), # point of hock backward
            ((x, -0.76, 0.54), 0.048, 0.050, 0.052), # hock pivot center
            ((x, -0.755, 0.505), 0.034, 0.036, 0.036),
            ((x, -0.755, 0.492), 0.016, 0.018, 0.018),
        ], coat["body"], segs=8, face_color=upper_col)))

        sock_z = coat["socks"].get(leg, -1.0)
        def lower_col_hind(r_idx, s_i, ang, c, sz=sock_z):
            if c.z < sz:
                return coat["marking"]
            if coat["dapple"]:
                return _dapple_patch(c, coat)
            return coat["points"] if c.z < 0.48 else coat["body"]

        parts.append((f"lower_{leg}", _loft([
            ((x, -0.76, 0.588), 0.016, 0.018, 0.018),
            ((x, -0.76, 0.572), 0.036, 0.038, 0.042),
            ((x, -0.76, 0.54), 0.047, 0.049, 0.056),  # hock pivot + calcaneal heel
            ((x, -0.73, 0.44), 0.036, 0.040, 0.042),
            ((x, -0.695, 0.28), 0.032, 0.035, 0.036), # slim hind cannon
            ((x, -0.665, 0.17), 0.038, 0.040, 0.042),
            ((x, -0.66, 0.14), 0.042, 0.044, 0.045),  # fetlock pivot center
            ((x, -0.66, 0.105), 0.024, 0.026, 0.026),
        ], coat["points"], segs=8, face_color=lower_col_hind)))

        pastern_col = coat["marking"] if sock_z > 0.0 else coat["points"]
        parts.append((f"paw_{leg}", _loft([
            ((x, -0.66, 0.175), 0.022, 0.024, 0.024),
            ((x, -0.66, 0.14), 0.041, 0.043, 0.043),
            ((x, -0.63, 0.095), 0.035, 0.037, 0.037),
            ((x, -0.605, 0.062), 0.040, 0.042, 0.040),
        ], pastern_col, segs=8)))
        parts.append((f"paw_{leg}", _make_hoof(x, -0.595, coat["hoof"], pastern_col)))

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
        if r_idx >= 5:
            return coat["muzzle"]
        if coat["dapple"]:
            return _dapple_patch(c, coat)
        return coat["body"]
    return fn


def _make_head_and_neck(coat):
    parts = []
    body_fn = _body_color_fn(coat)

    # Arched muscled equine neck: broad deep base inside chest/withers, convex dorsal crest, clean throatlatch
    parts.append(("neck", _loft([
        ((0.0, 0.25, 1.12), 0.115, 0.130, 0.130),  # deep socket inside chest
        ((0.0, 0.35, 1.24), 0.175, 0.245, 0.235),  # broad neck base at shoulder
        ((0.0, 0.46, 1.38), 0.150, 0.220, 0.195),  # arched lower neck
        ((0.0, 0.59, 1.54), 0.122, 0.185, 0.155),  # convex mid-neck crest
        ((0.0, 0.71, 1.65), 0.102, 0.145, 0.115),  # clean throatlatch taper
        ((0.0, 0.80, 1.70), 0.092, 0.112, 0.098),  # poll joint center
        ((0.0, 0.85, 1.73), 0.055, 0.062, 0.058),  # poll dome inside cranium
    ], coat["body"], segs=12, face_color=body_fn)))

    # Continuous flowing overlapping mane locks sitting visibly on the dorsal crest and draping to +X
    mane_pts = [
        ("chest", (0.0, 0.25, 1.50), (0.055, 0.21, 1.44), (0.088, 0.19, 1.33), 0.056),
        ("neck", (0.0, 0.31, 1.53), (0.064, 0.27, 1.46), (0.100, 0.25, 1.35), 0.062),
        ("neck", (0.0, 0.38, 1.59), (0.070, 0.34, 1.52), (0.105, 0.32, 1.40), 0.064),
        ("neck", (0.0, 0.46, 1.65), (0.070, 0.42, 1.57), (0.104, 0.40, 1.46), 0.062),
        ("neck", (0.0, 0.54, 1.71), (0.068, 0.50, 1.63), (0.098, 0.48, 1.52), 0.058),
        ("neck", (0.0, 0.62, 1.76), (0.062, 0.58, 1.68), (0.090, 0.56, 1.58), 0.054),
        ("neck", (0.0, 0.70, 1.79), (0.056, 0.67, 1.72), (0.082, 0.65, 1.63), 0.048),
        ("neck", (0.0, 0.77, 1.80), (0.048, 0.74, 1.74), (0.070, 0.72, 1.66), 0.042),
    ]
    for bone, p0, p1, p2, w in mane_pts:
        parts.append((bone, _symmetric_loft([
            (p0, 0.024, 0.042),
            (p1, 0.022, w),
            (p2, 0.008, 0.014),
        ], coat["mane"], segs=6)))

    # Noble equine head (~0.52 m poll-to-muzzle): deep cheek/jowl, clean profile, flared nostrils
    parts.append(("head", _loft([
        ((0.0, 0.73, 1.74), 0.060, 0.060, 0.060),  # poll socket inside neck
        ((0.0, 0.80, 1.71), 0.096, 0.095, 0.095),  # cranium / poll pivot
        ((0.0, 0.89, 1.65), 0.106, 0.098, 0.145),  # broad forehead + deep rounded cheek/jowl
        ((0.0, 0.99, 1.57), 0.082, 0.078, 0.112),  # mid-face taper
        ((0.0, 1.08, 1.48), 0.062, 0.062, 0.076),  # nasal bridge
        ((0.0, 1.16, 1.40), 0.066, 0.058, 0.060),  # flared nostrils
        ((0.0, 1.21, 1.35), 0.054, 0.044, 0.044),  # muzzle / upper lip
        ((0.0, 1.235, 1.33), 0.028, 0.022, 0.022), # rounded muzzle tip
    ], coat["body"], segs=12, face_color=_head_color_fn(coat))))

    # Jaw: lower mandible nested cleanly inside the cheek/chin profile
    parts.append(("jaw", _loft([
        ((0.0, 0.84, 1.59), 0.072, 0.056, 0.064),
        ((0.0, 0.94, 1.51), 0.062, 0.044, 0.054),
        ((0.0, 1.05, 1.42), 0.046, 0.032, 0.038),
        ((0.0, 1.15, 1.34), 0.038, 0.026, 0.028),
        ((0.0, 1.19, 1.32), 0.020, 0.014, 0.016),
    ], coat["body"], segs=8, face_color=lambda r, s, a, c: coat["muzzle"] if r >= 3 else (_dapple_patch(c, coat) or coat["body"]))))

    # Forelock tuft falling between the ears onto the forehead
    parts.append(("head", _symmetric_loft([
        ((0.0, 0.79, 1.79), 0.028, 0.022),
        ((0.0, 0.87, 1.78), 0.028, 0.020),
        ((0.0, 0.93, 1.70), 0.010, 0.012),
    ], coat["mane"], segs=6)))

    # Eyes, nostrils, and pointed curved equine ears
    for side, s in (("L", -1.0), ("R", 1.0)):
        parts.append(("head", common.make_icosphere(
            subdiv=1, radius=(0.018, 0.022, 0.020), loc=(s * 0.088, 0.915, 1.665), color=coat["eye"]
        )))
        parts.append(("head", common.make_icosphere(
            subdiv=1, radius=(0.014, 0.018, 0.016), loc=(s * 0.050, 1.17, 1.40), color="tire_black"
        )))
        parts.append((f"ear_{side}", _loft([
            ((s * 0.060, 0.765, 1.725), 0.028, 0.024, 0.024),
            ((s * 0.074, 0.780, 1.790), 0.032, 0.024, 0.020),
            ((s * 0.080, 0.795, 1.855), 0.018, 0.014, 0.012),
            ((s * 0.072, 0.805, 1.890), 0.005, 0.004, 0.004),
        ], coat["body"], segs=6, face_color=lambda r, si, a, c: coat["ear_inner"] if (math.sin(a) > 0.35 and r in (1, 2)) else (coat["points"] if r == 2 else (_dapple_patch(c, coat) or coat["body"])))))

    return parts


def _make_torso_and_tail(coat):
    parts = []
    body_fn = _body_color_fn(coat)

    # Hips / hindquarters: smooth transition at y=-0.22, inner overlap socket tucked inside spine
    parts.append(("hips", _loft([
        ((0.0, -0.90, 1.24), 0.095, 0.115, 0.115), # buttock rear cap
        ((0.0, -0.78, 1.23), 0.220, 0.220, 0.235), # rounded buttocks
        ((0.0, -0.58, 1.22), 0.255, 0.250, 0.245), # broad hips / croup z=1.47
        ((0.0, -0.38, 1.20), 0.245, 0.225, 0.225), # flank tuck z=0.975
        ((0.0, -0.22, 1.18), 0.238, 0.228, 0.240), # flush with spine back at y=-0.22
        ((0.0, -0.14, 1.18), 0.165, 0.165, 0.165), # inner overlap tucked inside spine
    ], coat["body"], segs=12, face_color=body_fn)))

    # Spine / barrel: smooth backline dipping slightly at saddle hollow (z=1.41) and deep tucked belly
    parts.append(("spine", _loft([
        ((0.0, -0.30, 1.18), 0.175, 0.175, 0.175), # inner socket inside hips
        ((0.0, -0.22, 1.18), 0.240, 0.230, 0.240), # matches hips boundary
        ((0.0, -0.02, 1.15), 0.262, 0.260, 0.295), # barrel: saddle hollow z=1.41, belly z=0.855
        ((0.0, 0.14, 1.14), 0.252, 0.295, 0.330),  # ribcage deepening smoothly to chest
        ((0.0, 0.22, 1.14), 0.180, 0.200, 0.200),  # inner overlap tucked inside chest
    ], coat["body"], segs=12, face_color=body_fn)))

    # Concealed 2-tri marker inside spine so glTF always exports `saddle` in skin.joints
    saddle_bm = common.make_box((0.008, 0.008, 0.002), loc=(0.0, 0.00, 1.22), color=coat["body"])
    parts.append(("saddle", saddle_bm))

    # Chest / withers / deep brisket / smooth sculpted pectoral breast
    parts.append(("chest", _loft([
        ((0.0, 0.06, 1.14), 0.180, 0.200, 0.200),  # inner socket inside spine
        ((0.0, 0.14, 1.14), 0.250, 0.295, 0.330),  # matches spine boundary cleanly
        ((0.0, 0.28, 1.15), 0.245, 0.342, 0.350),  # withers peak z=1.492, deep brisket z=0.800
        ((0.0, 0.42, 1.12), 0.222, 0.305, 0.305),  # shoulder mass
        ((0.0, 0.54, 1.04), 0.165, 0.195, 0.195),  # broad sculpted breast
        ((0.0, 0.60, 0.99), 0.092, 0.115, 0.115),  # rounded chest front
    ], coat["body"], segs=12, face_color=body_fn)))

    parts.append(("chest", _symmetric_loft([
        ((0.0, 0.13, 1.40), 0.065, 0.036),
        ((0.0, 0.27, 1.462), 0.072, 0.036), # clear withers top ~1.50 m
        ((0.0, 0.37, 1.41), 0.065, 0.036),
    ], coat["body"], segs=6, face_color=body_fn)))

    # Arched tail dock (tail_1) + full flowing equine tail (tail_2)
    parts.append(("tail_1", _symmetric_loft([
        ((0.0, -0.82, 1.37), 0.056, 0.056),
        ((0.0, -0.92, 1.35), 0.055, 0.054),
        ((0.0, -0.99, 1.25), 0.052, 0.052),
        ((0.0, -1.01, 1.18), 0.036, 0.036),
    ], coat["mane"], segs=8)))

    # Cohesive thick central tail + side waves for rich silhouette
    parts.append(("tail_2", _loft([
        ((0.0, -0.98, 1.27), 0.044, 0.044, 0.044),
        ((0.0, -1.04, 1.12), 0.068, 0.078, 0.078),
        ((0.0, -1.07, 0.92), 0.060, 0.072, 0.072),
        ((0.0, -1.06, 0.72), 0.034, 0.042, 0.042),
        ((0.0, -1.04, 0.62), 0.010, 0.012, 0.012),
    ], coat["mane"], segs=8)))
    for s in (-1.0, 1.0):
        parts.append(("tail_2", _symmetric_loft([
            ((s * 0.024, -0.99, 1.22), 0.030, 0.032),
            ((s * 0.042, -1.05, 1.02), 0.036, 0.040),
            ((s * 0.026, -1.06, 0.74), 0.012, 0.014),
        ], coat["mane"], segs=6)))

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
