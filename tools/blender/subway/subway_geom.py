"""Shared geometry helpers for the R46a subway models (rods, boards, sloped parts, scatter).

Blender frame: X = width, Y = depth, Z = up (metres). Front of a station part = +Y (Godot -Z).
"""
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import bmesh  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import common  # noqa: E402

X_DIR = (1.0, 0.0, 0.0)
Y_DIR = (0.0, 1.0, 0.0)
Z_DIR = (0.0, 0.0, 1.0)
CAT = "props"


def place(bm, center, x_dir, y_hint):
    """Turns a bmesh built along its local X/Y/Z so X follows `x_dir`, Y follows `y_hint`, then moves it to `center`."""
    x = Vector(x_dir).normalized()
    hint = Vector(y_hint)
    y = (hint - x * hint.dot(x)).normalized()
    z = x.cross(y)
    rot = Matrix(((x.x, y.x, z.x), (x.y, y.y, z.y), (x.z, y.z, z.z))).to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(center) @ rot, verts=list(bm.verts))
    bm.normal_update()
    return bm


def block(size, loc=(0.0, 0.0, 0.0), rot=(0.0, 0.0, 0.0), color="concrete_grey"):
    """Box of `size` (w, d, h) centred at `loc`, turned by Euler `rot`."""
    bm = common.make_box(size, color=color)
    common.transform(bm, loc=loc, rot=rot)
    return bm


def rod(p0, p1, thick, color="metal"):
    """Square rod from p0 to p1 (post, rail, chain, rung, beam)."""
    a, b = Vector(p0), Vector(p1)
    d = b - a
    bm = common.make_box((d.length, thick, thick), color=color)
    hint = Z_DIR if abs(d.normalized().z) < 0.9 else X_DIR
    return place(bm, (a + b) / 2, d, hint)


def plank(p0, p1, width_dir, width, thick, color="wood_crate"):
    """Flat board from p0 to p1; `width` runs along `width_dir`, `thick` is perpendicular to the board."""
    a, b = Vector(p0), Vector(p1)
    d = b - a
    bm = common.make_box((d.length, width, thick), color=color)
    return place(bm, (a + b) / 2, d, width_dir)


def cyl(radius, z0, z1, x=0.0, y=0.0, seg=8, color="metal"):
    """Upright round post from z0 to z1 at (x, y)."""
    return common.make_frustum(radius, radius, z0, z1, segments=seg, center=(x, y), color=color)


def blob(x, y, z, rx, ry, rz, color="leaf_dark", seed=0):
    """Small lumpy blob (rubble, litter, moss, leaves)."""
    return common.make_icosphere(subdiv=1, jitter=0.25, seed=seed, radius=(rx, ry, rz),
                                 loc=(x, y, z), color=color)


def scatter(seed, count, x_range, y_range, z, size_range, colors):
    """Deterministic random blobs on a flat area: returns a list of bmeshes."""
    rng = random.Random(seed)
    out = []
    for i in range(count):
        x = rng.uniform(*x_range)
        y = rng.uniform(*y_range)
        s = rng.uniform(*size_range)
        out.append(blob(x, y, z, s, s * rng.uniform(0.6, 1.0), s * 0.4, colors[i % len(colors)], seed=seed + i))
    return out


def add_all(model, bms):
    """Adds every bmesh of a list to the model's visual parts."""
    for bm in bms:
        model.add(bm)
