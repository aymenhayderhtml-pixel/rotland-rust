"""Wheels for the Rotland motorbike. Pure bmesh: no export here.

One wheel is a thick rounded tyre with shallow tread blocks, a solid riveted disc
cover filling the whole rim on each side, a locking hub and a drilled brake rotor.
The wheel is modelled around the Z axis and then turned so its axle runs along X
(the Blender/Rotland left-right axis), with the origin exactly at the wheel centre
so R99 can spin it around X and steer it around Y.

Coordinates are metres in Blender space:
  +Y = forward (Godot/Rotland -Z)   +X = right   +Z = up
Contract: docs/VEHICLE_CONTRACT.md (motorbike section).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import bmesh  # noqa: E402
import common  # noqa: E402

SEGMENTS = 32


def _box(size, loc=(0.0, 0.0, 0.0), rot=(0.0, 0.0, 0.0), color="tire_black"):
    bm = common.make_box(size, loc=(0.0, 0.0, 0.0), color=color)
    if rot != (0.0, 0.0, 0.0) or loc != (0.0, 0.0, 0.0):
        common.transform(bm, loc=loc, rot=rot)
    return bm


def _tire(radius, half_width, color):
    """Thick rounded tyre carcass: six rings of 16 segments, capped on both sides."""
    bm = common.new_bm()
    layer = bm.faces.layers.int[common.LAYER]
    key = common.palette.key_of(color)
    r_side = radius * 0.70
    rings_def = [
        (-half_width, r_side),
        (-half_width * 0.88, radius * 0.90),
        (-half_width * 0.46, radius - 0.006),
        (half_width * 0.46, radius - 0.006),
        (half_width * 0.88, radius * 0.90),
        (half_width, r_side),
    ]
    rings = []
    for z, rad in rings_def:
        rings.append([
            bm.verts.new((math.cos(a) * rad, math.sin(a) * rad, z))
            for a in (2.0 * math.pi * i / SEGMENTS for i in range(SEGMENTS))
        ])
    for lower, upper in zip(rings, rings[1:]):
        for i in range(SEGMENTS):
            j = (i + 1) % SEGMENTS
            face = bm.faces.new([lower[i], lower[j], upper[j], upper[i]])
            face[layer] = key
    face = bm.faces.new(list(reversed(rings[0])))
    face[layer] = key
    face = bm.faces.new(rings[-1])
    face[layer] = key
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def build_wheel(radius, half_width, lugs=18, tire="tire_black", disc="rock_dark",
                rivet="chrome", hub="gun_black", brake=True):
    """One complete wheel, origin at its centre, axle along X, outer face on -X."""
    parts = [_tire(radius, half_width, tire)]

    # Shallow tread blocks: wide, low and barely proud of the carcass
    for i in range(lugs):
        a = 2.0 * math.pi * (i + 0.5) / lugs
        cx = math.cos(a) * (radius - 0.014)
        cy = math.sin(a) * (radius - 0.014)
        parts.append(_box((0.012, 0.095, half_width * 1.55), loc=(cx, cy, 0.0),
                          rot=(0.0, 0.0, a), color=tire))

    # Solid riveted disc cover filling the whole rim on both faces
    for sign in (-1, 1):
        z_in = half_width * 0.55 * sign
        z_out = (half_width + 0.010) * sign
        parts.append(common.make_frustum(radius * 0.70, radius * 0.66,
                                        min(z_in, z_out), max(z_in, z_out),
                                        segments=SEGMENTS, color=disc))
        # Outer rim ring
        parts.append(common.make_frustum(radius * 0.715, radius * 0.700,
                                        z_out, z_out + 0.010 * sign,
                                        segments=SEGMENTS, color="metal"))
        for k in range(18):
            a = 2.0 * math.pi * k / 18.0
            rr = radius * 0.52
            rivet_bm = common.make_frustum(0.012, 0.009, 0.0, 0.014, segments=6, color=rivet)
            common.transform(rivet_bm, loc=(math.cos(a) * rr, math.sin(a) * rr, z_out),
                             rot=(math.pi if sign < 0 else 0.0, 0.0, 0.0))
            parts.append(rivet_bm)

    # Locking hub cap proud on the outer face
    parts.append(common.make_frustum(0.050, 0.042, -(half_width + 0.030),
                                    half_width + 0.030, segments=8, color=hub))

    if brake:
        parts.append(common.make_frustum(radius * 0.32, radius * 0.32,
                                        half_width - 0.008, half_width + 0.020,
                                        segments=10, color="metal"))
        for k in range(12):
            a = 2.0 * math.pi * k / 12.0
            hole = common.make_frustum(0.009, 0.009, 0.0, 0.012, segments=6, color="gun_black")
            common.transform(hole, loc=(math.cos(a) * radius * 0.22,
                                        math.sin(a) * radius * 0.22, half_width + 0.012))
            parts.append(hole)

    # Hub cap bolts and a valve stem on the rim
    for k in range(6):
        a = 2.0 * math.pi * k / 6.0
        parts.append(common.make_frustum(0.008, 0.006, -(half_width + 0.034),
                                        half_width + 0.042, segments=6, color="brass"))
        common.transform(parts[-1], loc=(0.0, 0.0, 0.0))
        bmesh.ops.translate(parts[-1], vec=(math.cos(a) * 0.030, math.sin(a) * 0.030, 0.0),
                           verts=list(parts[-1].verts))
    stem = common.make_frustum(0.006, 0.005, 0.0, 0.030, segments=6, color="brass")
    common.transform(stem, loc=(radius * 0.60, 0.0, half_width - 0.005), rot=(math.pi / 2.0, 0.0, 0.0))
    parts.append(stem)

    combined = common.combine(parts)
    # Cylinder axis +Z -> +X so the wheel rolls around X and the outer face looks along -X
    common.transform(combined, rot=(0.0, math.pi / 2.0, 0.0))
    bmesh.ops.triangulate(combined, faces=list(combined.faces))
    bmesh.ops.recalc_face_normals(combined, faces=list(combined.faces))
    return combined
