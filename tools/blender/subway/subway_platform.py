"""R46a platform and track pieces: platform slab 4 x 2 m, black-and-yellow edge post, track bed.

Origins bottom centre. No colliders (03 owns the platform and track collision boxes).
Platform slab: top surface at z 0.3 (the floor), yellow edge strip on the +Y long side.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob, cyl, rod, scatter, add_all  # noqa: E402

FRONT_VIEW = (0.5, 0.9, 0.6)


def build_platform_slab(m):
    """4 x 2 m slab: concrete core, tile top with seams, yellow edge strip, drain grate, crack, grime."""
    m.add(block((4.0, 2.0, 0.3), loc=(0.0, 0.0, 0.15), color="concrete_grey"))
    m.add(block((3.96, 1.96, 0.02), loc=(0.0, 0.0, 0.31), color="limestone_dark"))
    for x in (-1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5):  # tile seams across the slab top
        m.add(block((0.012, 1.78, 0.01), loc=(x, -0.1, 0.325), color="mortar"))
    for y in (-0.6, 0.2):  # seams along the slab
        m.add(block((3.96, 0.012, 0.01), loc=(0.0, y, 0.325), color="mortar"))
    m.add(block((4.0, 0.2, 0.02), loc=(0.0, 0.9, 0.33), color="wheat_gold"))  # yellow edge strip
    m.add(block((0.5, 0.5, 0.02), loc=(-1.2, -0.2, 0.33), color="metal"))  # drain grate
    for k in range(-2, 3):
        m.add(block((0.5, 0.02, 0.02), loc=(-1.2, -0.2 + k * 0.1, 0.345), color="chrome"))
    m.add(block((1.5, 0.02, 0.01), loc=(0.5, -0.5, 0.335), rot=(0.0, 0.0, 0.1), color="soot"))  # crack
    m.add(block((0.02, 0.5, 0.01), loc=(0.9, -0.7, 0.335), rot=(0.0, 0.0, -0.3), color="soot"))
    add_all(m, scatter(12, 8, (-1.8, 1.8), (-0.9, 0.7), 0.335, (0.04, 0.07), ("grime_green", "soot", "leaf_dark")))


def build_platform_edge_post(m):
    """Black-and-yellow safety post 1 m high: striped body, base plate, cap, dirt."""
    m.add(block((0.3, 0.3, 0.05), loc=(0.0, 0.0, 0.025), color="metal"))
    for k in range(5):  # alternating stripes, slightly wider than the core
        z0 = 0.05 + k * 0.19
        m.add(cyl(0.065, z0, z0 + 0.19, seg=10, color="wheat_gold" if k % 2 == 0 else "soot"))
    m.add(cyl(0.06, 0.05, 1.0, seg=10, color="soot"))  # core
    m.add(cyl(0.075, 1.0, 1.04, seg=10, color="soot"))  # cap
    m.add(blob(0.1, 0.05, 0.08, 0.05, 0.05, 0.03, "grime_green", seed=9))


def build_track_bed(m):
    """Track section 4 m long: two rails on sleepers with clips, gravel, a puddle, litter."""
    m.add(block((4.0, 2.2, 0.12), loc=(0.0, 0.0, 0.06), color="rock_mid"))  # ballast base
    for x in (-1.8, -1.2, -0.6, 0.0, 0.6, 1.2, 1.8):  # sleepers
        m.add(block((0.25, 1.9, 0.15), loc=(x, 0.0, 0.195), color="wood_crate"))
    for y in (-0.75, 0.75):  # rails
        m.add(rod((-2.0, y, 0.25), (2.0, y, 0.25), 0.07, "metal"))
        m.add(rod((-2.0, y, 0.29), (2.0, y, 0.29), 0.03, "rust"))
        for x in (-1.8, -1.2, -0.6, 0.0, 0.6, 1.2, 1.8):
            m.add(block((0.1, 0.12, 0.05), loc=(x, y, 0.22), color="rust_dark"))  # clips
    m.add(block((0.9, 0.6, 0.01), loc=(1.0, 0.2, 0.125), color="swamp_mud"))  # puddle, flat
    add_all(m, scatter(88, 30, (-1.9, 1.9), (-1.0, 1.0), 0.14, (0.04, 0.08), ("rock_light", "rock_dark", "mortar")))
    m.add(block((0.2, 0.15, 0.05), loc=(-0.5, -0.9, 0.135), rot=(0.0, 0.0, 0.4), color="tarp_blue"))  # scrap


def build_all():
    """Builds the platform slab, edge post and track bed; returns (name, ok) pairs."""
    specs = (
        ("subway_platform_slab", build_platform_slab, 15000, None, FRONT_VIEW),
        ("subway_platform_edge_post", build_platform_edge_post, 15000, None, FRONT_VIEW),
        ("subway_track_bed", build_track_bed, 15000, None, FRONT_VIEW),
    )
    results = []
    for name, build_fn, budget, grip, view in specs:
        ok = common.run_model(name, CAT, budget, build_fn, grip=grip, view=view)
        results.append((name, ok))
    return results
