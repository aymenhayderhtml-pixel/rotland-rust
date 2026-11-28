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


def cylinder(radius, length, center, axis, color):
    """Round post or bar of `length`, centred at `center`, along the 'z', 'x' or 'y' axis."""
    bm = common.make_frustum(radius, radius, -length / 2, length / 2, segments=8, color=color)
    rot = {"z": (0.0, 0.0, 0.0), "x": (0.0, math.pi / 2, 0.0), "y": (-math.pi / 2, 0.0, 0.0)}[axis]
    common.transform(bm, rot=rot, loc=center)
    return bm


def sag_y(z):
    """Back net height: it bulges toward the goal opening (-Y) by 0.25 m at mid height."""
    return 0.98 - 0.25 * math.sin(math.pi * z / 2.4)


def build_goal(m):
    """Rusted football goal (7.3 x 2.4 x 2.0 m): white round posts and bar with rust chips, back stanchions,
    a sagging torn net on the back and sides, weeds at the base. Opens toward -Y."""
    for x in (-3.65, 3.65):
        m.add(cylinder(0.06, 2.4, (x, -1.0, 1.2), "z", "white"))
        m.add(cylinder(0.06, 2.4, (x, 1.0, 1.2), "z", "white"))
        m.add(cylinder(0.06, 2.0, (x, 0.0, 2.4), "y", "white"))
        m.add(rod((x, 1.0, 2.4), (x * 1.02, 2.2, 0.0), 0.07, "rust"))  # back stanchion
        m.add_collider("post_l" if x < 0 else "post_r",
                       common.make_box((0.12, 0.12, 2.4), loc=(x, -1.0, 1.2), color="white"))
    m.add(cylinder(0.06, 7.3, (0.0, -1.0, 2.4), "x", "white"))  # front bar
    m.add(cylinder(0.06, 7.3, (0.0, 1.0, 2.4), "x", "white"))   # back bar
    for x, y, z in ((3.65, -1.0, 0.8), (-3.65, -1.0, 1.9), (0.9, -1.0, 2.4), (-2.2, -1.0, 2.4), (3.65, 1.0, 1.5)):
        m.add(common.make_box((0.1, 0.1, 0.1), loc=(x, y, z), color="rust"))  # rust chips
    for x in (-3.65, 3.65):
        m.add(common.make_box((0.04, 0.04, 0.5), loc=(x, 0.0, 0.5), color="rust_dark"))
    for i in range(15):  # back net: vertical strips, sagging, with a torn hole
        x = -3.5 + i * 0.5
        for z0, z1 in ((0.0, 1.2), (1.2, 2.4)):
            if -1.2 < x < -0.6 and z0 > 1.0:
                continue
            m.add(park_props.plank((x, sag_y(z0), z0), (x, sag_y(z1), z1), park_props.X_DIR, 0.02, 0.015,
                                   "rock_light"))
    for z in (0.3, 0.7, 1.1, 1.5, 1.9, 2.3):  # back net: horizontal strips
        m.add(park_props.plank((-3.5, sag_y(z), z), (3.5, sag_y(z), z), park_props.Y_DIR, 0.02, 0.015,
                               "rock_light"))
    for x in (-3.55, 3.55):  # side nets
        for y in (-0.8, -0.4, 0.0, 0.4, 0.8):
            m.add(park_props.plank((x, y, 0.0), (x, y, 2.4), park_props.Y_DIR, 0.02, 0.015, "rock_light"))
        for z in (0.5, 1.2, 1.9):
            m.add(park_props.plank((x, -1.0, z), (x, 1.0, z), park_props.X_DIR, 0.02, 0.015, "rock_light"))
    for x, y in ((-4.2, -1.8), (4.4, -2.0), (-4.0, 2.2), (4.1, 2.4), (0.6, -2.6)):  # weeds at the base
        m.add(common.make_frustum(0.12, 0.12, 0.0, 0.1, segments=5, center=(x, y), color="leaf_dark"))


def line_segments():
    """Pitch markings as axis-aligned segments (x0, y0, x1, y1) in metres, centred on the origin."""
    segs = [(-50.0, 31.9, 50.0, 31.9), (-50.0, -31.9, 50.0, -31.9),  # touchlines
            (-49.9, -31.9, -49.9, 31.9), (49.9, -31.9, 49.9, 31.9),  # goal lines
            (0.0, -32.0, 0.0, 32.0)]                                  # halfway line
    for sx in (-1.0, 1.0):
        segs += [(sx * 33.5, -20.16, sx * 33.5, 20.16),              # penalty box
                 (sx * 33.5, 20.16, sx * 50.0, 20.16),
                 (sx * 33.5, -20.16, sx * 50.0, -20.16),
                 (sx * 44.5, -9.16, sx * 44.5, 9.16),                # goal area
                 (sx * 44.5, 9.16, sx * 50.0, 9.16),
                 (sx * 44.5, -9.16, sx * 50.0, -9.16)]
    return segs


def build_pitch(m):
    """Dusty pitch with white lines, bald mud patches, worn grass, tyre ruts and litter. Origin at the centre.
    No collider, no shadow."""
    m.add(common.make_box((100.0, 64.0, 0.05), loc=(0.0, 0.0, 0.025), color="concrete_stain"))
    rng = random.Random(45)
    cell_w, cell_d = 10.0, 64.0 / 6
    for ix in range(10):
        for iz in range(6):
            roll = rng.random()
            cx = -50.0 + (ix + 0.5) * cell_w
            cz = -32.0 + (iz + 0.5) * cell_d
            w = (cell_w - 1.6) * rng.uniform(0.8, 1.0)
            d = (cell_d - 1.6) * rng.uniform(0.7, 1.0)
            if roll < 0.35:  # worn grass
                m.add(common.make_box((w, d, 0.02), loc=(cx, cz, 0.06), color="grass"))
            elif roll < 0.55:  # bald mud
                m.add(common.make_box((w, d, 0.015), loc=(cx, cz, 0.0575), color="dirt"))
    for x0, y0, x1, y1 in line_segments():  # white lines, top at 8 cm
        size = (max(abs(x1 - x0), 0.12), max(abs(y1 - y0), 0.12), 0.02)
        m.add(common.make_box(size, loc=((x0 + x1) / 2, (y0 + y1) / 2, 0.07), color="white"))
    for k in range(16):  # centre circle, radius 9.15 m
        a = 2 * math.pi * k / 16
        bm = common.make_box((3.5, 0.12, 0.02), color="white")
        common.transform(bm, rot=(0.0, 0.0, a + math.pi / 2), loc=(9.15 * math.cos(a), 9.15 * math.sin(a), 0.07))
        m.add(bm)
    for off in (0.0, 3.5):  # two tyre ruts across the pitch
        pts = [(-40.0, -18.0 + off), (-10.0, -14.0 + off), (20.0, -20.0 + off), (40.0, -12.0 + off)]
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            m.add(park_props.plank((ax, ay, 0.0455), (bx, by, 0.0455), (-(by - ay), bx - ax, 0.0),
                                   0.4, 0.02, "bark_dark"))
    for x, y, color in ((-20.0, 20.0, "red_paint"), (5.0, -5.0, "white"), (30.0, 10.0, "water_blue"),
                        (-35.0, -25.0, "brass"), (42.0, 22.0, "white"), (12.0, 26.0, "red_paint")):
        m.add(common.make_box((0.2, 0.15, 0.02), loc=(x, y, 0.09), color=color))  # litter decals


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
