"""Shared helpers for the R46b tunnel models (bore profile, arch ribs, lining panels).

Tunnel frame (Blender): X along the tube (a piece runs X 0..16), Y across the bore (-3..+3, +Y = walkway
side), Z up (floor top at Z 0). The bore is 6.0 m wide and 3.2 m high.
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import block, rod  # noqa: E402,F401

HALF_W = 3.0  # bore half width (Y)
BORE_H = 3.2  # bore height above the floor (Z)
SPRING_Z = 1.6  # where the arch starts (top of the straight walls is at WALL_LOW..SPRING_Z)
WALL_LOW = 0.8  # the dark tile band is below this height
PIECE_L = 16.0  # one tunnel piece along X
RING_STEP = 2.0  # arch ribs every 2 m
ARC_STEPS = 12  # arch facets (half ellipse)
RIB_T = 0.3  # rib thickness
WALKWAY_Y0 = 2.2  # walkway inner edge (0.8 m wide, against the +Y wall)
WALKWAY_H = 0.3  # raised 0.3 m above the floor


def profile():
    """Bore outline as (y, z) points from the floor on the -Y wall, over the arch, down to the +Y floor."""
    pts = [(-HALF_W, 0.0), (-HALF_W, WALL_LOW), (-HALF_W, SPRING_Z)]
    for k in range(1, ARC_STEPS + 1):
        th = math.pi * k / ARC_STEPS
        pts.append((-HALF_W * math.cos(th), SPRING_Z + SPRING_Z * math.sin(th)))
    pts += [(HALF_W, WALL_LOW), (HALF_W, 0.0)]
    return pts


def ring_xs():
    """X positions of the arch ribs (both piece ends included, so pieces meet cleanly)."""
    n = int(round(PIECE_L / RING_STEP))
    return [RING_STEP * i for i in range(n + 1)]


def arch_ribs(model, xs):
    """Thick rods along the bore outline at each rib station."""
    prof = profile()
    for x in xs:
        for (y0, z0), (y1, z1) in zip(prof, prof[1:]):
            model.add(rod((x, y0, z0), (x, y1, z1), RIB_T, "concrete_grey"))


def lining_panels(xs, seed=7):
    """Inner lining faces between rib stations: dark tile at the bottom, grey concrete with stained patches."""
    bm = common.new_bm()
    prof = profile()
    rng = random.Random(seed)
    for xa, xb in zip(xs, xs[1:]):
        for (y0, z0), (y1, z1) in zip(prof, prof[1:]):
            ym, zm = (y0 + y1) / 2, (z0 + z1) / 2
            if zm < WALL_LOW:
                colour = "soot"
            else:
                colour = "concrete_stain" if rng.random() < 0.15 else "concrete_grey"
            corners = [(xa, y0, z0), (xa, y1, z1), (xb, y1, z1), (xb, y0, z0)]
            # Faces point into the bore (toward the centre line at z = SPRING_Z)
            common.add_quad(bm, corners, (0.0, -ym, -(zm - SPRING_Z)), colour)
    return bm


def walkway_side_y(sign):
    """Y of a point on the walkway side (+1) or the far side (-1) at the wall."""
    return sign * HALF_W
