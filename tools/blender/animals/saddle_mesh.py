"""Western saddle parts (R52-03). One `(label, bmesh)` per named part; build_saddle.py exports each as its own node.

Model space: origin = the horse's `saddle` joint (horse_rig.py:18). X right, Y forward (the horse's head),
Z up. The blanket bottom sits at z = -0.04 (on the back), the seat underside at z = 0.0, the seat top at
about z = 0.14. The stirrup tread is about 0.23 m below the seat underside, hanging at the sides (|x| about 0.19).
Sizes checked by build_saddle.py: length (Y) about 0.65 m, width (X) about 0.43 m, height (Z) about 0.39 m.
"""
import math

import bmesh
from mathutils import Matrix, Vector

import common


def finish(bm):
    """Triangles only and outward normals (the glb export and the baker count triangles)."""
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def ellipsoid(center, radii, color, bands=4, segs=8):
    """Rounded blob. `bands` latitude steps, `segs` around. Poles sit exactly at center +- radii[2]."""
    bm = common.new_bm()
    cx, cy, cz = center
    rx, ry, rz = radii
    top = bm.verts.new((cx, cy, cz + rz))
    bottom = bm.verts.new((cx, cy, cz - rz))
    rings = []
    for i in range(1, bands):
        phi = math.pi * i / bands
        z = cz + rz * math.cos(phi)
        s = math.sin(phi)
        rings.append([bm.verts.new((cx + rx * s * math.cos(a), cy + ry * s * math.sin(a), z))
                      for a in _angles(segs)])
    first, last = rings[0], rings[-1]
    for j in range(segs):
        k = (j + 1) % segs
        bm.faces.new([top, first[j], first[k]])
        bm.faces.new([bottom, last[k], last[j]])
    for upper, lower in zip(rings, rings[1:]):
        for j in range(segs):
            k = (j + 1) % segs
            bm.faces.new([upper[j], lower[j], lower[k], upper[k]])
    common.paint(bm, color)
    return finish(bm)


def stick(p0, p1, thick, color):
    """Square bar of side `thick` from p0 to p1."""
    a = Vector(p0)
    b = Vector(p1)
    d = b - a
    bm = common.make_box((d.length, thick, thick), color=color)
    rot = Vector((1.0, 0.0, 0.0)).rotation_difference(d).to_matrix().to_4x4()
    matrix = Matrix.Translation((a + b) / 2) @ rot
    bmesh.ops.transform(bm, matrix=matrix, verts=list(bm.verts))
    bm.normal_update()
    return finish(bm)


def chain(points, thick, color):
    """Bars joined end to end through `points` (a curved strap)."""
    bms = [stick(points[i], points[i + 1], thick, color) for i in range(len(points) - 1)]
    return finish(common.combine(bms))


def ring(center, radii, plane, count, thick, color):
    """Closed loop of `count` bars. plane 'xz' lies in X and Z, 'yz' in Y and Z, 'xy' flat in X and Y."""
    cx, cy, cz = center
    a_r, b_r = radii
    pts = []
    for a in _angles(count):
        if plane == "xz":
            pts.append((cx + a_r * math.cos(a), cy, cz + b_r * math.sin(a)))
        elif plane == "xy":
            pts.append((cx + a_r * math.cos(a), cy + b_r * math.sin(a), cz))
        else:
            pts.append((cx, cy + a_r * math.cos(a), cz + b_r * math.sin(a)))
    bms = [stick(pts[i], pts[(i + 1) % count], thick, color) for i in range(count)]
    return finish(common.combine(bms))


def _angles(count):
    return [2.0 * math.pi * i / count for i in range(count)]


PAD_COLOR = "shirt_red"  # blanket, sheet A
LEATHER = "leather"  # sheet B
DARK_LEATHER = "horse_dark"  # stitching and seams, sheet B
METAL = "metal"  # sheet A
BRASS = "brass"  # studs, sheet A
DIRT = "dirt"  # sheet A

SIDES = (("L", -1.0), ("R", 1.0))


def build_parts():
    """Returns the list of (label, bmesh) for the whole saddle, every part triangulated and painted."""
    parts = []
    parts.append(("pad", ellipsoid((0.0, 0.0, -0.02), (0.20, 0.34, 0.02), PAD_COLOR)))
    parts.append(("seat", ellipsoid((0.0, -0.02, 0.07), (0.16, 0.27, 0.07), LEATHER)))
    parts.append(("pommel", ellipsoid((0.0, 0.26, 0.09), (0.06, 0.055, 0.05), LEATHER)))
    parts.append(("horn", finish(common.make_frustum(0.02, 0.005, 0.12, 0.15, segments=6,
                                                     center=(0.0, 0.26), color=LEATHER))))
    parts.append(("cantle", _cantle()))
    parts.append(("girth", _girth()))
    parts.append(("cinch_ring", ring((0.0, -0.05, -0.15), (0.035, 0.035), "xz", 10, 0.012, METAL)))
    parts.append(("rigging_front", ring((0.0, 0.20, -0.04), (0.03, 0.03), "yz", 8, 0.012, METAL)))
    parts.append(("rigging_back", ring((0.0, -0.31, -0.03), (0.025, 0.025), "xz", 8, 0.012, METAL)))
    parts.append(("dirt", _dirt()))
    parts.append(("seat_rim", ring((0.0, -0.02, 0.005), (0.16, 0.27), "xy", 16, 0.012, DARK_LEATHER)))
    parts.append(("cantle_strings", _strings()))
    for side, s in SIDES:
        parts.append((f"fringe_{side}", _fringe(s)))
        parts.append((f"pad_binding_{side}", stick((s * 0.20, -0.30, -0.02), (s * 0.20, 0.30, -0.02),
                                                    0.012, DARK_LEATHER)))
        parts.append((f"seat_seam_{side}", stick((s * 0.09, -0.20, 0.12), (s * 0.09, 0.18, 0.12),
                                                  0.012, DARK_LEATHER)))
        parts.append((f"fender_{side}", ellipsoid((s * 0.175, 0.0, -0.025), (0.035, 0.20, 0.095), LEATHER)))
        parts.append((f"studs_{side}", _studs(s)))
        parts.append((f"stirrup_leather_{side}", stick((s * 0.19, 0.04, -0.12), (s * 0.19, 0.04, -0.17),
                                                        0.02, LEATHER)))
        parts.append((f"stirrup_iron_{side}", ring((s * 0.19, 0.04, -0.20), (0.045, 0.03), "yz", 8, 0.008, METAL)))
        parts.append((f"skirt_{side}", ellipsoid((s * 0.15, 0.0, 0.0), (0.03, 0.22, 0.05), LEATHER)))
        parts.append((f"billet_{side}", stick((s * 0.15, -0.05, -0.04), (s * 0.12, -0.05, -0.12),
                                              0.018, LEATHER)))
    return parts


def _cantle():
    """Rear arch: five rounded lumps along a curve that dips toward the back (y = -0.27 to -0.30)."""
    lumps = []
    for x in (-0.10, -0.05, 0.0, 0.05, 0.10):
        y = -0.27 - 0.03 * (1.0 - (x / 0.12) ** 2)
        lumps.append(ellipsoid((x, y, 0.09), (0.045, 0.035, 0.05), LEATHER))
    return common.combine(lumps)


def _girth():
    """Strap under the seat, sagging a little at the middle, from one billet to the other."""
    pts = []
    for i in range(5):
        x = -0.12 + 0.06 * i
        pts.append((x, -0.05, -0.12 - 0.02 * (1.0 - (x / 0.12) ** 2)))
    return chain(pts, 0.016, LEATHER)


def _studs(s):
    """Eight brass studs down the outer edge of one fender."""
    studs = []
    for k in range(8):
        y = -0.16 + 0.32 * k / 7.0
        studs.append(ellipsoid((s * 0.208, y, -0.025), (0.008, 0.008, 0.008), BRASS, bands=2, segs=4))
    return common.combine(studs)


def _fringe(s):
    """Nine thin rawhide strings hanging from the bottom edge of one fender."""
    bars = []
    for k in range(9):
        y = -0.16 + 0.04 * k
        bars.append(stick((s * 0.175, y, -0.09), (s * 0.175, y, -0.16), 0.008, LEATHER))
    return common.combine(bars)


def _strings():
    """Two pairs of tie strings hanging from the back of the cantle."""
    bars = []
    for x in (-0.06, 0.06):
        bars.append(stick((x, -0.31, 0.02), (x, -0.31, -0.10), 0.012, DARK_LEATHER))
        bars.append(stick((x * 1.6, -0.30, 0.00), (x * 1.6, -0.31, -0.07), 0.010, DARK_LEATHER))
    return common.combine(bars)


def _dirt():
    """Dull dirt spots on the blanket edge and the seat, so the saddle looks used."""
    spots = [
        ellipsoid((0.19, 0.16, -0.03), (0.012, 0.03, 0.006), DIRT),
        ellipsoid((-0.18, -0.20, -0.02), (0.014, 0.035, 0.006), DIRT),
        ellipsoid((0.02, -0.10, 0.14), (0.04, 0.05, 0.008), DIRT),
    ]
    return common.combine(spots)
