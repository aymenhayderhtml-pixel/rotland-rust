"""R101 armoured diesel locomotive and passenger carriage (owner reference docs/reference/train.jpg).

Front is +Y. Origin at the bottom centre. Faded red/cream paint, rust, welded plates, sandbags,
a roof lookout, railings, ladders and three-axle bogies.
"""
import math

import common
from train_geom import (
    box, ladder, pipe, plate, railing, rivets, rod, sandbag, sandbag_wall, slab, wheel,
)

BUDGET = 20000


def _bogie(m, y, wide=1.42):
    """One bogie: frame, springs, three axles with wheels, brake shoes."""
    m.add(box((2.5, 3.2, 0.35), (0.0, y, 0.55), "soot"))
    for side in (-1, 1):
        m.add(box((0.18, 3.0, 0.5), (side * wide, y, 0.55), "metal"))
        for axle in (-1.0, 0.0, 1.0):
            m.add(wheel(side * (wide + 0.08), y + axle, 0.42, 0.42))
            m.add(box((0.12, 0.5, 0.25), (side * (wide + 0.02), y + axle, 0.72), "rust_dark"))
        for spring in (-0.8, 0.0, 0.8):
            for z in range(4):
                m.add(box((0.16, 0.22, 0.1), (side * (wide + 0.12), y + spring, 0.9 + z * 0.11), "rust"))
    m.add(box((2.7, 0.25, 0.2), (0.0, y - 1.7, 0.6), "rust_dark"))
    m.add(box((2.7, 0.25, 0.2), (0.0, y + 1.7, 0.6), "rust_dark"))


def _buffers(m, y, z=0.75):
    for side in (-1, 1):
        m.add(box((0.5, 0.28, 0.28), (side * 1.0, y, z), "rust_dark"))
        m.add(box((0.7, 0.16, 0.34), (side * 1.0, y + 0.2, z), "metal"))
    m.add(box((0.22, 0.7, 0.2), (0.0, y + 0.3, z), "soot"))
    m.add(box((0.18, 0.18, 0.18), (0.0, y + 0.68, z), "rust"))


def _side_detail(m, length, z0, side):
    """Welded plates, rivet rows, rust streaks and a walkway rail on one side."""
    y = -length / 2 + 1.2
    i = 0
    while y < length / 2 - 1.0:
        w = 1.1 + (i % 3) * 0.35
        color = ("rust", "red_paint", "rust_dark")[i % 3]
        m.add(plate((0.08, w, 0.75), (side * 1.52, y + w / 2, z0), color))
        for r in rivets(4, (side * 1.58, y + 0.15, z0 - 0.25), (0.0, w / 4, 0.0), 0.05):
            m.add(r)
        for r in rivets(4, (side * 1.58, y + 0.15, z0 + 0.25), (0.0, w / 4, 0.0), 0.05):
            m.add(r)
        y += w + 0.35
        i += 1
    for k in range(10):
        yy = -length / 2 + 0.8 + k * (length - 1.6) / 9
        m.add(box((0.04, 0.16, 0.5 + (k % 3) * 0.2), (side * 1.57, yy, z0 - 0.75), "rust_dark"))
    m.add(rod((side * 1.75, -length / 2, 1.35), (side * 1.75, length / 2, 1.35), 0.06, "metal"))


def _windows(m, xs, y_side, z, welded=()):
    for i, x in enumerate(xs):
        m.add(box((1.0, 0.05, 0.7), (x, y_side, z), "glass_dark"))
        m.add(box((1.12, 0.03, 0.8), (x, y_side - 0.02, z), "soot"))
        m.add(box((0.02, 0.02, 0.7), (x + 0.2, y_side + 0.03, z), "chrome"))
        if i in welded:
            m.add(plate((1.15, 0.06, 0.85), (x, y_side + 0.02, z), "rust"))
            for r in rivets(5, (x - 0.45, y_side + 0.06, z - 0.3), (0.22, 0.0, 0.0), 0.05):
                m.add(r)


def build_locomotive(m):
    L = 14.0
    # frame, skirt and deck
    m.add(box((2.8, L - 0.6, 0.5), (0.0, 0.0, 0.75), "soot"))
    m.add(box((3.0, L - 1.4, 0.22), (0.0, 0.0, 1.05), "rust_dark"))
    m.add(box((2.9, 1.0, 0.28), (0.0, -L / 2 + 0.4, 0.3), "rust_dark"))
    _buffers(m, L / 2 - 0.2)
    _buffers(m, -L / 2 + 0.2)
    _bogie(m, -4.2)
    _bogie(m, 4.2)

    # long engine hood with a cab at the back
    m.add(box((2.55, 8.2, 2.0), (0.0, 1.6, 2.15), "red_paint"))
    m.add(box((2.62, 8.3, 0.18), (0.0, 1.6, 3.2), "rust"))
    for k in range(9):
        y = -2.2 + k * 0.95
        m.add(box((2.64, 0.1, 1.7), (0.0, y, 2.15), "rust_dark"))
        for side in (-1, 1):
            m.add(box((0.05, 0.08, 0.6), (side * 1.33, y + 0.2, 2.5), "soot"))
    m.add(box((2.2, 1.4, 0.35), (0.0, 4.6, 3.35), "rust"))
    m.add(pipe((0.0, 4.6, 3.4), (0.0, 4.6, 4.25), 0.16, "soot", seg=8))
    m.add(pipe((0.0, 4.6, 4.25), (0.0, 4.75, 4.4), 0.22, "rust_dark", seg=8))
    m.add(pipe((0.0, 2.6, 3.25), (0.0, 2.6, 3.8), 0.2, "metal", seg=8))
    m.add(box((0.35, 0.35, 0.18), (0.0, 2.6, 3.9), "brass"))
    m.add(pipe((0.0, 0.4, 3.25), (0.0, 0.4, 3.7), 0.12, "rust", seg=6))
    m.add(rod((0.0, 3.4, 4.35), (0.0, 3.4, 4.8), 0.07, "metal"))
    m.add(box((0.5, 0.3, 0.12), (0.0, 3.4, 4.86), "brass"))

    # cab
    m.add(box((2.85, 3.0, 2.45), (0.0, -4.1, 2.25), "red_paint"))
    m.add(box((3.0, 3.2, 0.18), (0.0, -4.1, 3.55), "rust"))
    m.add(box((3.1, 3.3, 0.1), (0.0, -4.1, 3.66), "soot"))
    for side in (-1, 1):
        _windows(m, (side * 1.45,), -4.0, 2.85, welded=(0,) if side > 0 else ())
        m.add(box((0.05, 1.4, 0.05), (side * 1.47, -4.0, 2.2), "chrome"))
    m.add(box((1.3, 0.06, 0.8), (0.0, -5.6, 2.9), "glass_dark"))
    m.add(box((1.45, 0.04, 0.9), (0.0, -5.63, 2.9), "soot"))

    # roof lookout with sandbags and a rail
    m.add(box((2.4, 2.6, 0.16), (0.0, -4.1, 3.78), "wood_crate"))
    for x in (-0.9, -0.3, 0.3, 0.9):
        m.add(sandbag((x, -5.0, 3.95), color="canvas_khaki"))
        m.add(sandbag((x, -5.0, 4.12), color="cloth_olive"))
    for x in (-1.05, -0.35, 0.35, 1.05):
        m.add(sandbag((x, -4.35, 3.95), color="canvas_khaki"))
    m.add(box((1.1, 0.7, 0.25), (0.0, -3.7, 3.98), "leather"))
    m.add(box((0.05, 0.05, 0.8), (-1.1, -5.25, 4.2), "metal"))
    m.add(box((0.05, 0.05, 0.8), (1.1, -5.25, 4.2), "metal"))
    m.add(rod((-1.1, -5.25, 4.6), (1.1, -5.25, 4.6), 0.05, "metal"))

    # plough / cowcatcher with spikes
    m.add(box((2.8, 0.3, 0.9), (0.0, 6.9, 0.9), "rust_dark"))
    for i in range(5):
        x = -1.1 + i * 0.55
        m.add(box((0.45, 1.4, 0.12), (x, 6.0, 0.55), "metal", rot=(0.45, 0.0, 0.0)))
        m.add(rod((x, 6.7, 0.4), (x, 7.35, 0.1), 0.1, "rust"))
    m.add(rod((-1.35, 6.8, 1.2), (1.35, 6.8, 1.2), 0.1, "metal"))
    m.add(box((0.3, 0.3, 0.3), (0.0, 6.95, 1.3), "brass"))
    m.add(box((0.2, 0.1, 0.2), (0.0, 7.05, 1.3), "white"))

    # side walkways, rails, ladders, pipes
    for side in (-1, 1):
        _side_detail(m, L, 2.0, side)
        m.add(box((0.45, L - 3.0, 0.08), (side * 1.55, 0.0, 1.35), "metal"))
        for rail in railing((side * 1.62, -6.2, 1.4), (side * 1.62, 5.6, 1.4), 7, 0.85):
            m.add(rail)
        for l in ladder((side * 1.3, -1.0, 1.4), 1.8, 5):
            m.add(l)
        m.add(pipe((side * 1.45, 5.4, 1.5), (side * 1.45, -5.6, 1.5), 0.06, "rust"))
        m.add(pipe((side * 1.4, 5.2, 1.7), (side * 1.4, -5.4, 1.7), 0.04, "metal"))
        for k in range(6):
            m.add(box((0.12, 0.12, 0.35), (side * 1.5, 4.6 - k * 1.6, 1.7), "rust_dark"))

    # headlamp and number plate
    m.add(box((0.55, 0.2, 0.45), (0.0, 5.75, 3.1), "soot"))
    m.add(box((0.45, 0.06, 0.35), (0.0, 5.86, 3.1), "white"))
    m.add(box((0.8, 0.06, 0.3), (0.0, 6.55, 1.75), "rust_dark"))
    m.add(box((0.6, 0.04, 0.18), (0.0, 6.59, 1.75), "brass"))

    # dense rivet work, vents, chains and extra plates (detail first)
    for side in (-1, 1):
        for row in range(3):
            z = 1.45 + row * 0.55
            for r in rivets(26, (side * 1.34, -2.4 + row * 0.2, z), (0.0, 0.3, 0.0), 0.045, "rust_dark"):
                m.add(r)
        for r in rivets(12, (side * 1.47, -5.3, 1.5), (0.0, 0.25, 0.0), 0.05, "metal"):
            m.add(r)
        for r in rivets(10, (side * 1.47, -5.3, 3.25), (0.0, 0.3, 0.0), 0.05, "metal"):
            m.add(r)
        for r in rivets(9, (side * 1.47, 1.2, 3.3), (0.0, 0.5, 0.0), 0.05, "rust"):
            m.add(r)
        for k in range(5):
            y = -1.5 + k * 1.35
            m.add(box((0.08, 0.8, 0.5), (side * 1.34, y, 2.6), "soot"))
            for v in range(4):
                m.add(box((0.05, 0.72, 0.045), (side * 1.39, y, 2.44 + v * 0.12), "rust_dark"))
        # hanging chains and a spare coupling
        for k in range(4):
            m.add(rod((side * 1.5, -6.5, 1.2), (side * 1.5, -6.5, 0.7), 0.035, "rust"))
            m.add(rod((side * 1.5, -6.5, 0.7), (side * 1.5, -6.2, 0.45), 0.04, "rust_dark"))
        m.add(box((0.2, 0.5, 0.2), (side * 1.5, 4.8, 0.65), "metal"))
        # cab side plate and bolt ring
        m.add(plate((0.07, 1.3, 1.1), (side * 1.46, -3.2, 2.5), "rust"))
        for r in rivets(6, (side * 1.5, -3.7, 2.1), (0.0, 0.2, 0.0), 0.05, "metal"):
            m.add(r)

    # roof details: walkway planks, ribs, hatches, antenna
    for k in range(14):
        m.add(box((0.5, 0.55, 0.05), (0.0, -2.0 + k * 0.5, 3.28), "wood_crate" if k % 2 else "rust_dark"))
    for k in range(8):
        m.add(box((2.5, 0.08, 0.08), (0.0, -2.5 + k * 1.0, 3.3), "rust"))
    m.add(box((0.7, 0.7, 0.12), (0.55, 0.6, 3.32), "soot"))
    m.add(box((0.5, 0.5, 0.08), (-0.6, -1.2, 3.32), "rust_dark"))
    m.add(rod((0.9, -3.4, 3.3), (0.9, -3.4, 5.2), 0.035, "metal"))
    m.add(rod((0.9, -3.4, 5.2), (1.3, -3.4, 5.2), 0.03, "metal"))
    for k in range(5):
        m.add(box((0.04, 0.04, 0.9), (-1.1 + k * 0.55, -5.3, 4.2), "metal"))

    # nose sandbags and a tow hook
    for x in (-0.9, -0.3, 0.3, 0.9):
        m.add(sandbag((x, 5.9, 1.45), color="canvas_khaki"))
    m.add(box((0.25, 0.5, 0.25), (0.0, 7.0, 0.55), "rust_dark"))
    m.add(rod((0.0, 7.15, 0.55), (0.0, 7.5, 0.4), 0.09, "metal"))

    # mechanical clutter: air tanks, coupling gear, side rods, roof boxes, extra cab bolts
    for side in (-1, 1):
        for k in range(8):
            y = -5.8 + k * 1.5
            m.add(box((0.1, 0.35, 0.25), (side * 1.38, y, 1.2), "soot"))
        for k in range(4):
            m.add(rod((side * 1.42, -5.0 + k * 2.6, 0.75), (side * 1.42, -4.2 + k * 2.6, 0.75), 0.08, "rust"))
        m.add(pipe((side * 1.15, -5.5, 0.55), (side * 1.15, 5.5, 0.55), 0.1, "soot"))
        for r in rivets(18, (side * 1.48, -5.8, 3.5), (0.0, 0.6, 0.0), 0.05, "metal"):
            m.add(r)
        for r in rivets(18, (side * 1.48, -5.8, 0.85), (0.0, 0.6, 0.0), 0.05, "rust_dark"):
            m.add(r)
        for w in (-1.0, 0.0, 1.0):
            m.add(rod((side * 1.5, 4.2 + w, 0.42), (side * 1.5, 4.2 + w + 1.0, 0.42), 0.09, "chrome"))
    for k in range(6):
        m.add(box((0.4, 0.4, 0.35), (0.0, -6.2 + k * 2.2, 3.35), "rust_dark"))
    m.add(box((0.8, 0.8, 0.12), (0.0, -2.9, 3.75), "soot"))
    m.add(box((0.5, 0.5, 0.1), (0.6, -3.4, 3.78), "rust"))
    for side in (-1, 1):
        for r in rivets(26, (side * 1.49, -6.4, 1.05), (0.0, 0.5, 0.0), 0.05, "rust_dark"):
            m.add(r)
        for r in rivets(22, (side * 1.49, -5.5, 3.15), (0.0, 0.5, 0.0), 0.05, "metal"):
            m.add(r)
        for r in rivets(18, (side * 1.49, -4.5, 1.85), (0.0, 0.5, 0.0), 0.045, "rust"):
            m.add(r)
    for r in rivets(20, (-0.95, 6.72, 0.35), (0.1, 0.0, 0.0), 0.06, "metal"):
        m.add(r)
    for r in rivets(20, (-0.95, -7.05, 0.35), (0.1, 0.0, 0.0), 0.06, "metal"):
        m.add(r)


def build_carriage(m):
    L = 15.0
    floor = 1.0
    roof = 3.5
    # underframe, buffers, bogies
    m.add(box((2.8, L - 0.8, 0.45), (0.0, 0.0, 0.7), "soot"))
    m.add(box((2.9, L - 1.2, 0.2), (0.0, 0.0, 0.95), "rust_dark"))
    _buffers(m, L / 2 - 0.3)
    _buffers(m, -L / 2 + 0.3)
    _bogie(m, -4.5)
    _bogie(m, 4.5)

    # body with a cream upper band and faded red lower band
    m.add(box((2.75, L - 1.2, roof - floor, ), (0.0, 0.0, (roof + floor) / 2), "dog_cream"))
    m.add(box((2.8, L - 1.0, 1.1), (0.0, 0.0, 1.75), "red_paint"))
    m.add(box((2.82, L - 1.0, 0.14), (0.0, 0.0, 1.2), "rust"))
    m.add(box((2.82, L - 1.0, 0.14), (0.0, 0.0, 2.3), "rust_dark"))
    # roof: stacked planks with a ridge
    for k in range(6):
        w = 2.9 - k * 0.28
        m.add(box((w, L - 1.0, 0.12), (0.0, 0.0, roof + 0.06 + k * 0.1), "metal" if k % 2 else "rust_dark"))
    for k in range(12):
        m.add(box((2.2, 0.12, 0.1), (0.0, -6.0 + k * 1.1, roof + 0.7), "rust"))
    for k in range(5):
        m.add(box((0.6, 0.8, 0.18), (0.0, -5.0 + k * 2.5, roof + 0.78), "rust_dark"))

    # windows: 7 per side, some welded over
    xs = [-5.4, -3.9, -2.4, -0.9, 0.6, 2.1, 3.6]
    for side in (-1, 1):
        _windows(m, xs, side * 1.43, 2.85, welded=(1, 4) if side > 0 else (3,))
        _side_detail(m, L, 2.6, side)
        for rail in railing((side * 1.5, -7.0, 1.05), (side * 1.5, 7.0, 1.05), 9, 0.8):
            m.add(rail)
        for l in ladder((side * 1.25, 6.2, 1.4), 1.6, 5):
            m.add(l)

    # doors and end platforms
    for end in (-1, 1):
        y = end * (L / 2 - 0.8)
        m.add(box((1.1, 0.08, 2.1), (0.0, y, 2.1), "rust"))
        m.add(box((0.8, 0.04, 0.6), (0.0, y + end * 0.05, 2.75), "glass_dark"))
        m.add(box((1.3, 0.6, 0.1), (0.0, y + end * 0.4, 1.0), "metal"))
        m.add(box((1.1, 0.3, 0.1), (0.0, y + end * 0.55, 0.65), "rust_dark"))
        m.add(box((1.1, 0.3, 0.1), (0.0, y + end * 0.55, 0.35), "rust_dark"))
        for rail in railing((-1.3, y + end * 0.8, 1.05), (1.3, y + end * 0.8, 1.05), 3, 0.95):
            m.add(rail)
        m.add(rod((-1.3, y + end * 0.8, 1.05), (-1.3, y + end * 0.8, 2.0), 0.055, "metal"))
        m.add(rod((1.3, y + end * 0.8, 1.05), (1.3, y + end * 0.8, 2.0), 0.055, "metal"))

    # roof lookout nest at the rear platform
    for sb in sandbag_wall(-1.1, 1.1, -7.2, roof + 0.8, rows=3):
        m.add(sb)
    m.add(box((1.0, 0.6, 0.2), (0.0, -6.6, roof + 0.85), "leather"))
    m.add(rod((-1.15, -7.5, roof + 0.9), (1.15, -7.5, roof + 0.9), 0.05, "metal"))

    # interior seen through the glass: floor, benches, poles
    m.add(box((2.2, L - 2.0, 0.08), (0.0, 0.0, 1.15), "wood_crate"))
    for side in (-1, 1):
        for k in range(6):
            y = -5.0 + k * 2.0
            m.add(box((0.5, 1.2, 0.1), (side * 0.9, y, 1.65), "leather"))
            m.add(box((0.1, 1.2, 0.55), (side * 1.1, y, 1.95), "leather"))
    for k in range(4):
        m.add(rod((0.0, -5.0 + k * 3.2, 1.2), (0.0, -5.0 + k * 3.2, 3.4), 0.04, "chrome"))
    for k in range(8):
        m.add(box((0.06, 0.1, 0.06), (0.0, -5.5 + k * 1.5, 3.35), "glass_dark"))

    # dense detail: rivet rows, underframe tanks and pipes, luggage racks, extra plates
    for side in (-1, 1):
        for row in range(3):
            z = 1.4 + row * 0.55
            for r in rivets(30, (side * 1.4, -6.2 + row * 0.15, z), (0.0, 0.42, 0.0), 0.045, "rust_dark"):
                m.add(r)
        for r in rivets(14, (side * 1.43, -6.4, 3.15), (0.0, 0.45, 0.0), 0.05, "metal"):
            m.add(r)
        for r in rivets(12, (side * 1.43, -6.0, 0.95), (0.0, 0.5, 0.0), 0.05, "metal"):
            m.add(r)
        for k in range(7):
            y = -5.4 + k * 1.8
            m.add(plate((0.07, 0.9, 0.5), (side * 1.41, y, 1.75), ("rust", "rust_dark", "red_paint")[k % 3]))
            m.add(box((0.03, 0.12, 0.3), (side * 1.45, y, 1.25), "soot"))
        for k in range(4):
            m.add(pipe((side * 1.35, -6.6, 0.9), (side * 1.35, 6.6, 0.9), 0.045, "rust"))
        for k in range(3):
            m.add(box((0.18, 1.4, 0.35), (side * 1.2, -1.0 + k * 3.0, 0.55), "rust_dark"))
        # luggage rack inside, seen through the glass
        m.add(box((0.35, L - 3.0, 0.05), (side * 0.9, 0.0, 2.9), "metal"))
        for k in range(8):
            m.add(box((0.08, 0.1, 0.25), (side * 0.9, -5.5 + k * 1.5, 2.75), "rust_dark"))

    # roof detail: vents, hatches, a second sandbag pile
    for k in range(7):
        m.add(box((0.55, 0.7, 0.22), (0.0, -5.4 + k * 1.8, roof + 0.85), "rust_dark"))
        m.add(box((0.4, 0.5, 0.08), (0.0, -5.4 + k * 1.8, roof + 0.98), "soot"))
    m.add(box((0.9, 1.1, 0.16), (0.0, 2.8, roof + 0.82), "wood_crate"))
    for x in (-0.35, 0.0, 0.35):
        m.add(sandbag((x, 2.8, roof + 0.98), color="canvas_khaki"))
    m.add(rod((0.0, 6.8, roof + 0.8), (0.0, 6.8, roof + 1.6), 0.04, "metal"))

    # underframe: battery boxes, air tank, cable runs
    for k in range(4):
        m.add(box((0.7, 1.2, 0.45), ((k % 2 - 0.5) * 1.2, -4.5 + k * 3.0, 0.55), "rust_dark"))
    m.add(pipe((-0.5, -6.8, 0.65), (-0.5, 6.8, 0.65), 0.09, "soot"))
    m.add(pipe((0.5, -6.8, 0.72), (0.5, 6.8, 0.72), 0.06, "rust"))
    for k in range(6):
        m.add(box((0.1, 0.1, 0.35), (-0.8 + (k % 2) * 1.6, -5.5 + k * 2.2, 0.6), "metal"))

    # more bolts, window frames and interior clutter to keep the close-up dense
    for side in (-1, 1):
        for r in rivets(26, (side * 1.45, -6.6, 1.15), (0.0, 0.5, 0.0), 0.05, "rust_dark"):
            m.add(r)
        for r in rivets(20, (side * 1.45, -5.5, 3.3), (0.0, 0.5, 0.0), 0.05, "metal"):
            m.add(r)
        for r in rivets(16, (side * 1.45, -4.0, 2.45), (0.0, 0.5, 0.0), 0.045, "rust"):
            m.add(r)
        for k in range(5):
            m.add(box((0.06, 1.0, 0.06), (side * 1.38, -5.0 + k * 2.4, 1.8), "chrome"))
            m.add(box((0.06, 0.08, 0.7), (side * 1.38, -5.0 + k * 2.4, 2.2), "chrome"))
    for k in range(10):
        m.add(box((0.4, 0.25, 0.08), (0.0, -6.0 + k * 1.25, 1.18), "leather"))
    for k in range(5):
        m.add(box((0.35, 0.25, 0.4), (-0.6 + (k % 2) * 1.2, -5.0 + k * 2.5, 1.4), "rust_dark"))


def build_loco(m):
    build_locomotive(m)


def build_car(m):
    build_carriage(m)
