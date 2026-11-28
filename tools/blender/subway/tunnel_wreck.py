"""R46b derailed wreck: a 10 m metro car, 2.8 m wide, tilted 12 deg toward -Y (the far wall).

Build frame: X along the car (-5..5), Y across (-1.4..1.4), Z up with the bottom at Z 0 BEFORE the tilt.
The tilt is a rotation about X through the origin, so the -Y bottom corner drops about 0.29 m below Z 0.
Origin = centre bottom before the tilt (grip 0,0,0). Nothing is moved after the tilt (03 uses the same).
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob, rod, add_all  # noqa: E402

TILT_DEG = 12.0
BUDGET = 25000
HALF_L = 5.0
HALF_W = 1.4


def _body(parts):
    """Skirt, floor, side walls with smashed windows, roof, and a peeled roof edge."""
    parts.append(block((10.0, 2.6, 0.25), loc=(0.0, 0.0, 0.125), color="rust_dark"))  # skirt
    parts.append(block((9.9, 2.6, 0.08), loc=(0.0, 0.0, 0.3), color="soot"))  # floor
    for sign in (-1, 1):
        y = sign * (HALF_W - 0.04)
        parts.append(block((9.6, 0.08, 2.2), loc=(0.0, y, 1.4), color="car_blue"))
        for k, x in enumerate((-3.5, -1.5, 0.5, 2.5)):
            if (k + (sign > 0)) % 3 == 0:  # smashed window: dark hole and a crack
                parts.append(block((1.4, 0.03, 1.0), loc=(x, sign * (HALF_W + 0.005), 1.8), color="soot"))
            else:
                parts.append(block((1.4, 0.03, 1.0), loc=(x, sign * (HALF_W + 0.01), 1.8), color="glass_dark"))
            parts.append(rod((x - 0.5, sign * (HALF_W + 0.03), 1.2), (x + 0.2, sign * (HALF_W + 0.03), 1.6),
                             0.015, "soot"))
    parts.append(block((9.6, 2.6, 0.1), loc=(0.0, 0.0, 2.75), color="metal"))  # roof
    parts.append(block((9.0, 0.5, 0.06), loc=(-0.5, 1.25, 2.95), rot=(-0.3, 0.0, 0.0), color="rust"))  # peeled edge
    for x in (-3.0, 0.0, 3.0):  # roof vents, dented
        parts.append(block((1.0, 0.8, 0.14), loc=(x, 0.2, 2.9), color="rust_dark"))


def _crushed_end(parts):
    """The +X end folds in: four crumpled plates at different angles, one torn off the top."""
    for k in range(4):
        parts.append(block((0.08, 1.2, 1.9), loc=(4.6 + 0.12 * k, -0.5 + 0.35 * k, 1.3),
                           rot=(0.1 * k, 0.4 + 0.12 * k, 0.2 * k), color="car_blue" if k % 2 == 0 else "rust"))
    parts.append(block((0.1, 1.6, 0.8), loc=(5.0, 0.0, 2.3), rot=(0.0, 0.0, 0.5), color="rust_dark"))


def _bogies(parts):
    """Two bogies: the rear one bent, both with four dirty wheels."""
    for x, rot_z in ((-3.2, 0.15), (3.4, -0.08)):
        parts.append(block((2.4, 2.0, 0.2), loc=(x, 0.0, 0.25), rot=(0.0, 0.0, rot_z), color="tire_black"))
        for y in (-1.0, 1.0):
            for dx in (-0.8, 0.8):
                bm = common.make_frustum(0.2, 0.2, -0.05, 0.05, segments=10, color="tire_black")
                common.transform(bm, rot=(math.pi / 2, 0.0, 0.0), loc=(x + dx, y, 0.2))
                parts.append(bm)
        parts.append(block((0.3, 0.04, 0.08), loc=(x, 1.05, 0.42), color="rust_dark"))


def _inside(parts):
    """Fallen seats and a rail pole, seen through the windows and the gap."""
    for x, y in ((-2.0, -0.9), (-2.0, 0.9), (1.5, -0.9)):
        parts.append(block((0.8, 0.4, 0.07), loc=(x, y, 0.5), rot=(0.2, 0.0, 0.1), color="wood_crate"))
        parts.append(block((0.8, 0.07, 0.5), loc=(x, y - 0.2, 0.8), rot=(0.9, 0.0, 0.0), color="wood_crate"))
    parts.append(rod((0.0, 0.0, 0.3), (0.0, 0.0, 2.6), 0.03, "chrome"))


def _rubble(parts, seed):
    """Concrete and litter under and beside the car (scatter on the ground, not inside the body)."""
    rng = random.Random(seed)
    for k in range(18):
        x = rng.uniform(-4.5, 4.5)
        y = rng.choice((-1, 1)) * rng.uniform(1.5, 2.4)
        s = rng.uniform(0.15, 0.3)
        parts.append(blob(x, y, 0.05, s, s * 0.8, s * 0.5, rng.choice(("rock_mid", "concrete_stain", "rock_dark")),
                          seed=seed + k))


def build_wreck_car(m):
    """Tilted 10 m car (all body parts turned together), then the rubble on the ground (not tilted)."""
    parts = []
    _body(parts)
    _crushed_end(parts)
    _bogies(parts)
    _inside(parts)
    for bm in parts:
        common.transform(bm, rot=(math.radians(TILT_DEG), 0.0, 0.0))
    add_all(m, parts)
    add_all(m, _rubble_parts(1801))


def _rubble_parts(seed):
    """The rubble bmeshes, kept apart from the car so the tilt does not move them."""
    parts = []
    _rubble(parts, seed)
    return parts


def build_all():
    """Builds the wreck; returns (name, ok) pairs."""
    ok = common.run_model("subway_wreck_car", CAT, BUDGET, build_wreck_car, grip=(0.0, 0.0, 0.0))
    return [("subway_wreck_car", ok)]
