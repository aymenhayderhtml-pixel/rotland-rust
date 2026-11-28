"""R45-01 wild park props: dry fountain, bandstand, playground, statue, cafe kiosk, pond, path slab.

Blender frame: X = width, Y = depth, Z = up. The kiosk front faces +Y (Godot -Z).
Origins follow the R45-01 table: base centre, except the pond and the path slab (their centre, via GRIP).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import bmesh  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import common  # noqa: E402

PROPS = "props"
X_DIR = (1.0, 0.0, 0.0)
Z_DIR = (0.0, 0.0, 1.0)
Y_DIR = (0.0, 1.0, 0.0)


def place(bm, center, x_dir, y_hint):
    """Turns a bmesh built along its local X/Y/Z so X follows `x_dir`, Y follows `y_hint`, then moves it to `center`."""
    x = Vector(x_dir).normalized()
    hint = Vector(y_hint)
    y = (hint - x * hint.dot(x)).normalized()
    z = x.cross(y)
    rot = Matrix(((x.x, y.x, z.x), (x.y, y.y, z.y), (x.z, y.z, z.z))).to_4x4()
    bmesh.ops.transform(bm, matrix=Matrix.Translation(center) @ rot, verts=list(bm.verts))
    bm.normal_update()
    return bm


def rod(p0, p1, thick, color):
    """Square rod from p0 to p1 (post, rail, chain, rung)."""
    a, b = Vector(p0), Vector(p1)
    d = b - a
    bm = common.make_box((d.length, thick, thick), color=color)
    hint = Z_DIR if abs(d.normalized().z) < 0.9 else X_DIR
    return place(bm, (a + b) / 2, d, hint)


def plank(p0, p1, width_dir, width, thick, color):
    """Flat board from p0 to p1; `width` runs along `width_dir`, `thick` is perpendicular to the board."""
    a, b = Vector(p0), Vector(p1)
    d = b - a
    bm = common.make_box((d.length, width, thick), color=color)
    return place(bm, (a + b) / 2, d, width_dir)


def annulus(r_out, r_in, z0, z1, seg, color):
    """Flat ring with a hole (pond bank): top, outer wall and inner wall. Sits on the ground, no bottom."""
    bm = common.new_bm()

    def pt(radius, i, z):
        a = 2 * math.pi * i / seg
        return (math.cos(a) * radius, math.sin(a) * radius, z)

    for i in range(seg):
        j = (i + 1) % seg
        mid = 2 * math.pi * (i + 0.5) / seg
        radial = (math.cos(mid), math.sin(mid), 0.0)
        common.add_quad(bm, [pt(r_out, i, z1), pt(r_out, j, z1), pt(r_in, j, z1), pt(r_in, i, z1)],
                        (0.0, 0.0, 1.0), color)
        common.add_quad(bm, [pt(r_out, i, z0), pt(r_out, j, z0), pt(r_out, j, z1), pt(r_out, i, z1)],
                        radial, color)
        common.add_quad(bm, [pt(r_in, i, z0), pt(r_in, j, z0), pt(r_in, j, z1), pt(r_in, i, z1)],
                        tuple(-c for c in radial), color)
    return bm


def build_fountain(m):
    """Tiered stone fountain (1.2 m): stepped base, chipped basin rim, dry column with two bowls,
    dead leaves, moss, a cracked plaque and ivy."""
    m.add(common.make_frustum(1.5, 1.5, 0.0, 0.15, segments=12, color="rock_dark"))      # base step
    m.add(common.make_frustum(1.4, 1.3, 0.15, 0.5, segments=12, color="rock_mid"))       # basin wall (solid core)
    m.add(annulus(1.6, 1.2, 0.5, 0.7, 12, "rock_light"))                                # hollow rim: sunken basin
    m.add(common.make_frustum(1.2, 1.2, 0.5, 0.52, segments=12, color="dirt"))           # dry basin floor
    for k in range(12):  # carved ribs on the basin wall
        ang = 2 * math.pi * k / 12
        bm = common.make_box((0.08, 0.05, 0.3), color="rock_light")
        common.transform(bm, rot=(0.0, 0.0, ang), loc=(1.42 * math.cos(ang), 1.42 * math.sin(ang), 0.33))
        m.add(bm)
    for k in range(8):  # chipped rim: loose chunks sitting on the lip, some missing
        if k % 3 == 0:
            continue
        ang = k * math.pi / 4 + 0.2
        bm = common.make_box((0.22, 0.14, 0.03), color="rock_dark")
        common.transform(bm, rot=(0.0, 0.0, ang), loc=(1.5 * math.cos(ang), 1.5 * math.sin(ang), 0.72))
        m.add(bm)
    m.add(common.make_box((0.36, 0.04, 0.22), loc=(0.0, -1.38, 0.32), color="brass"))    # cracked plaque
    m.add(common.make_box((0.22, 0.02, 0.01), loc=(-0.05, -1.42, 0.36), color="bark_dark"))
    m.add(common.make_box((0.01, 0.02, 0.16), loc=(0.07, -1.42, 0.3), color="bark_dark"))
    m.add(common.make_frustum(0.16, 0.11, 0.5, 0.98, segments=8, color="rock_light"))     # centre column
    m.add(common.make_frustum(0.22, 0.42, 0.98, 1.06, segments=10, color="rock_mid"))     # first bowl
    m.add(common.make_frustum(0.08, 0.08, 1.06, 1.12, segments=8, color="rock_light"))    # neck
    m.add(common.make_frustum(0.14, 0.26, 1.12, 1.2, segments=10, color="rock_mid"))      # top bowl
    m.add(common.make_box((0.16, 0.12, 0.08), loc=(0.3, 0.1, 1.06), color="rock_dark"))  # chipped bowl lip
    for ang in (0.5, 2.2, 3.9, 5.4):  # ivy strands hanging over the rim
        x, y = 1.56 * math.cos(ang), 1.56 * math.sin(ang)
        m.add(rod((x, y, 0.7), (x * 0.94, y * 0.94, 0.2), 0.03, "leaf_mid"))
        for t in (0.3, 0.55, 0.8):
            f = 1.0 - 0.06 * t
            m.add(common.make_frustum(0.05, 0.05, 0.0, 0.03, segments=5, center=(x * f, y * f),
                                      color="leaf_light"))
    for x, y, color in ((0.3, -0.5, "leaf_orange"), (-0.7, 0.4, "leaf_dark"), (0.2, 0.8, "leaf_red"),
                        (-0.3, -0.9, "leaf_orange"), (0.9, -0.1, "bark_light"), (-0.5, -0.2, "leaf_red")):
        m.add(common.make_icosphere(subdiv=1, radius=(0.1, 0.08, 0.02), loc=(x, y, 0.53), color=color))
    for ang in (0.9, 2.6, 4.4, 5.9):  # moss at the base of the basin wall
        m.add(common.make_icosphere(subdiv=1, radius=(0.12, 0.1, 0.05),
                                    loc=(1.4 * math.cos(ang), 1.4 * math.sin(ang), 0.16), color="leaf_dark"))
    m.add_collider("basin", common.make_frustum(1.4, 1.3, 0.15, 0.5, segments=12, color="rock_mid"))


def build_bandstand(m):
    """Octagonal rusty bandstand: 8 posts, rail with two gaps, domed roof, finial. The floor stays open."""
    radius = 2.4
    angles = [math.pi / 8 + k * math.pi / 4 for k in range(8)]
    pts = [(radius * math.cos(a), radius * math.sin(a)) for a in angles]
    m.add(common.make_frustum(2.6, 2.6, 0.5, 0.62, segments=8, rot_z=math.pi / 8, color="wood_crate"))
    for x, y, color in ((0.6, -0.4, "leaf_orange"), (-0.9, 0.5, "leaf_dark"), (0.2, 1.0, "leaf_red"),
                        (-0.4, -1.1, "leaf_dark"), (1.2, 0.7, "leaf_orange")):  # fallen leaves on the floor
        m.add(common.make_icosphere(subdiv=1, radius=(0.16, 0.12, 0.03), loc=(x, y, 0.62), color=color))
    for k, (x, y) in enumerate(pts):
        m.add(common.make_box((0.14, 0.14, 3.0), loc=(x, y, 2.12), color="rust"))
        m.add_collider(f"post{k}", common.make_box((0.14, 0.14, 3.0), loc=(x, y, 2.12), color="rust"))
    for k in range(8):
        if k in (3, 7):  # two gaps in the rail
            continue
        a, b = pts[k], pts[(k + 1) % 8]
        m.add(rod((a[0], a[1], 1.1), (b[0], b[1], 1.1), 0.05, "metal"))
    m.add(common.make_frustum(3.0, 0.3, 3.62, 4.1, segments=8, rot_z=math.pi / 8, color="rust"))
    m.add(common.make_frustum(3.05, 3.0, 3.5, 3.62, segments=8, rot_z=math.pi / 8, color="rust"))
    m.add(rod((0.0, 0.0, 4.1), (0.0, 0.0, 4.36), 0.06, "metal"))
    m.add(common.make_icosphere(subdiv=1, radius=(0.07, 0.07, 0.07), loc=(0.0, 0.0, 4.42), color="metal"))
    m.add_collider("roof", common.make_frustum(3.0, 0.3, 3.62, 4.1, segments=8, rot_z=math.pi / 8, color="rust"))


def build_playground(m):
    """Slide with a ladder and a platform, a swing frame with two seats, a rusty climbing bar."""
    # Deck, four posts, ladder at the -X end
    m.add(common.make_box((0.9, 1.0, 0.1), loc=(-2.4, 0.0, 2.4), color="wood_crate"))
    for x in (-2.85, -1.95):
        for y in (-0.4, 0.4):
            m.add(rod((x, y, 0.0), (x, y, 2.35), 0.08, "metal"))
    for y in (-0.35, 0.35):
        m.add(rod((-3.0, y, 0.0), (-3.0, y, 2.4), 0.07, "metal"))
    for z in (0.3, 0.7, 1.1, 1.5, 1.9, 2.25):
        m.add(rod((-3.0, -0.35, z), (-3.0, 0.35, z), 0.05, "rust"))
    m.add_collider("platform", common.make_box((0.9, 1.0, 0.1), loc=(-2.4, 0.0, 2.4), color="wood_crate"))
    # Slide from the deck to the ground, with two side rails
    m.add(plank((-1.9, 0.0, 2.3), (-0.5, 0.0, 0.25), Y_DIR, 0.6, 0.06, "red_paint"))
    for y in (-0.33, 0.33):
        m.add(rod((-1.9, y, 2.42), (-0.5, y, 0.36), 0.04, "metal"))
    m.add_collider("slide", plank((-1.9, 0.0, 2.3), (-0.5, 0.0, 0.25), Y_DIR, 0.6, 0.06, "red_paint"))
    # Swing frame: top bar, A-legs in the Y-Z plane, two chains and two seats
    m.add(rod((1.1, 0.0, 2.6), (2.9, 0.0, 2.6), 0.07, "metal"))
    for x in (1.2, 2.8):
        m.add(rod((x, -0.8, 0.0), (x, 0.0, 2.6), 0.07, "metal"))
        m.add(rod((x, 0.8, 0.0), (x, 0.0, 2.6), 0.07, "metal"))
    for x in (1.7, 2.3):
        m.add(rod((x, 0.0, 2.6), (x, 0.0, 1.25), 0.02, "metal"))
        m.add(common.make_box((0.45, 0.25, 0.05), loc=(x, 0.0, 1.2), color="shoe_dark"))
    # Rusty climbing bar
    m.add(rod((-0.4, 0.0, 0.0), (-0.4, 0.0, 1.6), 0.08, "rust"))
    m.add(rod((0.6, 0.0, 0.0), (0.6, 0.0, 1.6), 0.08, "rust"))
    m.add(rod((-0.4, 0.0, 1.6), (0.6, 0.0, 1.6), 0.06, "rust"))


def build_statue(m):
    """Standing bronze-green figure (2.8 m): coat, raised arm, verdigris streaks, bird droppings,
    a stepped plinth with a plaque and ivy."""
    m.add(common.make_box((1.2, 1.2, 0.15), loc=(0.0, 0.0, 0.075), color="rock_dark"))    # plinth step 1
    m.add(common.make_box((1.1, 1.1, 0.15), loc=(0.0, 0.0, 0.225), color="rock_mid"))     # plinth step 2
    m.add(common.make_box((0.95, 0.95, 0.5), loc=(0.0, 0.0, 0.55), color="rock_light"))   # plinth
    m.add(common.make_box((1.05, 1.05, 0.1), loc=(0.0, 0.0, 0.85), color="rock_mid"))     # cap
    m.add(common.make_box((0.5, 0.03, 0.26), loc=(0.0, -0.49, 0.55), color="brass"))      # plaque
    m.add(common.make_box((0.02, 0.02, 0.2), loc=(-0.08, -0.51, 0.55), color="bark_dark"))
    for x in (-0.2, 0.15):  # verdigris streaks on the plinth
        m.add(common.make_box((0.03, 0.02, 0.45), loc=(x, -0.48, 0.5), color="water_blue"))
    m.add(common.make_frustum(0.3, 0.22, 0.9, 2.05, segments=10, color="pine_mid"))       # long coat
    m.add(common.make_frustum(0.22, 0.25, 2.05, 2.45, segments=10, color="pine_mid"))     # chest
    m.add(common.make_box((0.52, 0.26, 0.14), loc=(0.0, 0.0, 2.4), color="pine_mid"))     # shoulders
    m.add(common.make_frustum(0.07, 0.08, 2.45, 2.56, segments=8, color="pine_mid"))      # neck
    m.add(common.make_icosphere(subdiv=2, radius=(0.13, 0.13, 0.15), loc=(0.0, 0.0, 2.64), color="pine_mid"))
    m.add(common.make_frustum(0.15, 0.1, 2.72, 2.79, segments=8, color="pine_dark"))      # cap on the head
    for k in range(6):  # coat folds
        ang = k * math.pi / 3 + 0.3
        bm = common.make_box((0.04, 0.03, 0.75), color="pine_dark")
        common.transform(bm, rot=(0.0, 0.0, ang), loc=(0.27 * math.cos(ang), 0.27 * math.sin(ang), 1.5))
        m.add(bm)
    for ang in (0.9, 2.2, 4.0):  # verdigris streaks down the coat
        bm = common.make_box((0.03, 0.02, 0.6), color="water_blue")
        common.transform(bm, rot=(0.0, 0.0, ang), loc=(0.29 * math.cos(ang), 0.29 * math.sin(ang), 1.45))
        m.add(bm)
    m.add(common.make_box((0.03, 0.02, 0.3), loc=(0.1, -0.12, 2.5), color="water_blue"))  # head streak
    m.add(rod((-0.22, 0.0, 2.36), (-0.26, 0.0, 1.85), 0.1, "pine_mid"))                  # left arm
    m.add(common.make_icosphere(subdiv=1, radius=(0.05, 0.05, 0.05), loc=(-0.27, 0.0, 1.8), color="pine_mid"))
    m.add(rod((0.22, 0.0, 2.36), (0.38, 0.0, 2.66), 0.1, "pine_mid"))                    # raised arm
    m.add(common.make_icosphere(subdiv=1, radius=(0.05, 0.05, 0.05), loc=(0.42, 0.0, 2.7), color="pine_mid"))
    for x, y, z in ((0.15, -0.12, 2.5), (-0.2, 0.1, 2.5), (0.3, 0.2, 0.93)):  # bird droppings
        m.add(common.make_icosphere(subdiv=1, radius=(0.03, 0.03, 0.02), loc=(x, y, z), color="white"))
    for x, y in ((0.47, -0.47), (-0.47, 0.47)):  # ivy strands down the plinth corners
        m.add(rod((x, y, 0.88), (x, y, 0.35), 0.025, "leaf_mid"))
        for z in (0.45, 0.6, 0.75):
            m.add(common.make_icosphere(subdiv=1, radius=(0.05, 0.05, 0.04), loc=(x, y, z), color="leaf_dark"))
    m.add(common.make_icosphere(subdiv=1, radius=(0.12, 0.1, 0.03), loc=(0.3, -0.2, 0.93), color="leaf_dark"))
    m.add_collider("plinth", common.make_box((1.1, 1.1, 0.9), loc=(0.0, 0.0, 0.45), color="rock_light"))


def build_kiosk(m):
    """Park kiosk: rusty box with an open serving hatch, striped awning, dead menu board, bench in front (+Y)."""
    m.add(common.make_box((3.0, 1.8, 0.15), loc=(0.0, -0.3, 0.075), color="concrete_grey"))
    m.add(common.make_box((2.9, 0.12, 2.3), loc=(0.0, -1.14, 1.3), color="rust"))
    m.add(common.make_box((0.12, 1.8, 2.3), loc=(-1.44, -0.3, 1.3), color="rust"))
    m.add(common.make_box((0.12, 1.8, 2.3), loc=(1.44, -0.3, 1.3), color="rust"))
    m.add(common.make_box((3.0, 2.0, 0.15), loc=(0.0, -0.2, 2.525), color="rust_dark"))
    m.add(common.make_box((2.6, 0.5, 0.1), loc=(0.0, 0.35, 1.05), color="wood_crate"))
    m.add(common.make_box((2.6, 0.08, 0.85), loc=(0.0, 0.6, 0.575), color="rust"))
    for x in (-1.44, 1.44):
        m.add(common.make_box((0.1, 0.1, 2.3), loc=(x, 0.6, 1.3), color="metal"))
    m.add(common.make_box((2.6, 0.12, 0.1), loc=(0.0, 0.6, 1.95), color="metal"))  # rolled-up shutter
    m.add(common.make_box((0.06, 0.9, 0.7), loc=(-1.52, -0.5, 1.6), color="pine_dark"))  # dead menu board
    for i in range(10):  # awning stripes, alternating red and white
        x = -1.5 + 0.15 + i * 0.3
        color = "red_paint" if i % 2 == 0 else "white"
        m.add(plank((x, 0.8, 2.45), (x, 1.25, 2.05), X_DIR, 0.28, 0.05, color))
    m.add(common.make_box((1.8, 0.4, 0.07), loc=(0.0, 0.95, 0.45), color="wood_crate"))
    for x in (-0.8, 0.8):
        m.add(common.make_box((0.08, 0.36, 0.45), loc=(x, 0.95, 0.225), color="metal"))
    m.add_collider("back", common.make_box((2.9, 0.12, 2.3), loc=(0.0, -1.14, 1.3), color="rust"))
    m.add_collider("wall_l", common.make_box((0.12, 1.8, 2.3), loc=(-1.44, -0.3, 1.3), color="rust"))
    m.add_collider("wall_r", common.make_box((0.12, 1.8, 2.3), loc=(1.44, -0.3, 1.3), color="rust"))
    m.add_collider("counter", common.make_box((2.6, 0.5, 0.1), loc=(0.0, 0.35, 1.05), color="wood_crate"))


def build_pond(m):
    """Flat dark water in a mud bank, a few lily pads. Origin at the centre (0.05 m up)."""
    m.add(annulus(5.0, 4.6, 0.0, 0.1, 24, "dirt"))
    m.add(common.make_frustum(4.5, 4.5, 0.03, 0.09, segments=24, color="pine_dark"))
    for x, y in ((1.5, -1.0), (-2.0, 0.8), (0.6, 2.4)):
        m.add(common.make_frustum(0.35, 0.35, 0.09, 0.1, segments=8, center=(x, y), color="leaf_dark"))


def build_path_slab(m):
    """Cracked paving slab (2.0 x 1.2 m, 5 cm): split in two with grass in the crack, moss on the edges,
    a broken corner and fallen leaves. Origin at its centre."""
    m.add(common.make_box((1.1, 1.2, 0.05), loc=(-0.45, 0.0, 0.025), color="rock_light"))  # slab A
    m.add(common.make_box((0.87, 1.2, 0.05), loc=(0.565, 0.0, 0.025), color="rock_mid"))   # slab B
    m.add(common.make_box((0.02, 0.9, 0.02), loc=(-0.5, 0.0, 0.06), color="rock_dark"))    # surface crack
    for y in (-0.5, -0.2, 0.1, 0.4, 0.55):  # grass growing in the gap
        m.add(common.make_icosphere(subdiv=1, radius=(0.05, 0.05, 0.04), loc=(0.115, y, 0.05), color="leaf_mid"))
    for x in (-0.8, -0.2, 0.5):  # moss on the long edges
        m.add(common.make_icosphere(subdiv=1, radius=(0.12, 0.07, 0.035), loc=(x, 0.62, 0.05), color="leaf_dark"))
    m.add(common.make_icosphere(subdiv=1, radius=(0.1, 0.07, 0.035), loc=(0.7, -0.62, 0.05), color="leaf_dark"))
    for x, y, color in ((-0.7, -0.3, "leaf_orange"), (-0.3, 0.3, "leaf_red"), (0.3, -0.25, "leaf_orange"),
                        (0.8, 0.2, "leaf_dark"), (-0.1, -0.5, "bark_light")):  # fallen leaves
        m.add(common.make_icosphere(subdiv=1, radius=(0.06, 0.05, 0.015), loc=(x, y, 0.052), color=color))
    for k in range(3):  # broken corner: loose rubble at the edge
        bm = common.make_box((0.14, 0.12, 0.04), color="rock_dark")
        common.transform(bm, rot=(0.0, 0.0, 0.4 * k), loc=(0.9 - 0.04 * k, 0.5 - 0.06 * k, 0.07))
        m.add(bm)


SPECS = (
    ("park_fountain_dry", build_fountain, 1500, None, None),
    ("park_bandstand", build_bandstand, 1500, None, None),
    ("park_playground", build_playground, 1500, None, None),
    ("park_statue", build_statue, 1500, None, None),
    ("park_cafe_kiosk", build_kiosk, 1500, None, (0.5, 0.9, 0.6)),
    ("park_pond", build_pond, 1500, (0.0, 0.0, 0.05), None),
    ("park_path_slab", build_path_slab, 1500, (0.0, 0.0, 0.025), None),
)


def build_all():
    """Builds every park model; returns (name, ok) pairs."""
    results = []
    for name, build_fn, budget, grip, view in SPECS:
        ok = common.run_model(name, PROPS, budget, build_fn, grip=grip, view=view)
        results.append((name, ok))
    return results
