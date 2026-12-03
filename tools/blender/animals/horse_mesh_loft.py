"""Lofting helpers for the horse body parts (R54-04: moved unchanged from horse_mesh.py)."""
import math

import bmesh
import common  # noqa: E402
from mathutils import Vector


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
