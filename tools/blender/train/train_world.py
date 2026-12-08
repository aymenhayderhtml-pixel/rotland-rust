"""R101 track pieces and station buildings: rails + sleepers, platform, shelter, sign, wreck.

Track forward is +Y, origin at the bottom centre (rail top ~0.25 m over the sleepers).
"""
import math

import common
from train_geom import box, ladder, pipe, plate, railing, rivets, rod, sandbag, slab, wheel

BUDGET_TRACK = 3000
BUDGET_PLATFORM = 5000
BUDGET_SHELTER = 3000
BUDGET_SIGN = 1200
BUDGET_WRECK = 6000


def build_track(m):
    """One 8 m piece: two rails (foot, web, head), sleepers, spikes, ballast stones."""
    length = 8.0
    for side in (-1, 1):
        x = side * 0.72
        m.add(box((0.42, length, 0.08), (x, 0.0, 0.12), "rust_dark"))
        m.add(box((0.12, length, 0.14), (x, 0.0, 0.23), "metal"))
        m.add(box((0.2, length, 0.06), (x, 0.0, 0.32), "chrome"))
    n = 14
    for i in range(n):
        y = -length / 2 + 0.3 + i * (length - 0.6) / (n - 1)
        m.add(box((2.5, 0.24, 0.16), (0.0, y, 0.06), "wood_crate"))
        for side in (-1, 1):
            for dx in (-0.08, 0.08):
                m.add(box((0.07, 0.07, 0.1), (side * 0.72 + dx, y, 0.16), "rust_dark"))
    for k in range(36):
        ang = k * 2.4
        x = math.sin(ang) * 1.3
        y = math.cos(ang * 0.7) * 3.7
        m.add(common.make_icosphere(subdiv=0, jitter=0.3, seed=k, radius=(0.12, 0.16, 0.08),
                                    loc=(x, y, 0.02), color="rock_dark"))


def build_platform(m):
    """14 m platform with a stone edge, plank top, support wall, steps, lamps, bench and rail."""
    length = 14.0
    m.add(box((5.0, length, 0.6), (0.0, 0.0, 0.3), "concrete_grey"))
    m.add(box((0.35, length, 0.72), (-2.4, 0.0, 0.36), "limestone_dark"))
    m.add(box((0.2, length, 0.9), (-2.55, 0.0, 0.45), "rust_dark"))
    for i in range(24):
        y = -length / 2 + 0.3 + i * (length - 0.6) / 23
        m.add(box((4.4, 0.5, 0.05), (0.15, y, 0.62), "wood_crate" if i % 3 else "rust"))
    for i in range(8):
        y = -length / 2 + 1.0 + i * 1.7
        m.add(box((0.2, 0.2, 0.5), (2.1, y, 0.35), "concrete_stain"))
        m.add(rod((2.2, y, 0.7), (2.2, y, 1.5), 0.07, "metal"))
        m.add(box((0.3, 0.25, 0.22), (2.2, y, 1.55), "soot"))
        m.add(box((0.24, 0.2, 0.16), (2.2, y, 1.55), "white"))
    # steps at both ends
    for end in (-1, 1):
        for k in range(3):
            m.add(box((3.0, 0.5, 0.2), (0.0, end * (length / 2 + 0.25 + k * 0.45), 0.5 - k * 0.2), "concrete_stain"))
    # bench and rail along the back
    m.add(box((0.6, 3.0, 0.12), (1.5, -2.0, 0.95), "wood_crate"))
    m.add(box((0.12, 3.0, 0.5), (1.75, -2.0, 1.2), "wood_crate"))
    for y in (-3.4, -0.6):
        m.add(box((0.12, 0.12, 0.35), (1.5, y, 0.78), "metal"))
    for rail in railing((1.95, -6.5, 0.62), (1.95, 6.5, 0.62), 8, 0.85):
        m.add(rail)
    # a luggage cart and crates
    m.add(box((1.0, 1.8, 0.5), (-1.4, 3.8, 0.9), "rust"))
    for w in (-0.6, 0.6):
        m.add(wheel(-1.4 + 0.55, 3.8 + w, 0.95, 0.18, width=0.1, color="tire_black", seg=8))
    m.add(box((0.7, 0.7, 0.6), (-1.2, -5.2, 0.92), "wood_crate"))
    m.add(box((0.55, 0.55, 0.45), (-1.25, -4.5, 0.85), "rust"))
    # edge bolts, plank seams and platform clutter
    for i in range(20):
        y = -length / 2 + 0.4 + i * (length - 0.8) / 19
        m.add(box((0.08, 0.08, 0.08), (-2.5, y, 0.78), "metal"))
        m.add(box((0.06, 0.5, 0.02), (0.15, y + 0.25, 0.66), "soot"))
    for i in range(6):
        m.add(box((0.5, 0.5, 0.1), (0.6, -5.0 + i * 2.0, 0.7), "rust_dark" if i % 2 else "metal"))
    m.add(box((0.8, 1.2, 0.5), (0.8, 5.2, 0.9), "wood_crate"))
    m.add(box((0.6, 0.6, 0.4), (0.9, 4.4, 0.85), "rust"))
    m.add(box((0.15, 0.15, 1.2), (-2.0, -6.0, 0.6), "metal"))
    m.add(box((0.25, 0.25, 0.25), (-2.0, -6.0, 1.25), "soot"))
    m.add(box((0.2, 0.2, 0.2), (-2.0, -6.0, 1.25), "white"))


def build_shelter(m):
    """Open timber shelter: four posts, a pitched canopy, a bench and a lamp."""
    for x in (-1.6, 1.6):
        for y in (-2.0, 2.0):
            m.add(box((0.18, 0.18, 2.5), (x, y, 1.25), "wood_crate"))
    for k in range(7):
        y = -2.2 + k * 0.73
        m.add(box((3.8, 0.62, 0.1), (0.0, y, 2.55 + (k % 2) * 0.04), "rust_dark" if k % 2 else "metal"))
    m.add(box((4.0, 0.14, 0.16), (0.0, -2.3, 2.5), "rust"))
    m.add(box((4.0, 0.14, 0.16), (0.0, 2.3, 2.5), "rust"))
    for x in (-1.85, 1.85):
        m.add(box((0.14, 4.7, 0.14), (x, 0.0, 2.5), "wood_crate"))
    m.add(box((3.2, 0.7, 0.12), (0.0, 1.5, 0.95), "wood_crate"))
    m.add(box((3.2, 0.12, 0.55), (0.0, 1.9, 1.2), "wood_crate"))
    for x in (-1.3, 1.3):
        m.add(box((0.12, 0.12, 0.35), (x, 1.5, 0.78), "metal"))
    m.add(rod((0.0, -1.8, 2.4), (0.0, -1.8, 2.1), 0.04, "metal"))
    m.add(box((0.22, 0.22, 0.25), (0.0, -1.8, 2.0), "soot"))
    m.add(box((0.16, 0.16, 0.16), (0.0, -1.8, 2.0), "white"))
    for x in (-1.0, 0.0, 1.0):
        m.add(sandbag((x, 2.0, 0.72), color="canvas_khaki"))
    # braces, bolts and a back wall of planks
    for x in (-1.6, 1.6):
        for y in (-2.0, 2.0):
            m.add(rod((x, y, 1.8), (x * 0.4, y, 2.5), 0.07, "wood_crate"))
            for z in (0.4, 1.2, 2.0):
                m.add(box((0.06, 0.06, 0.06), (x, y, z), "metal"))
    for k in range(8):
        m.add(box((3.4, 0.3, 0.07), (0.0, 2.15, 0.35 + k * 0.24), "wood_crate" if k % 2 else "rust_dark"))
    m.add(box((3.6, 0.12, 0.12), (0.0, 2.15, 2.3), "rust"))
    for k in range(5):
        m.add(box((0.5, 0.5, 0.08), (0.0, -1.5 + k * 0.8, 2.45), "rust_dark"))


def build_sign(m):
    """Station sign: two posts, a board and raised letter bars (no text textures)."""
    for x in (-0.7, 0.7):
        m.add(box((0.12, 0.12, 2.4), (x, 0.0, 1.2), "rust_dark"))
    m.add(box((2.2, 0.1, 0.7), (0.0, 0.0, 2.25), "wood_crate"))
    m.add(box((2.3, 0.06, 0.8), (0.0, -0.06, 2.25), "rust"))
    for i, w in enumerate((0.18, 0.12, 0.22, 0.12, 0.16)):
        m.add(box((w, 0.04, 0.34), (-0.75 + i * 0.36, -0.12, 2.25), "white"))
    m.add(box((0.9, 0.05, 0.2), (0.0, -0.12, 1.9), "white"))
    m.add(rod((-0.7, 0.08, 1.9), (-0.7, 0.08, 2.4), 0.05, "metal"))
    m.add(rod((0.7, 0.08, 1.9), (0.7, 0.08, 2.4), 0.05, "metal"))
    for i in range(8):
        m.add(box((0.05, 0.05, 0.05), (-0.95 + i * 0.27, 0.06, 2.02), "metal"))
    m.add(box((1.9, 0.05, 0.06), (0.0, 0.06, 1.95), "rust"))


def build_wreck(m):
    """A derailed, burnt carriage end lying across the track: broken body, wheels, debris."""
    m.add(box((2.6, 7.0, 2.2), (0.0, 0.0, 1.1), "rust_dark", rot=(0.0, 0.0, 0.18)))
    m.add(box((2.7, 6.8, 0.5), (0.0, 0.0, 2.0), "soot", rot=(0.0, 0.0, 0.18)))
    m.add(box((2.4, 6.6, 0.2), (0.0, 0.0, 0.35), "soot"))
    for k in range(10):
        y = -3.0 + k * 0.65
        m.add(plate((0.09, 0.5, 0.9), (1.32, y, 1.4), ("rust", "soot", "red_paint")[k % 3]))
    for k in range(6):
        m.add(box((0.05, 0.2, 1.4), (-1.32, -2.5 + k * 1.0, 1.3), "soot"))
    for x in (-1.0, 1.0):
        for y in (-2.2, 0.0, 2.2):
            m.add(wheel(x, y, 0.4, 0.4, color="tire_black", seg=8))
    m.add(box((2.0, 0.4, 0.4), (0.0, 3.6, 0.6), "rust"))
    m.add(box((0.4, 1.2, 0.3), (0.0, 4.2, 0.35), "metal"))
    for k in range(14):
        m.add(common.make_icosphere(subdiv=1, jitter=0.3, seed=k, radius=(0.3, 0.25, 0.2),
                                    loc=(-2.0 + (k * 0.37) % 4.0, -3.5 + (k * 0.71) % 7.0, 0.2),
                                    color=("rust", "soot", "rock_dark")[k % 3]))
    for k in range(5):
        m.add(rod((-1.3, -3.0 + k * 1.4, 1.8), (1.3, -2.4 + k * 1.4, 2.3), 0.06, "rust"))
