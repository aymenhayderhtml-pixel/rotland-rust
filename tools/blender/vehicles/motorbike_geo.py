"""Shared geometry helpers and dimensions for the Rotland motorbike.

Pure bmesh, no export here. Coordinates are metres in Blender space:
  +Y = forward (Godot/Rotland -Z)   +X = right   +Z = up
Origin sits on the ground, centred between the axles.

Contract: docs/VEHICLE_CONTRACT.md (motorbike section).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import bmesh  # noqa: E402
from mathutils import Vector  # noqa: E402
import common  # noqa: E402

# Core dimensions (metres)
FRONT_Y = 0.72
REAR_Y = -0.72
FRONT_RADIUS = 0.33
REAR_RADIUS = 0.34
FRONT_HALF_WIDTH = 0.070
REAR_HALF_WIDTH = 0.100
SEAT_Z = 0.94

# Livery palettes. Same mesh, different palette colours: body paint, stripe accent,
# bright trim (bolts, caps) and the scrap-patch colour.
LIVERIES = [
    ("black_gold", {"body": "gun_black", "body2": "pants_dark", "accent": "wheat_gold", "trim": "brass", "patch": "rust"}),
    ("rust_camo", {"body": "rust", "body2": "rust_dark", "accent": "wheat_gold", "trim": "rock_mid", "patch": "cloth_olive"}),
    ("hazard", {"body": "wheat_gold", "body2": "canvas_khaki", "accent": "gun_black", "trim": "carrot_orange", "patch": "rust"}),
    ("zombie_hunter", {"body": "cloth_olive", "body2": "grime_green", "accent": "blood_dark", "trim": "crop_green", "patch": "rust"}),
    ("white_race", {"body": "car_white", "body2": "snow_shadow", "accent": "car_blue", "trim": "red_paint", "patch": "metal"}),
    ("blood_red", {"body": "car_red", "body2": "blood_dark", "accent": "wheat_gold", "trim": "gun_black", "patch": "rust"}),
]

WRECK_COLORS = {"body": "rust", "body2": "rust_dark", "accent": "metal", "trim": "rock_mid",
                "patch": "rock_dark"}


def box(size, loc=(0.0, 0.0, 0.0), rot=(0.0, 0.0, 0.0), color="metal"):
    """Closed outward-facing box with optional Euler XYZ rotation."""
    bm = common.make_box(size, loc=(0.0, 0.0, 0.0), color=color)
    if rot != (0.0, 0.0, 0.0) or loc != (0.0, 0.0, 0.0):
        common.transform(bm, loc=loc, rot=rot)
    return bm


def beam(p0, p1, radius, color="gun_black", segments=6):
    """Round strut / tube / pipe connecting two 3D points."""
    v0 = Vector(p0)
    v1 = Vector(p1)
    delta = v1 - v0
    length = delta.length
    bm = common.make_frustum(radius, radius, -length * 0.5, length * 0.5,
                            segments=segments, color=color)
    quat = Vector((0.0, 0.0, 1.0)).rotation_difference(delta.normalized())
    bmesh.ops.rotate(bm, cent=(0.0, 0.0, 0.0), matrix=quat.to_matrix(), verts=list(bm.verts))
    bmesh.ops.translate(bm, vec=(v0 + v1) * 0.5, verts=list(bm.verts))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def closed_loft(bottom, top, side_colors, top_color, bottom_color):
    """Watertight shared-vertex hexahedron between two 4-corner rings."""
    bm = common.new_bm()
    layer = bm.faces.layers.int[common.LAYER]
    lower = [bm.verts.new(p) for p in bottom]
    upper = [bm.verts.new(p) for p in top]

    def face(verts, color):
        f = bm.faces.new(verts)
        f[layer] = common.palette.key_of(color)

    for i in range(4):
        j = (i + 1) % 4
        face([lower[i], lower[j], upper[j], upper[i]], side_colors[i])
    face(upper, top_color)
    face(list(reversed(lower)), bottom_color)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def loft(sections, colors, cap_colors=None):
    """Closed tube through N rings of the same vertex count.

    `sections` is a list of rings (each a list of 3D points). `colors` is either one
    colour for every side face or a list with one colour per segment. End caps use
    `cap_colors` = (front, back) or the first side colour.
    """
    bm = common.new_bm()
    layer = bm.faces.layers.int[common.LAYER]
    rings = [[bm.verts.new(p) for p in section] for section in sections]
    n = len(rings[0])
    for k, (a, b) in enumerate(zip(rings, rings[1:])):
        segment = colors[k] if isinstance(colors, (list, tuple)) else colors
        for i in range(n):
            j = (i + 1) % n
            if isinstance(segment, (list, tuple)):
                color = segment[i % len(segment)]
            else:
                color = segment
            f = bm.faces.new([a[i], a[j], b[j], b[i]])
            f[layer] = common.palette.key_of(color)
    def first_color(c):
        return c[0] if isinstance(c, (list, tuple)) else c

    front_cap, back_cap = cap_colors or (
        first_color(colors[0]) if isinstance(colors, (list, tuple)) else colors,
        first_color(colors[-1]) if isinstance(colors, (list, tuple)) else colors,
    )
    f = bm.faces.new(list(reversed(rings[0])))
    f[layer] = common.palette.key_of(back_cap)
    f = bm.faces.new(rings[-1])
    f[layer] = common.palette.key_of(front_cap)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def rivet(loc, radius=0.008, color="chrome", rot=(0.0, 0.0, 0.0)):
    """Small proud bolt head."""
    bm = common.make_frustum(radius, radius * 0.75, 0.0, 0.010, segments=6, color=color)
    common.transform(bm, loc=loc, rot=rot)
    return bm


def plate(size, loc, rot, color, rivets=4, rivet_color="brass", patch_color=None):
    """Welded scrap plate with riveted corners (optionally a rust patch in the middle)."""
    parts = [box(size, loc=loc, rot=rot, color=color)]
    sx, sy = size[0] * 0.5, size[1] * 0.5
    offsets = [(-sx * 0.7, -sy * 0.7), (sx * 0.7, -sy * 0.7),
               (-sx * 0.7, sy * 0.7), (sx * 0.7, sy * 0.7)][:rivets]
    import math
    cos_r, sin_r = math.cos(rot[2]), math.sin(rot[2])
    for ox, oy in offsets:
        x = loc[0] + ox * cos_r - oy * sin_r
        y = loc[1] + ox * sin_r + oy * cos_r
        z = loc[2] + size[2] * 0.5
        parts.append(rivet((x, y, z), color=rivet_color,
                           rot=(rot[0], rot[1], rot[2])))
    if patch_color:
        parts.append(box((size[0] * 0.45, size[1] * 0.40, size[2] * 0.6),
                         loc=loc, rot=rot, color=patch_color))
    return parts
