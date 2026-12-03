"""Torso and tail of the horse mesh (R54-04: moved unchanged from horse_mesh.py)."""
import math

import bmesh
import common  # noqa: E402
from horse_mesh_legs import _body_color_fn
from horse_mesh_loft import _loft, _symmetric_loft
from horse_mesh_spots import _apply_dapple_spots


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
