"""Legs and hooves of the horse mesh (R54-04: moved unchanged from horse_mesh.py)."""
import math

import bmesh
import common  # noqa: E402
from horse_mesh_loft import _loft
from horse_mesh_spots import _apply_dapple_spots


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
