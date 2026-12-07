"""Assembles the Rotland motorbike body and lists its game markers.

The bike is split so R99 can animate it:
  - the body (this module) carries the fairing, frame, engine and all markers,
  - `motorbike_wheel.py` builds the separate front and rear wheels (origin at the
    wheel centre), so code can spin them and steer the front one.

Blender coordinates: +Y forward (Godot -Z), +X right, +Z up, origin on the ground.
Contract: docs/VEHICLE_CONTRACT.md (motorbike section).
"""
import bmesh  # noqa: E402
import os  # noqa: E402
import sys  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import motorbike_geo as geo  # noqa: E402
import motorbike_mech as mech  # noqa: E402
import motorbike_panels as panels  # noqa: E402

# Empties exported as pack markers (name, Blender location)
EMPTIES = [
    ("seat_rider", (0.0, -0.24, 1.00)),
    ("grip_L", (-0.31, 0.36, 0.925)),
    ("grip_R", (0.31, 0.36, 0.925)),
    ("wheel_front", (0.0, geo.FRONT_Y, geo.FRONT_RADIUS)),
    ("wheel_rear", (0.0, geo.REAR_Y, geo.REAR_RADIUS)),
    ("headlight", (0.0, 0.81, 0.70)),
    ("exhaust", (0.210, -0.73, 0.47)),
    ("fuel_can", (0.0, -0.62, 1.12)),
    ("footpeg_L", (-0.24, -0.16, 0.36)),
    ("footpeg_R", (0.24, -0.16, 0.36)),
]


def build_body(colors, wreck=False):
    """The whole bike body as one triangulated bmesh (no wheels)."""
    parts = []
    parts += panels.shell(colors)
    parts += panels.headlight(colors)
    parts += panels.seat(colors)
    parts += panels.tail(colors)
    parts += panels.belly_pan(colors)
    parts += panels.stripes(colors)
    parts += panels.windscreen()
    parts += panels.front_fender(colors)
    parts += panels.rear_hugger(colors)
    parts += mech.frame()
    parts += mech.engine(colors)
    parts += mech.chain(colors)
    parts += mech.front_end(colors)
    parts += mech.exhaust(colors)
    parts += mech.fuel_can(colors)
    parts += mech.scrap_plates(colors, wreck=wreck)
    parts += mech.straps(colors)
    parts += mech.finish_details(colors, wreck=wreck)
    bm = common.combine(parts)
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def build_collider():
    """One convex box for physics (Blender metres, origin on the ground)."""
    bm = common.make_box((0.44, 1.94, 0.92), loc=(0.0, 0.0, 0.60), color="white")
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    return bm
