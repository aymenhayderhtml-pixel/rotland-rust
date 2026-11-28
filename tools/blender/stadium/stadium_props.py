"""R45-01 stadium props: stand section, floodlight mast, entrance gate, pitch, goal frame.

Blender frame: X = width, Y = depth, Z = up. Fronts: the stand and gate face +Y (Godot -Z, the pitch side);
the goal opens toward -Y (Godot +Z). Every origin is the base centre, except the pitch (its centre).
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "park"))

import bmesh  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import common  # noqa: E402
import park_props  # noqa: E402

PROPS = "props"
rod = park_props.rod


def stand_tiers(m):
    """Six concrete steps, back high, front low, each with a row of plastic seats."""
    colors = ("red_paint", "water_blue", "brass", "white")
    for k in range(6):
        y0 = -3.4 + 1.2 * k
        top = 1.2 + (5 - k) * 1.2
        m.add(common.make_box((20.0, 1.2, top), loc=(0.0, y0 + 0.6, top / 2), color="concrete_grey"))
        m.add_collider(f"tier{k}", common.make_box((20.0, 1.2, top), loc=(0.0, y0 + 0.6, top / 2),
                                                   color="concrete_grey"))
        for i in range(-9, 10):
            if (i * 7 + k * 3) % 5 == 0:  # a few seats were ripped out
                continue
            color = colors[(i + k) % len(colors)]
            m.add(common.make_box((0.62, 0.5, 0.3), loc=(float(i), y0 + 0.6, top + 0.15), color=color))


def build_stand(m):
    """Curved stand section: tiers, back wall with broken windows, roof edge, side piers, front lip."""
    m.add(common.make_box((20.0, 0.6, 8.95), loc=(0.0, -3.7, 4.475), color="concrete_grey"))
    m.add_collider("back", common.make_box((20.0, 0.6, 8.95), loc=(0.0, -3.7, 4.475), color="concrete_grey"))
    stand_tiers(m)
    for row, z in enumerate((4.0, 6.2)):
        for i in range(5):
            x = -6.8 + i * 3.4
            if (i + row) % 3 == 0:  # a broken window: only the bars are left
                for bx in (-0.5, 0.0, 0.5):
                    m.add(common.make_box((0.05, 0.04, 1.4), loc=(x + bx, -4.02, z), color="metal"))
            else:
                m.add(common.make_box((1.5, 0.04, 1.4), loc=(x, -4.02, z), color="gun_black"))
    m.add(common.make_box((2.0, 0.03, 2.2), loc=(-3.0, -4.02, 1.5), color="soot"))
    m.add(common.make_box((1.5, 0.03, 1.0), loc=(5.0, -4.02, 1.2), color="grime_green"))
    for x in (-9.6, 9.6):
        m.add(common.make_box((0.7, 7.8, 8.85), loc=(x * 0.99, 0.0, 4.475), color="concrete_stain"))
    m.add(common.make_box((20.0, 3.6, 0.35), loc=(0.0, -2.1, 8.85), color="rock_dark"))
    m.add(common.make_box((20.0, 0.2, 0.9), loc=(0.0, 3.9, 0.45), color="concrete_stain"))


def build_floodlight(m):
    """Lattice mast with cross braces, a catwalk and a lamp head with two grey lamps."""
    feet = ((-0.9, -0.9), (0.9, -0.9), (0.9, 0.9), (-0.9, 0.9))
    tops = ((-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2))
    legs = []
    for (fx, fy), (tx, ty) in zip(feet, tops):
        legs.append(rod((fx, fy, 0.0), (tx, ty, 28.0), 0.12, "metal"))
    for leg in legs:
        m.add(leg)
    m.add_collider("mast", common.combine([rod((fx, fy, 0.0), (tx, ty, 28.0), 0.12, "metal")
                                           for (fx, fy), (tx, ty) in zip(feet, tops)]))
    for z in range(2, 28, 4):
        h = 0.9 + (0.2 - 0.9) * (z / 28.0)  # the mast narrows toward the top
        corners = [(-h, -h), (h, -h), (h, h), (-h, h)]
        for k in range(4):
            a, b = corners[k], corners[(k + 1) % 4]
            m.add(rod((a[0], a[1], z), (b[0], b[1], z), 0.06, "rust"))
            m.add(rod((a[0], a[1], z), (b[0], b[1], z + 4.0), 0.04, "rust"))  # diagonal brace
    m.add(common.make_box((1.6, 1.6, 0.08), loc=(0.0, 0.0, 27.0), color="metal"))
    m.add(rod((-1.1, 0.0, 28.4), (1.1, 0.0, 28.4), 0.12, "metal"))
    m.add(common.make_box((2.0, 0.3, 1.5), loc=(0.0, 0.0, 29.25), color="metal"))
    for x in (-0.5, 0.5):
        m.add(common.make_box((0.8, 0.05, 1.1), loc=(x, 0.18, 29.25), color="rock_light"))


def leaf_part(size, local_center, pivot, angle_deg, color):
    """A gate panel or bar: built along +X from the pivot, then turned about Z by angle_deg."""
    bm = common.make_box(size, loc=local_center, color=color)
    common.transform(bm, rot=(0.0, 0.0, math.radians(angle_deg)), loc=pivot)
    return bm


def build_gate(m):
    """Entrance arch with two concrete piers, a rusty sign board and two gate leaves half open toward +Y."""
    for x, label in ((-3.6, "pier_l"), (3.6, "pier_r")):
        m.add(common.make_box((1.2, 1.6, 5.0), loc=(x, 0.0, 2.5), color="concrete_stain"))
        m.add(common.make_box((1.6, 1.8, 0.3), loc=(x, 0.0, 5.15), color="concrete_stain"))
        m.add_collider(label, common.make_box((1.2, 1.6, 5.0), loc=(x, 0.0, 2.5), color="concrete_stain"))
    m.add(common.make_box((7.0, 0.14, 0.9), loc=(0.0, 0.0, 5.6), color="rust"))
    m.add(common.make_box((7.0, 0.04, 0.12), loc=(0.0, 0.09, 5.1), color="rust_dark"))
    m.add(leaf_part((2.8, 0.1, 4.6), (1.4, 0.0, 2.3), (-3.0, 0.0, 0.0), 30.0, "rust"))
    m.add(leaf_part((2.8, 0.1, 4.6), (1.4, 0.0, 2.3), (3.0, 0.0, 0.0), 150.0, "rust"))
    for z in (1.2, 2.3, 3.4):
        m.add(leaf_part((2.7, 0.12, 0.08), (1.35, 0.0, z), (-3.0, 0.0, 0.0), 30.0, "metal"))
        m.add(leaf_part((2.7, 0.12, 0.08), (1.35, 0.0, z), (3.0, 0.0, 0.0), 150.0, "metal"))


def build_pitch(m):
    """Flat dusty pitch with worn grass patches. Origin at the centre; no collider, no shadow."""
    m.add(common.make_box((100.0, 64.0, 0.05), loc=(0.0, 0.0, 0.025), color="concrete_stain"))
    rng = random.Random(45)
    cell_w, cell_d = 10.0, 64.0 / 6
    for ix in range(10):
        for iz in range(6):
            if rng.random() > 0.35:
                continue
            cx = -50.0 + (ix + 0.5) * cell_w
            cz = -32.0 + (iz + 0.5) * cell_d
            w = (cell_w - 1.6) * rng.uniform(0.8, 1.0)
            d = (cell_d - 1.6) * rng.uniform(0.7, 1.0)
            m.add(common.make_box((w, d, 0.02), loc=(cx, cz, 0.06), color="grass"))


def build_goal(m):
    """Rusty football goal: front posts and bar (opening toward -Y), back posts, torn net on the back and sides."""
    for x, label in ((-3.65, "post_l"), (3.65, "post_r")):
        m.add(rod((x, -1.0, 0.0), (x, -1.0, 2.4), 0.12, "rust"))
        m.add(rod((x, 1.0, 0.0), (x, 1.0, 2.4), 0.12, "rust"))
        m.add(rod((x, -1.0, 2.4), (x, 1.0, 2.4), 0.12, "rust"))
        m.add_collider(label, common.make_box((0.12, 0.12, 2.4), loc=(x, -1.0, 1.2), color="rust"))
    m.add(rod((-3.65, -1.0, 2.4), (3.65, -1.0, 2.4), 0.12, "rust"))
    m.add(rod((-3.65, 1.0, 2.4), (3.65, 1.0, 2.4), 0.12, "rust"))
    m.add(common.make_box((3.05, 0.02, 2.4), loc=(-2.1, 0.98, 1.2), color="rock_light"))
    m.add(common.make_box((3.15, 0.02, 2.4), loc=(2.07, 0.98, 1.2), color="rock_light"))
    m.add(common.make_box((0.6, 0.02, 0.9), loc=(0.0, 0.98, 0.9), color="rock_light"))  # torn flap
    for x in (-3.5, 3.5):
        m.add(common.make_box((0.02, 2.0, 2.4), loc=(x, 0.0, 1.2), color="rock_light"))


SPECS = (
    ("stadium_stand", build_stand, 4000, None, (0.5, 0.9, 0.6)),
    ("stadium_floodlight", build_floodlight, 2000, None, None),
    ("stadium_gate", build_gate, 1500, None, (0.5, 0.9, 0.5)),
    ("stadium_pitch", build_pitch, 1500, (0.0, 0.0, 0.025), None),
    ("stadium_goal", build_goal, 1500, None, (0.6, -0.9, 0.6)),
)


def build_all():
    """Builds every stadium model; returns (name, ok) pairs."""
    results = []
    for name, build_fn, budget, grip, view in SPECS:
        ok = common.run_model(name, PROPS, budget, build_fn, grip=grip, view=view)
        results.append((name, ok))
    return results
