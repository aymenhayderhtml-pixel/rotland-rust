"""R46a-07 shell pieces: a 2 m wall segment (dark concrete with tile faces) and a 4 x 2 m ceiling slab.

Origins bottom centre. Visual only: the collision boxes come from `world/src/metro/subway_walk.rs`.
Wall segment: long axis X, 0.3 m thick (Y), 3.5 m tall. Ceiling slab: underside at z 0, 0.15 m thick.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob  # noqa: E402

FRONT_VIEW = (0.5, 0.9, 0.6)


def build_wall_segment(m):
    """2 x 0.3 x 3.5 m: dark concrete core, white tile faces on both sides up to 2.4 m, soot band on top."""
    m.add(block((2.0, 0.3, 3.5), loc=(0.0, 0.0, 1.75), color="concrete_grey"))
    for side in (-0.155, 0.155):
        m.add(block((2.0, 0.02, 2.4), loc=(0.0, side, 1.2), color="limestone"))
        m.add(block((2.0, 0.024, 0.02), loc=(0.0, side, 1.2), color="mortar"))  # tile course line
        m.add(block((2.0, 0.024, 0.02), loc=(0.0, side, 0.6), color="mortar"))
        m.add(block((0.012, 0.024, 2.4), loc=(0.0, side, 1.2), color="mortar"))  # joint at the middle
        m.add(block((0.6, 0.012, 0.012), loc=(0.5, side * 1.01, 1.8), color="soot"))  # crack
        m.add(blob(-0.6, side * 1.01, 0.25, 0.12, 0.01, 0.1, "grime_green", seed=int(abs(side) * 1000)))
    m.add(block((2.0, 0.32, 1.1), loc=(0.0, 0.0, 2.95), color="concrete_stain"))  # soot band above the tiles


def build_ceiling_segment(m):
    """4 x 2 x 0.15 m tile slab, underside at the origin: seams, one stain, one dead fitting."""
    m.add(block((4.0, 2.0, 0.15), loc=(0.0, 0.0, 0.075), color="limestone_dark"))
    for x in (-1.0, 0.0, 1.0):
        m.add(block((0.02, 2.0, 0.01), loc=(x, 0.0, 0.0), color="mortar"))
    m.add(block((4.0, 0.02, 0.01), loc=(0.0, 0.0, 0.0), color="mortar"))
    m.add(block((1.0, 0.8, 0.012), loc=(-1.1, 0.3, 0.0), color="grime_green"))  # water stain
    m.add(block((0.2, 0.2, 0.03), loc=(1.2, -0.4, -0.012), color="metal"))  # dead light fitting


def build_all():
    """Builds the wall segment and ceiling slab; returns (name, ok) pairs."""
    specs = (
        ("subway_wall_segment", build_wall_segment, 15000, None, FRONT_VIEW),
        ("subway_ceiling_segment", build_ceiling_segment, 15000, None, FRONT_VIEW),
    )
    results = []
    for name, build_fn, budget, grip, view in specs:
        ok = common.run_model(name, CAT, budget, build_fn, grip=grip, view=view)
        results.append((name, ok))
    return results
