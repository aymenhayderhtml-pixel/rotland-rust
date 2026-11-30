"""Outboard motor for the motor boat: clamp bracket with two screw handles on the transom, a tapered
midsection, a cowling (bevelled, with a band, side vents and a pull cord), a lower leg, a gearcase with a skeg,
a cavitation plate, a 3-blade propeller, a tiller arm and a rubber grip. Every piece touches the next one.

Build coordinates (metres, bow +Y, Z up). The transom outer face is at y = -1.805 (boat_parts stern at -1.8).
`engine_parts(open_cowling)` returns the parts as a list of bmeshes; `clamp_parts()` returns the clamp.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bmesh  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402
import common  # noqa: E402

TRANSOM_OUTER_Y = -1.805
PIVOT_Y, PIVOT_Z = -1.85, 0.52  # the clamp pivot: the engine swings about this point in the wreck
COWL_Y = -1.97  # the engine axis (cowling centre)


def _along_y(radius, y0, length, x, z, color, segments=6):
    """A round bar along +Y, from y0 to y0 + length, centred on (x, z)."""
    bm = common.make_frustum(radius, radius, 0.0, length, segments=segments, color=color)
    common.transform(bm, rot=(-math.pi / 2, 0.0, 0.0), loc=(x, y0, z))
    return bm


def clamp_parts():
    """Clamp bracket on the transom top, the inside jaw, two screw handles through the transom and knobs."""
    parts = [common.make_box((0.22, 0.12, 0.26), loc=(0.0, PIVOT_Y, 0.47), color="metal"),
             common.make_box((0.22, 0.14, 0.04), loc=(0.0, -1.72, 0.49), color="metal")]
    for x in (-0.15, 0.15):
        parts.append(_along_y(0.02, -1.99, 0.44, x, 0.40, "metal"))
        parts.append(common.make_box((0.07, 0.07, 0.07), loc=(x, -2.03, 0.40), color="gun_black"))
    return parts


def _midsection_and_leg():
    parts = [common.make_frustum(0.07, 0.13, 0.57, 0.86, segments=8, center=(0.0, COWL_Y), color="metal")]
    parts.append(common.make_box((0.09, 0.14, 0.65), loc=(0.0, COWL_Y, 0.245), color="gun_black"))
    parts.append(common.make_box((0.12, 0.30, 0.16), loc=(0.0, -2.00, -0.04), color="gun_black"))  # gearcase
    parts.append(common.make_box((0.03, 0.20, 0.10), loc=(0.0, -2.02, -0.17), color="gun_black"))  # skeg
    parts.append(common.make_box((0.20, 0.34, 0.03), loc=(0.0, -1.98, 0.07), color="metal"))  # cavitation plate
    return parts


def _propeller():
    """Shaft from the gearcase back, then three blades set 120 degrees apart around it."""
    hub = (0.0, -2.23, -0.04)
    parts = [_along_y(0.03, -2.24, 0.09, hub[0], hub[2], "metal")]
    for angle in (0.0, 2 * math.pi / 3, 4 * math.pi / 3):
        blade = common.make_box((0.05, 0.02, 0.14), loc=(0.0, 0.0, 0.075), color="metal")
        common.transform(blade, rot=(0.0, angle, 0.0), loc=hub)
        parts.append(blade)
    return parts


def _cowling(open_cowling):
    parts = [common.make_frustum(0.14, 0.16, 0.86, 0.90, segments=10, center=(0.0, COWL_Y), color="red_paint"),
             common.make_frustum(0.165, 0.165, 0.90, 0.93, segments=10, center=(0.0, COWL_Y), color="gun_black"),
             common.make_frustum(0.165, 0.15, 0.93, 1.04, segments=10, center=(0.0, COWL_Y), color="red_paint")]
    if not open_cowling:
        parts.append(common.make_frustum(0.15, 0.10, 1.04, 1.08, segments=10, center=(0.0, COWL_Y),
                                         color="red_paint"))
    for side in (-1, 1):
        for dy in (-0.05, 0.0, 0.05):
            if open_cowling and side > 0 and dy != 0.0:
                continue  # the starboard vents are knocked off
            parts.append(common.make_box((0.02, 0.025, 0.12), loc=(side * 0.17, COWL_Y + dy, 1.00),
                                         color="gun_black"))
    parts.append(common.make_box((0.012, 0.09, 0.012), loc=(0.0, -2.165, 1.00), color="gun_black"))  # pull cord
    parts.append(common.make_box((0.06, 0.03, 0.04), loc=(0.0, -2.22, 1.00), color="gun_black"))  # cord handle
    return parts


# Tiller grip centre, build coordinates (bow +Y, Z up). Export = build + (0, 0.22, 0.32), so the grip is
# (0.18, 0.90, 0.62) in game axes (R50-10 target). Right of the driver is +X; behind the seat is -Y.
GRIP_BUILD = Vector((0.18, -0.84, 0.58))
# Tiller socket on the cowling's front top edge; the arm slopes from it down to the grip.
SOCKET_BUILD = Vector((0.0, -1.80, 0.92))
ARM_RADIUS, GRIP_RADIUS, GRIP_HALF_M = 0.025, 0.024, 0.06


def _bar(p0, p1, radius, color, segments=6):
    """A round bar of equal radius from point p0 to point p1 (build coordinates)."""
    p0, p1 = Vector(p0), Vector(p1)
    d = p1 - p0
    bm = common.make_frustum(radius, radius, 0.0, d.length, segments=segments, color=color)
    rot = Vector((0.0, 0.0, 1.0)).rotation_difference(d).to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(p0) @ rot, verts=list(bm.verts))
    return bm


def _tiller():
    """Tiller arm from the cowling front edge, sloping down to the driver, with a rubber twist grip at its end."""
    socket = common.make_box((0.10, 0.08, 0.10), loc=tuple(SOCKET_BUILD), color="gun_black")
    arm = _bar(SOCKET_BUILD, GRIP_BUILD, ARM_RADIUS, "gun_black")
    u = (GRIP_BUILD - SOCKET_BUILD).normalized()
    grip = _bar(GRIP_BUILD - u * GRIP_HALF_M, GRIP_BUILD + u * GRIP_HALF_M, GRIP_RADIUS, "gun_black")
    return [socket, arm, grip]


def engine_parts(open_cowling=False):
    """Everything of the outboard except the clamp: the part list the wreck tilts as one unit."""
    parts = _midsection_and_leg() + _propeller() + _cowling(open_cowling) + _tiller()
    if open_cowling:
        # bare rusty engine block inside the open cowling, sitting on the midsection top
        parts.append(common.make_frustum(0.10, 0.10, 0.86, 1.00, segments=8, center=(0.0, COWL_Y), color="rust"))
        parts.append(common.make_box((0.08, 0.10, 0.10), loc=(0.04, COWL_Y + 0.02, 0.98), color="metal"))
        parts.append(common.make_box((0.06, 0.06, 0.12), loc=(-0.06, COWL_Y - 0.03, 0.97), color="rust_dark"))
    return parts
