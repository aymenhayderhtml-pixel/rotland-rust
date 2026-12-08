"""Shared helpers for the mine kit (MINE-4A): palette, stone, timber, iron, lettering, colliders.

Used by mine_structure.py. Builds on tools/blender/hq/kit.py (faceted colours, face atlas, export).
Coordinates: metres, +Y forward, +Z up, origin bottom-centre.
Colliders are unjoined boxes named "<model>-col_<n>" (the baker reads names containing "-col").
"""
import math
import os
import sys

import bmesh
from mathutils import Matrix, Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "mine")
SHOTS = kit.PREVIEW_DIR
PI = math.pi

C = {
    "timber": "#6b4a2e", "timber_light": "#8a6440", "timber_dark": "#4a3320", "timber_grey": "#7d7467",
    "board": "#5c4630", "letter": "#d9cba8",
    "iron": "#3b3936", "iron_light": "#5a554e", "bolt": "#6e6a64", "rust": "#7a4428",
    "stone": "#6f6a62", "stone_light": "#837d72", "stone_dark": "#5a5650",
    "steel": "#6d7074", "steel_dark": "#34363a", "steel_light": "#8a8d91", "rivet": "#a3a6aa",
    "patch": "#7a5a3c", "wheel": "#3d3f43",
    "rail": "#5f6266", "cable": "#1d1c1b", "bulb": "#f2d27a",
    "ore_coal": "#23211f", "ore_iron": "#7a4a33", "ore_copper": "#4f6b52",
    "ore_gold": "#9c8443", "ore_quartz": "#b5b0a4",
}

# 5x7 pixel letters for the sign ("1" = raised pixel, first row is the top)
FONT = {
    "M": ["10001", "11011", "10101", "10101", "10001", "10001", "10001"],
    "I": ["11111", "00100", "00100", "00100", "00100", "00100", "11111"],
    "N": ["10001", "11001", "10101", "10011", "10001", "10001", "10001"],
    "E": ["11111", "10000", "10000", "11110", "10000", "10000", "11111"],
}


def stone(name, center, size, rnd, color=None, subdiv=2, jitter=0.18, tone=0.14):
    """Irregular rock: icosphere (80 tris at subdiv 1, 320 at 2), random turn, jittered corners."""
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=subdiv + 1, radius=1.0)  # subdiv 1 = 80 faces, 2 = 320
    axis = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1))).normalized()
    rot = Matrix.Rotation(rnd.uniform(0, 2 * PI), 4, axis)
    for v in bm.verts:
        j = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1))) * jitter
        co = Vector(v.co) + j
        co = Vector((co.x * size[0], co.y * size[1], co.z * size[2]))
        v.co = rot @ co
    return kit.place(kit.bm_obj(name, bm, color or C["stone"], tone), center)


def wood(name, loc, size, color=None, bev=0.02, rot=(0, 0, 0), tone=0.08):
    return kit.box(name, size, loc=loc, rot=rot, color=color or C["timber"], bev=bev,
                   segs=2 if bev else 1, tone=tone)


def iron(name, loc, size, rot=(0, 0, 0), bev=0.0, tone=0.05):
    return kit.box(name, size, loc=loc, rot=rot, color=C["iron"], bev=bev, tone=tone)


def bolt(name, pos, axis="y", r=0.022, depth=0.03, color=None):
    """Round head or nut; axis = the direction it sticks out of."""
    rot = {"x": (0, PI / 2, 0), "y": (PI / 2, 0, 0), "z": (0, 0, 0)}[axis]
    return kit.cyl(name, r, depth, loc=pos, rot=rot, color=color or C["bolt"], segs=8, tone=0.0)


def panel(name, size, loc, color, tone=0.08, cuts=0, outer=1, dents=()):
    """A box cut into a grid (cuts per edge) so dents can be pressed into its outer face.
    Outer face = plane x = outer * size[0] / 2. dents: (y, z, radius, depth) in local space."""
    obj = kit.box(name, size, loc=loc, color=color, tone=tone)
    if cuts <= 0:
        return obj
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.subdivide_edges(bm, edges=list(bm.edges), cuts=cuts, use_grid_fill=True)
    plane = outer * size[0] / 2
    for cy, cz, r, depth in dents:
        for v in bm.verts:
            if abs(v.co.x - plane) < 1e-6:
                d = math.hypot(v.co.y - cy, v.co.z - cz)
                if d < r:
                    v.co.x -= outer * depth * (1 - d / r) ** 2
    bm.to_mesh(obj.data)
    bm.free()
    return obj


def extrude_xz(name, pts, y0, y1, color, tone=0.05):
    """Profile given as (x, z) points, extruded along Y from y0 to y1 (rails, beams)."""
    n = len(pts)
    v = [(x, y0, z) for x, z in pts] + [(x, y1, z) for x, z in pts]
    f = [tuple(range(n)), tuple(reversed(range(n, 2 * n)))]
    for i in range(n):
        j = (i + 1) % n
        f.append((i, j, n + j, n + i))
    return kit.mesh_obj(name, v, f, color, tone)


def sign_letters(name, text, y, z_mid, px, color, rnd=None, wear=0.0):
    """Raised pixel letters centred on x=0 at height z_mid (middle row). Some pixels can be worn away."""
    parts = []
    total = (len(text) * 5 + (len(text) - 1)) * px
    x = -total / 2
    for ch in text:
        for r, row in enumerate(FONT[ch]):
            for c, bit in enumerate(row):
                if bit == "1" and not (rnd and rnd.random() < wear):
                    loc = (-(x + (c + 0.5) * px), y, z_mid + (3 - r) * px)  # mirrored: reads correctly from +Y
                    parts.append(kit.box(name, (px * 0.9, 0.025, px * 0.9), loc=loc, color=color, tone=0.04))
        x += 6 * px
    return parts


def collider(name, size, loc, rot=(0, 0, 0)):
    """Simple solid for the game (exported unjoined, not drawn)."""
    return kit.box(name, size, loc=loc, rot=rot, color="#ffffff", tone=0.0)
