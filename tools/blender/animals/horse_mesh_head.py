"""Head and neck of the horse mesh (R54-04: moved unchanged from horse_mesh.py)."""
import math

import bmesh
from horse_mesh_legs import _body_color_fn
from horse_mesh_loft import _loft, _symmetric_loft
from horse_mesh_spots import _apply_dapple_spots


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
