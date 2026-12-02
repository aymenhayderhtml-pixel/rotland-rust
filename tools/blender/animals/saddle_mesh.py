"""Western saddle parts, built on the real horse (R52-03 rework).

`build_parts(horse)` returns [(label, bmesh)], each part its own node in the glb. Saddle-local metres:
origin = the `saddle` joint, Blender Z up. Surfaces (blanket, seat, flaps) follow the coat; straps,
stirrups, studs, fringe, saddlebags and bedroll touch a surface or another part (see the Rust tests).
"""
import common
from saddle_shapes import chain, ellipsoid, finish
from saddle_straps import build_straps
from saddle_surfaces import build_surfaces

CONCHO_Y = (-0.20, -0.05, 0.10, 0.25)  # new: DECISIONS 2026-12-02 (R52-03: conchos along each flap, front to back)
CONCHO_Z = -0.16  # new: DECISIONS 2026-12-02 (R52-03: conchos at this height on the flap)


def build_parts(horse):
    surf = build_surfaces(horse)
    parts = [
        ("blanket", surf["blanket"]),
        ("seat", surf["seat"]),
        ("horn", surf["horn"]),
        ("flap_L", surf["flap_L"]),
        ("flap_R", surf["flap_R"]),
    ]
    seat_pts = [v.co.copy() for v in surf["seat"].verts]
    parts += build_straps(horse, surf["anchors_L"], surf["anchors_R"], seat_pts)
    parts += _decor(surf)
    return parts


def _decor(surf):
    """Seat stitching, conchos and dirt on the flaps. Each starts on a seat or flap vertex."""
    out = []
    for side, sign in (("L", -1.0), ("R", 1.0)):
        seat_row = sorted((v.co.copy() for v in surf["seat"].verts if abs(v.co.x - sign * 0.12) < 0.02),
                          key=lambda p: p.y)
        out.append((f"seat_stitch_{side}", chain(seat_row[::2], 0.004, "horse_dark")))
        anchors = surf["anchors_" + side]
        conchos = [_nearest(anchors, y, CONCHO_Z) for y in CONCHO_Y]
        out.append((f"concho_{side}", finish(common.combine(
            [ellipsoid(tuple(p + n * 0.003), (0.012, 0.012, 0.004), "metal", bands=2, segs=6)
             for p, n in conchos]))))
        spots = [_nearest(anchors, y, z) for y, z in ((-0.12, -0.26), (0.02, -0.22), (0.16, -0.27), (-0.22, -0.10))]
        out.append((f"dirt_{side}", finish(common.combine(
            [ellipsoid(tuple(p + n * 0.001), (0.02, 0.02, 0.003), "dirt", bands=2, segs=6) for p, n in spots]))))
    return out


def _nearest(anchors, y, z):
    """The flap anchor (position, normal) nearest to (y, z)."""
    return min(anchors, key=lambda a: (a[0].y - y) ** 2 + (a[0].z - z) ** 2)
