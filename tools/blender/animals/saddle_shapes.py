"""Shape helpers for the saddle (R52-03). Metres, Blender Z up, painted and triangulated.

- `finish`: triangles and outward normals.
- `ellipsoid`: a rounded blob (bags, bedroll, studs, buckle).
- `stick`: a square bar between two points (straps, fringe, stitching, stirrup tread).
- `chain`: bars joined through a list of points (girth, stitching).
- `ring`: a closed loop of bars in the xz, yz or xy plane (stirrup iron, cinch).
- `cone`: a horn, its base centre on a given point.
"""
import math

import bmesh
from mathutils import Matrix, Vector

import common


def finish(bm):
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def ellipsoid(center, radii, color, bands=4, segs=8):
    """Rounded blob. Poles sit exactly at center +- radii[2]."""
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
    """Square bar of side `thick` from p0 to p1. Its end corners sit within thick/2 of p0 and p1."""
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
    """Bars joined end to end through `points`."""
    bms = [stick(points[i], points[i + 1], thick, color) for i in range(len(points) - 1)]
    return finish(common.combine(bms))


def ring_points(center, radii, plane, count):
    """Points on a closed loop. plane 'xz' (X, Z), 'yz' (Y, Z) or 'xy' (X, Y); radii = (a, b)."""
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
    return pts


def ring(center, radii, plane, count, thick, color):
    """Closed loop of `count` bars."""
    pts = ring_points(center, radii, plane, count)
    bms = [stick(pts[i], pts[(i + 1) % count], thick, color) for i in range(count)]
    return finish(common.combine(bms))


def cone(base, height, radius, color, segs=6):
    """Upright cone whose base centre is exactly `base` (so it touches a surface point)."""
    bm = common.new_bm()
    center = bm.verts.new(tuple(base))
    apex = bm.verts.new((base[0], base[1], base[2] + height))
    ring_v = [bm.verts.new((base[0] + radius * math.cos(a), base[1] + radius * math.sin(a), base[2]))
              for a in _angles(segs)]
    for j in range(segs):
        k = (j + 1) % segs
        bm.faces.new([center, ring_v[k], ring_v[j]])
        bm.faces.new([apex, ring_v[j], ring_v[k]])
    common.paint(bm, color)
    return finish(bm)


def _angles(count):
    return [2.0 * math.pi * i / count for i in range(count)]
