"""R46b tunnel pieces: the lining tube, the track bed, the raised walkway and a puddle.

Every piece has origin at the floor centre of its START (X 0), runs to X 16, and has no collider (03 owns those).
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob, cyl, rod, add_all, scatter  # noqa: E402
from tunnel_geom import (  # noqa: E402
    HALF_W, PIECE_L, WALKWAY_H, WALKWAY_Y0, arch_ribs, lining_panels, ring_xs,
)

ORIGIN = (0.0, 0.0, 0.0)  # grip=(0,0,0) keeps the build origin (the piece start on the floor)
BOX_BUDGET = 15000


def _lining(m):
    """Arch lining with ribs every 2 m, dark tile band, cable tray and two cable runs, dead lamps, cracks, damp."""
    xs = ring_xs()
    arch_ribs(m, xs)
    m.add(lining_panels(xs))
    # Dirt streaks and cracks on the walls
    for k, x in enumerate((1.5, 4.7, 8.2, 11.6, 14.8)):
        for sign in (-1, 1):
            y = sign * (HALF_W - 0.03)
            m.add(block((0.3, 0.02, 0.9), loc=(x, y, 1.2), color="concrete_stain"))
    for k, (x, z) in enumerate(((3.2, 1.9), (9.4, 2.6), (13.1, 1.1))):
        m.add(rod((x, -HALF_W + 0.02, z), (x + 0.5, -HALF_W + 0.02, z + 0.35), 0.04, "soot"))
    # Damp patch on the -Y wall (a thin dark quad just off the wall)
    m.add(block((2.4, 0.01, 1.1), loc=(11.0, -HALF_W + 0.015, 0.9), color="grime_green"))
    # Cable tray on the walkway side wall with two cable runs
    m.add(block((PIECE_L, 0.3, 0.1), loc=(PIECE_L / 2, HALF_W - 0.15, 2.3), color="rust_dark"))
    for z, sx in ((2.42, 2.78), (2.42, 2.92)):
        m.add(rod((0.0, sx, z), (PIECE_L, sx, z), 0.1, "tire_black"))
    for x in (2.0, 6.0, 10.0, 14.0):  # tray hangers
        m.add(rod((x, HALF_W - 0.02, 2.3), (x, HALF_W - 0.02, 2.0), 0.05, "rust_dark"))
    # Dead wall lamps every 4 m on the -Y wall (no emission)
    for x in (2.0, 6.0, 10.0, 14.0):
        m.add(rod((x, -HALF_W, 2.5), (x, -HALF_W + 0.3, 2.5), 0.05, "metal"))
        m.add(block((0.6, 0.3, 0.16), loc=(x, -HALF_W + 0.45, 2.45), color="metal"))
        m.add(block((0.52, 0.02, 0.1), loc=(x, -HALF_W + 0.61, 2.45), color="glass_dark"))
        m.add(rod((x - 0.2, -HALF_W + 0.62, 2.5), (x + 0.05, -HALF_W + 0.62, 2.4), 0.02, "soot"))


def build_tube_segment(m):
    """16 m arch lining piece (no floor)."""
    _lining(m)


def build_track_segment(m):
    """16 m track piece: ballast bed across the full bore, sleepers, twin rails, joint plate, gravel, puddles, drain."""
    m.add(block((PIECE_L, 2 * HALF_W, 0.1), loc=(PIECE_L / 2, 0.0, -0.05), color="soot"))  # bed, top at Z 0
    x = 0.3
    while x < PIECE_L - 0.2:  # sleepers every 0.6 m
        m.add(block((0.22, 2.6, 0.1), loc=(x, 0.0, 0.05), color="wood_crate"))
        x += 0.6
    for sy in (-0.75, 0.75):  # twin rails: foot, web, head
        m.add(block((PIECE_L, 0.14, 0.02), loc=(PIECE_L / 2, sy, 0.11), color="rust_dark"))
        m.add(block((PIECE_L, 0.03, 0.04), loc=(PIECE_L / 2, sy, 0.13), color="metal"))
        m.add(block((PIECE_L, 0.07, 0.04), loc=(PIECE_L / 2, sy, 0.17), color="metal"))
    m.add(block((0.5, 0.2, 0.1), loc=(PIECE_L / 2, -0.75, 0.2), color="rust_dark"))  # rail joint plate
    m.add(block((0.5, 0.2, 0.1), loc=(PIECE_L / 2, 0.75, 0.2), color="rust_dark"))
    # Drain grate in the floor, on the -Y side
    m.add(block((1.2, 0.8, 0.02), loc=(5.0, -2.2, 0.01), color="rust_dark"))
    for k in range(5):
        m.add(block((0.04, 0.7, 0.03), loc=(4.5 + k * 0.25, -2.2, 0.025), color="metal"))
    add_all(m, scatter(611, 60, (0.3, 15.7), (-2.8, 2.0), 0.02, (0.05, 0.1),
                       ("rock_mid", "rock_dark", "concrete_stain", "soot")))
    for k, (x0, y0) in enumerate(((3.5, -1.8), (12.0, 1.6))):  # two shallow puddles
        bm = common.make_frustum(0.55, 0.55, 0.0, 0.02, segments=12, center=(x0, y0), color="glass_dark")
        common.transform(bm, scale=(1.0, 0.6, 1.0))
        m.add(bm)
    for x0, y0 in ((3.5, -1.8), (12.0, 1.6)):  # grime rim
        for j in range(10):
            a = 2 * math.pi * j / 10
            m.add(blob(x0 + 0.55 * math.cos(a), y0 + 0.33 * math.sin(a), 0.01, 0.07, 0.05, 0.015,
                       "grime_green", seed=700 + j))
    add_all(m, [blob(2.2 + k * 2.9, -0.4 + (k % 3) * 0.6, 0.02, 0.1, 0.06, 0.04, "rust_dark", seed=720 + k)
                for k in range(5)])  # litter


def build_walkway_segment(m):
    """16 m raised walkway on the +Y side: 0.8 m wide, top at Z 0.3, steel kerb, yellow nosing, worn treads."""
    width = 0.8  # Y 2.2..3.0, against the +Y wall
    yc = WALKWAY_Y0 + width / 2
    m.add(block((PIECE_L, width, WALKWAY_H), loc=(PIECE_L / 2, yc, WALKWAY_H / 2), color="concrete_grey"))
    m.add(block((PIECE_L, 0.06, 0.08), loc=(PIECE_L / 2, WALKWAY_Y0 - 0.03, WALKWAY_H + 0.04), color="metal"))
    m.add(block((PIECE_L, 0.1, 0.01), loc=(PIECE_L / 2, WALKWAY_Y0 + 0.02, WALKWAY_H + 0.005),
                color="wheat_gold"))  # yellow nosing on the track edge
    x = 0.5
    while x < PIECE_L:  # worn treads, one crack line every 0.8 m
        m.add(block((0.05, width - 0.1, 0.01), loc=(x, yc, WALKWAY_H + 0.005), color="soot"))
        x += 0.8
    for x in range(1, int(PIECE_L)):  # bolts on the kerb
        m.add(cyl(0.03, WALKWAY_H, WALKWAY_H + 0.05, x, WALKWAY_Y0 - 0.03, seg=6, color="rust_dark"))
    add_all(m, scatter(811, 14, (0.5, 15.5), (WALKWAY_Y0 + 0.1, HALF_W - 0.1), WALKWAY_H + 0.01,
                       (0.04, 0.08), ("grime_green", "leaf_dark")))  # moss in the cracks


def build_puddle(m):
    """2.0 x 1.4 m shallow puddle, origin at the floor centre."""
    bm = common.make_frustum(1.0, 1.0, 0.0, 0.02, segments=16, color="glass_dark")
    common.transform(bm, scale=(1.0, 0.7, 1.0))
    m.add(bm)
    for j in range(16):
        a = 2 * math.pi * j / 16
        m.add(blob(math.cos(a), 0.7 * math.sin(a), 0.01, 0.1, 0.07, 0.012, "grime_green", seed=900 + j))


def build_all():
    """Builds the four tube pieces; returns (name, ok) pairs."""
    specs = (
        ("subway_tunnel_segment", build_tube_segment),
        ("subway_tunnel_track_segment", build_track_segment),
        ("subway_tunnel_walkway_segment", build_walkway_segment),
        ("subway_tunnel_puddle", build_puddle),
    )
    results = []
    for name, build_fn in specs:
        grip = ORIGIN if name != "subway_tunnel_puddle" else None
        ok = common.run_model(name, CAT, BOX_BUDGET, build_fn, grip=grip)
        results.append((name, ok))
    return results
