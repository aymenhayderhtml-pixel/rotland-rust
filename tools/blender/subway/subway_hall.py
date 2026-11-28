"""R46a ticket hall pieces: turnstile, ticket booth, bench row, poster board.

Origins bottom centre (common default). Fronts face +Y (Godot -Z). Colliders only where named (turnstile
body, booth counter); everything else is visual.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob, cyl, plank, rod, scatter, add_all  # noqa: E402

FRONT_VIEW = (0.5, 0.9, 0.6)


def build_turnstile(m):
    """Waist-high steel turnstile: pedestal, cap, three arms (one bent), dead card reader, grime."""
    body = block((0.5, 0.4, 1.0), loc=(0.0, 0.0, 0.5), color="metal")
    m.add(body)
    m.add_collider("body", block((0.5, 0.4, 1.0), loc=(0.0, 0.0, 0.5), color="metal"))
    m.add(block((0.56, 0.46, 0.06), loc=(0.0, 0.0, 1.03), color="chrome"))
    m.add(cyl(0.05, 1.09, 1.14, 0.0, 0.0, seg=8, color="chrome"))  # spindle cap
    m.add(block((0.36, 0.04, 0.5), loc=(0.0, 0.22, 0.6), color="rust_dark"))  # front panel dent
    m.add(block((0.1, 0.02, 0.14), loc=(0.14, 0.215, 0.7), color="soot"))  # card reader, dead
    m.add(block((0.07, 0.01, 0.05), loc=(0.14, 0.23, 0.74), color="glass_dark"))
    m.add(cyl(0.04, 0.0, 1.1, 0.0, 0.0, seg=8, color="chrome"))
    for k, ang in enumerate((math.pi / 2, math.pi / 2 + 2.0944, math.pi / 2 - 2.0944)):
        length = 0.5 if k != 1 else 0.22  # arm 1 is broken short
        tip_z = 0.9 if k != 1 else 0.65  # and it droops
        m.add(rod((0.0, 0.0, 0.9), (length * math.cos(ang), length * math.sin(ang), tip_z), 0.04, "chrome"))
    for x, y in ((-0.2, 0.22), (0.2, -0.22)):
        m.add(blob(x, y, 0.1, 0.06, 0.06, 0.04, "grime_green", seed=int(x * 100) + 7))
    m.add(block((0.02, 0.5, 0.02), loc=(0.27, 0.0, 0.58), color="soot"))  # scratch on the side panel


def build_ticket_booth(m):
    """Glass ticket booth 2 m x 1.4 m x 2.4 m: back wall, side walls, glass front, shutter half down,
    counter (collider), open cash tray, papers, cracks, dirt."""
    m.add(block((2.0, 0.08, 2.4), loc=(0.0, -0.66, 1.2), color="bone_white"))  # back wall, faded white
    m.add(block((0.08, 1.4, 2.4), loc=(-0.96, 0.0, 1.2), color="bone_white"))
    m.add(block((0.08, 1.4, 2.4), loc=(0.96, 0.0, 1.2), color="bone_white"))
    m.add(block((2.1, 1.5, 0.08), loc=(0.0, 0.0, 2.44), color="metal"))  # roof
    for x in (-0.96, 0.96):  # corner posts and roof lip
        for y in (-0.7, 0.7):
            m.add(rod((x, y, 0.0), (x, y, 2.4), 0.06, "metal"))
    m.add(block((2.2, 1.6, 0.04), loc=(0.0, 0.0, 2.5), color="rust_dark"))
    for x in (-0.6, -0.3, 0.0, 0.3, 0.6):  # window grille bars
        m.add(rod((x, 0.7, 0.8), (x, 0.7, 2.4), 0.02, "metal"))
    for x in (-0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9):  # rivets along the counter rail
        m.add(blob(x, 0.79, 0.5, 0.02, 0.02, 0.02, "chrome", seed=int(x * 10) + 90))
    m.add(blob(-0.5, -0.64, 1.6, 0.05, 0.02, 0.5, "rust", seed=97))  # rust streak on the back wall
    for x in (-0.94, 0.94):  # front frame posts
        m.add(rod((x, 0.7, 0.05), (x, 0.7, 2.4), 0.07, "metal"))
    m.add(rod((-0.94, 0.7, 2.4), (0.94, 0.7, 2.4), 0.07, "metal"))
    m.add(block((1.8, 0.03, 1.6), loc=(0.0, 0.68, 1.65), color="glass_tint"))  # glass front
    m.add(plank((-0.9, 0.665, 0.5), (0.9, 0.665, 2.2), (0.0, 0.0, 1.0), 0.02, 0.01, "soot"))  # crack
    m.add(block((0.6, 0.012, 0.02), loc=(0.6, 0.68, 1.9), color="soot"))
    m.add(block((2.0, 0.1, 0.1), loc=(0.0, 0.76, 0.5), color="metal"))  # slot rail at the base of the window
    for k in range(5):  # shutter slats, half down
        m.add(block((1.84, 0.03, 0.09), loc=(0.0, 0.74, 1.88 + k * 0.12), color="metal"))
    m.add(block((2.0, 0.15, 0.12), loc=(0.0, 0.76, 2.46), color="rust"))  # roller housing
    base = block((1.8, 0.4, 0.95), loc=(0.0, 0.3, 0.475), color="concrete_stain")
    m.add(base)
    m.add_collider("counter", block((1.8, 0.4, 0.95), loc=(0.0, 0.3, 0.475), color="concrete_stain"))
    m.add(block((1.9, 0.45, 0.05), loc=(0.0, 0.3, 0.975), color="wood_crate"))  # counter top
    m.add(block((0.4, 0.25, 0.04), loc=(0.4, 0.3, 1.02), color="metal"))  # open cash tray
    m.add(block((0.36, 0.2, 0.01), loc=(0.4, 0.3, 1.0), color="soot"))
    m.add(block((0.15, 0.08, 0.01), loc=(0.35, 0.28, 1.07), color="bone_white"))  # bills
    m.add(block((0.12, 0.07, 0.01), loc=(0.42, 0.34, 1.07), color="brass"))  # loose coins
    m.add(block((0.2, 0.15, 0.01), loc=(-0.5, 0.25, 1.01), color="bone_white"))  # papers
    m.add(block((0.18, 0.12, 0.01), loc=(-0.3, 0.45, 1.01), color="bone_white"))
    add_all(m, scatter(91, 6, (-0.9, 0.9), (-0.6, 0.6), 0.05, (0.04, 0.07), ("grime_green", "soot")))


def build_bench_row(m):
    """Three-seat bench row 2.4 m long on a rail: backrest slats, seats of slats, one seat with a broken
    slat, legs, bolts, litter."""
    for z in (0.85, 0.98, 1.11, 1.24):  # backrest slats
        m.add(block((2.4, 0.09, 0.06), loc=(0.0, -0.22, z), color="wood_crate"))
    for x in (-1.15, 0.0, 1.15):  # back uprights
        m.add(block((0.06, 0.08, 0.5), loc=(x, -0.22, 0.8), color="metal"))
    for k, x in enumerate((-0.8, 0.0, 0.8)):  # three seats of three slats
        for y in (-0.12, 0.02, 0.16):
            if k == 1 and y == 0.02:  # the broken slat in the middle seat
                m.add(block((0.75, 0.12, 0.03), loc=(x, y, 0.42), rot=(0.35, 0.0, 0.0), color="wood_crate"))
                continue
            m.add(block((0.75, 0.12, 0.03), loc=(x, y, 0.45), color="wood_crate"))
    for x in (-1.15, -0.4, 0.4, 1.15):  # legs
        m.add(block((0.06, 0.5, 0.45), loc=(x, 0.0, 0.225), color="metal"))
    m.add(rod((-1.2, -0.5, 0.2), (1.2, -0.5, 0.2), 0.05, "rust"))  # rail the bench is bolted to
    for x in (-1.1, -0.4, 0.4, 1.1):
        m.add(blob(x, -0.5, 0.2, 0.03, 0.03, 0.03, "metal", seed=int(x * 10) + 33))
    m.add(block((2.0, 0.6, 0.02), loc=(0.0, 0.0, 0.01), color="grime_green"))  # dirt under the seats
    add_all(m, scatter(17, 5, (-1.0, 1.0), (-0.3, 0.3), 0.46, (0.05, 0.08), ("bone_white", "shirt_red")))


def build_poster_board(m):
    """Notice board 2 m x 1.4 m: two framed posters (faded), one half torn, one pasted over, a torn strip."""
    m.add(block((2.0, 0.08, 1.4), loc=(0.0, 0.0, 0.7), color="wood_crate"))
    m.add(block((0.8, 0.02, 1.0), loc=(-0.45, 0.05, 0.85), color="cloth_olive"))  # poster A
    m.add(block((0.8, 0.02, 0.5), loc=(0.45, 0.05, 1.05), color="brick_red"))  # poster B, top half
    m.add(block((0.42, 0.02, 0.4), loc=(0.36, 0.05, 0.4), color="soot"))  # poster B torn away, board shows
    for x, z, w, h in ((-0.45, 0.35, 0.8, 0.02), (-0.45, 1.35, 0.8, 0.02)):
        m.add(block((w + 0.06, 0.03, h + 0.02), loc=(x, 0.06, z), color="metal"))
    for x in (-0.85, -0.05):
        m.add(block((0.04, 0.03, 1.02), loc=(x, 0.06, 0.85), color="metal"))
    m.add(block((0.5, 0.02, 0.4), loc=(0.5, 0.07, 0.45), rot=(0.0, 0.0, 0.25), color="water_blue"))  # pasted over
    m.add(plank((0.2, 0.06, 1.2), (0.25, 0.06, 0.9), (0.0, 0.0, 1.0), 0.14, 0.01, "bone_white"))  # torn strip
    m.add(block((0.2, 0.02, 0.1), loc=(0.6, 0.06, 1.3), color="bone_white"))
    m.add(cyl(0.03, 0.0, 0.1, -0.9, -0.02, seg=6, color="rust"))  # two wall brackets
    m.add(cyl(0.03, 0.0, 0.1, 0.9, -0.02, seg=6, color="rust"))


def build_all():
    """Builds the turnstile, ticket booth, bench row and poster board; returns (name, ok) pairs."""
    specs = (
        ("subway_turnstile", build_turnstile, 15000, None, FRONT_VIEW),
        ("subway_ticket_booth", build_ticket_booth, 15000, None, FRONT_VIEW),
        ("subway_bench_row", build_bench_row, 15000, None, FRONT_VIEW),
        ("subway_poster_board", build_poster_board, 15000, None, FRONT_VIEW),
    )
    results = []
    for name, build_fn, budget, grip, view in specs:
        ok = common.run_model(name, CAT, budget, build_fn, grip=grip, view=view)
        results.append((name, ok))
    return results
