"""Geometry helpers for the R101 train models (boxes, rods, wheels, rivets, sandbags).

Blender frame: X = width, Y = length (forward), Z = up (metres), origin at the bottom centre.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import bmesh  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import common  # noqa: E402

X = (1.0, 0.0, 0.0)
Y = (0.0, 1.0, 0.0)
Z = (0.0, 0.0, 1.0)


def place(bm, center, x_dir, y_hint):
    """Turn a bmesh built along local X/Y/Z so X follows `x_dir`, then move it to `center`."""
    x = Vector(x_dir).normalized()
    hint = Vector(y_hint)
    y = (hint - x * hint.dot(x)).normalized()
    z = x.cross(y)
    rot = Matrix(((x.x, y.x, z.x), (x.y, y.y, z.y), (x.z, y.z, z.z))).to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(center) @ rot, verts=list(bm.verts))
    bm.normal_update()
    return bm


def box(size, loc=(0.0, 0.0, 0.0), color="metal", rot=(0.0, 0.0, 0.0)):
    """Box of `size` (x, y, z) centred at `loc`, turned by Euler `rot`."""
    bm = common.make_box(size, color=color)
    common.transform(bm, loc=loc, rot=rot)
    return bm


def slab(size, z0, loc_x=0.0, loc_y=0.0, color="metal", rot=(0.0, 0.0, 0.0)):
    """Box whose bottom is at z0."""
    return box(size, (loc_x, loc_y, z0 + size[2] / 2.0), color, rot)


def rod(p0, p1, thick, color="metal"):
    """Square rod from p0 to p1 (post, rail, ladder rung, pipe)."""
    a, b = Vector(p0), Vector(p1)
    d = b - a
    if d.length < 1e-6:
        return box((thick, thick, thick), a, color)
    bm = common.make_box((d.length, thick, thick), color=color)
    hint = Z if abs(d.normalized().z) < 0.9 else X
    return place(bm, (a + b) / 2, d, hint)


def pipe(p0, p1, radius, color="metal", seg=6):
    """Round-ish pipe from p0 to p1 (a stretched 6-sided prism)."""
    a, b = Vector(p0), Vector(p1)
    d = b - a
    length = d.length
    if length < 1e-6:
        return box((radius, radius, radius), a, color)
    bm = common.new_bm()
    ring = []
    for i in range(seg):
        ang = 2 * math.pi * i / seg
        ring.append((math.cos(ang) * radius, math.sin(ang) * radius))
    lo = [bm.verts.new((0.0, y, z)) for y, z in ring]
    hi = [bm.verts.new((length, y, z)) for y, z in ring]
    for i in range(seg):
        j = (i + 1) % seg
        bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
    bm.faces.new(list(reversed(lo)))
    bm.faces.new(hi)
    common.paint(bm, color)
    return place(bm, a, d, Z)


def wheel(x, y, z, radius, width=0.16, color="tire_black", hub="metal", seg=10):
    """Wheel with its axle along X at (x, y, z)."""
    bm = common.make_frustum(radius, radius, -width / 2, width / 2, segments=seg, color=color)
    common.transform(bm, rot=(0.0, math.pi / 2, 0.0))
    common.transform(bm, loc=(x, y, z))
    hub_bm = common.make_frustum(radius * 0.32, radius * 0.32, -width, width, segments=8, color=hub)
    common.transform(hub_bm, rot=(0.0, math.pi / 2, 0.0))
    common.transform(hub_bm, loc=(x, y, z))
    return common.combine([bm, hub_bm])


def rivets(count, start, step, size=0.06, color="metal"):
    """A row of `count` little rivet boxes from `start`, stepping by `step`."""
    out = []
    for i in range(count):
        p = Vector(start) + Vector(step) * i
        out.append(box((size, size, size), p, color))
    return out


def sandbag(loc, rot=(0.0, 0.0, 0.0), color="canvas_khaki", size=(0.55, 0.32, 0.2)):
    """One lumpy sandbag."""
    bm = common.make_icosphere(subdiv=1, jitter=0.18, seed=int(abs(loc[0] * 17 + loc[1] * 7)),
                              radius=(size[0] / 2, size[1] / 2, size[2] / 2), color=color)
    common.transform(bm, loc=loc, rot=rot)
    return bm


def sandbag_wall(x0, x1, y, z, rows=3, color="canvas_khaki"):
    """A stacked sandbag wall along X."""
    out = []
    step = 0.42
    n = max(1, int((x1 - x0) / step))
    for row in range(rows):
        for i in range(n):
            x = x0 + (i + (0.5 if row % 2 else 0.0)) * step
            if x > x1:
                continue
            out.append(sandbag((x, y, z + row * 0.17), rot=(0.0, 0.0, (i % 3 - 1) * 0.12), color=color))
    return out


def plate(size, loc, color="rust", rot=(0.0, 0.0, 0.0)):
    """A welded patch plate."""
    return box(size, loc, color, rot)


def ladder(base, height, rungs, width=0.45, color="metal"):
    """A straight ladder in the YZ plane at x = base.x, facing +Y."""
    x, y, z = base
    out = [rod((x, y, z), (x, y, z + height), 0.06, color),
           rod((x + width, y, z), (x + width, y, z + height), 0.06, color)]
    for i in range(rungs):
        zz = z + 0.25 + i * (height - 0.5) / max(1, rungs - 1)
        out.append(rod((x, y, zz), (x + width, y, zz), 0.045, color))
    return out


def railing(p0, p1, posts, height=0.9, color="metal"):
    """A hand rail from p0 to p1 with `posts` uprights."""
    a, b = Vector(p0), Vector(p1)
    out = [rod(a + Vector((0, 0, height)), b + Vector((0, 0, height)), 0.07, color),
           rod(a + Vector((0, 0, height * 0.5)), b + Vector((0, 0, height * 0.5)), 0.05, color)]
    for i in range(posts):
        t = i / max(1, posts - 1)
        p = a.lerp(b, t)
        out.append(rod(p, p + Vector((0, 0, height)), 0.055, color))
    return out
