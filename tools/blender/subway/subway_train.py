"""R46a stopped train: one 17 m car and a standalone open door leaf.

Car frame: length along X (-8.5..8.5), width along Y (-1.4..1.4), origin bottom centre (z 0 = wheel bottoms).
Floor top at z 0.4, roof top at 3.2. Wall faces at Y = +-1.44 (wall centre +-1.4, 0.08 thick).
SIDE DOOR: on the -Y side, centred on local X 0, 1.2 m wide (`doorGapM` 1.2), open from the floor (z 0.4)
up to z 2.7. The leaf is folded flat against the OUTSIDE of the wall, beside the gap (X -1.2..-0.6).
The collider gap in 03 must sit at X -0.6..0.6 on the wall at Y -1.4, from floor to 2.7.
"""
import math
import os
import sys

import bmesh  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import bpy  # noqa: E402

import common  # noqa: E402
from subway_geom import CAT, block, blob, cyl, rod, add_all, scatter  # noqa: E402

FRONT_VIEW = (0.6, -0.9, 0.5)
HALF_L = 8.5
HALF_W = 1.4
WALL_T = 0.08
WALL_OUT = HALF_W + WALL_T / 2  # outer wall face, 1.44
DOOR_HALF = 0.6  # doorGapM 1.2 / 2
DOOR_TOP = 2.7  # top of the doorway (floor + 2.3 m)
FLOOR_Z = 0.4
ROOF_Z = 3.2
WALL_H = ROOF_Z - FLOOR_Z
SEG_L = HALF_L - DOOR_HALF  # each side of the door on the -Y wall (7.9 m)
SEG_C = (HALF_L + DOOR_HALF) / 2  # centre X of each wall piece (4.55)


def _shell(m):
    """Skirt, floor, walls (the -Y wall in two pieces with the doorway), roof, cab nose, stripes."""
    m.add(block((16.8, 2.6, 0.3), loc=(0.0, 0.0, 0.15), color="rust"))  # rusty skirt
    m.add(block((17.0, 2.8, 0.06), loc=(0.0, 0.0, 0.33), color="rust_dark"))
    m.add(block((16.8, 2.6, 0.08), loc=(0.0, 0.0, FLOOR_Z - 0.04), color="soot"))  # floor
    m.add(block((16.8, WALL_T, WALL_H), loc=(0.0, HALF_W, FLOOR_Z + WALL_H / 2), color="car_blue"))  # +Y wall
    for x in (-SEG_C, SEG_C):  # -Y wall: two pieces, the doorway between them
        m.add(block((SEG_L, WALL_T, WALL_H), loc=(x, -HALF_W, FLOOR_Z + WALL_H / 2), color="car_blue"))
        m.add(block((SEG_L, 0.02, 0.15), loc=(x, -WALL_OUT - 0.01, 1.1), color="red_paint"))  # stripe
    m.add(block((16.8, 0.02, 0.15), loc=(0.0, WALL_OUT + 0.01, 1.1), color="red_paint"))
    m.add(block((2 * DOOR_HALF, WALL_T, ROOF_Z - DOOR_TOP), loc=(0.0, -HALF_W, (DOOR_TOP + ROOF_Z) / 2),
                color="car_blue"))  # lintel over the doorway
    m.add(block((16.8, 2.9, 0.12), loc=(0.0, 0.0, ROOF_Z + 0.06), color="metal"))  # roof, overhangs the walls
    for x in (-5.0, 0.0, 5.0):  # roof vents, dirty
        m.add(block((1.0, 0.8, 0.14), loc=(x, 0.3, ROOF_Z + 0.19), color="rust_dark"))
    m.add(block((0.6, 2.4, 0.4), loc=(-8.2, 0.0, 0.6), color="car_blue"))  # cab nose
    m.add(block((0.08, 2.6, WALL_H), loc=(-8.46, 0.0, FLOOR_Z + WALL_H / 2), color="car_blue"))
    m.add(block((0.08, 2.6, WALL_H), loc=(8.46, 0.0, FLOOR_Z + WALL_H / 2), color="car_blue"))


INNER_Y = HALF_W - WALL_T / 2  # inside face of the side walls (1.36)
LINING_T = 0.01


def _lining(m):
    """Inside faces of the walls get their own colour (mortar), so an open door does not read as solid blue.
    The lining sits just inside each wall, is cut at the doorway, and runs under the roof strip."""
    z_top = ROOF_Z - 0.02
    h = z_top - FLOOR_Z
    yc = INNER_Y - LINING_T / 2
    m.add(block((16.76, LINING_T, h), loc=(0.0, yc, FLOOR_Z + h / 2), color="mortar"))  # +Y wall
    for x in (-SEG_C, SEG_C):  # -Y wall, two pieces with the doorway between
        m.add(block((SEG_L, LINING_T, h), loc=(x, -yc, FLOOR_Z + h / 2), color="mortar"))
    m.add(block((2 * DOOR_HALF, LINING_T, z_top - DOOR_TOP), loc=(0.0, -yc, (DOOR_TOP + z_top) / 2),
                color="mortar"))  # lintel lining over the doorway
    for x in (-8.415, 8.415):  # end walls
        m.add(block((LINING_T, 2 * INNER_Y - 0.02, h), loc=(x, 0.0, FLOOR_Z + h / 2), color="mortar"))
    for y in (-yc, yc):  # dark strip under the roof edge
        m.add(block((16.76, 0.1, 0.05), loc=(0.0, y, ROOF_Z - 0.03), color="soot"))


def _windows(m):
    """Windows on the +Y side and the rest of the -Y side. Two smashed on +Y, cracks, cab and rear glass."""
    xs = (-7.0, -5.0, -3.0, 3.0, 5.0, 7.0)
    for side in (-1, 1):
        for k, x in enumerate(xs):
            if side == 1 and k in (1, 4):  # smashed: dark opening
                m.add(block((1.6, 0.04, 1.2), loc=(x, WALL_OUT, 2.0), color="soot"))
                continue
            y = side * (WALL_OUT + 0.015)
            m.add(block((1.6, 0.03, 1.2), loc=(x, y, 2.0), color="glass_dark"))
            m.add(block((0.02, 0.012, 0.9), loc=(x + 0.2, side * (WALL_OUT + 0.03), 2.0),
                        rot=(0.0, 0.0, 0.5), color="soot"))  # crack
    m.add(block((0.03, 2.0, 1.2), loc=(-8.53, 0.0, 2.2), color="glass_dark"))  # cab front window
    m.add(block((0.01, 0.9, 0.02), loc=(-8.55, 0.2, 2.5), color="soot"))
    m.add(block((0.03, 1.0, 0.9), loc=(8.53, 0.0, 2.2), color="glass_dark"))  # rear window


def _door(m):
    """Door leaf folded flat outside the wall beside the gap, frame rails, grab rails."""
    leaf_x = -(DOOR_HALF + 0.3)
    leaf_y = -WALL_OUT - 0.025
    m.add(block((0.6, 0.05, DOOR_TOP - FLOOR_Z), loc=(leaf_x, leaf_y, (DOOR_TOP + FLOOR_Z) / 2),
                color="car_white"))
    m.add(block((0.4, 0.06, 1.0), loc=(leaf_x, leaf_y - 0.005, 1.5), color="glass_dark"))  # leaf window
    for x in (-DOOR_HALF - 0.02, DOOR_HALF + 0.02):  # door frame posts
        m.add(rod((x, -WALL_OUT - 0.02, FLOOR_Z), (x, -WALL_OUT - 0.02, DOOR_TOP), 0.05, "metal"))
    m.add(rod((-DOOR_HALF, -WALL_OUT - 0.06, 0.9), (DOOR_HALF, -WALL_OUT - 0.06, 0.9), 0.04, "chrome"))
    for x in (-0.66, 0.66):  # grab rails beside the doorway
        m.add(rod((x, -WALL_OUT - 0.2, FLOOR_Z), (x, -WALL_OUT - 0.2, 1.7), 0.035, "chrome"))


def _interior(m):
    """Seats along both walls, grab poles, dead ceiling lights, litter on the floor. Seen through the glass."""
    for side in (-1, 1):
        for x in (-6.5, -5.0, -3.5, -2.0, 2.0, 3.5, 5.0, 6.5):
            m.add(block((0.8, 0.4, 0.07), loc=(x, side * (HALF_W - 0.45), FLOOR_Z + 0.42), color="wood_crate"))
            m.add(block((0.8, 0.07, 0.5), loc=(x, side * (HALF_W - 0.12), FLOOR_Z + 0.7), color="wood_crate"))
    for x in (-7.8, -4.2, 4.2, 7.8):  # grab poles, clear of the doorway
        m.add(cyl(0.025, FLOOR_Z, ROOF_Z - 0.05, x, 0.0, seg=6, color="chrome"))
    for x in (-6.0, -2.0, 2.0, 6.0):  # dead ceiling lights
        m.add(block((0.8, 0.22, 0.05), loc=(x, 0.0, ROOF_Z - 0.1), color="glass_dark"))
    add_all(m, scatter(303, 10, (-7.5, 7.5), (-1.0, 1.0), FLOOR_Z + 0.05, (0.05, 0.09),
                       ("grime_green", "soot", "bone_white", "tarp_blue")))


def _bogies(m):
    """Two bogies with four wheels each (radius 0.2 m, bottoms at z 0), dirty brake blocks."""
    for x in (-5.5, 5.5):
        m.add(block((2.6, 2.0, 0.2), loc=(x, 0.0, 0.3), color="tire_black"))
        for y in (-1.05, 1.05):
            for dx in (-0.9, 0.9):
                bm = common.make_frustum(0.2, 0.2, -0.05, 0.05, segments=10, color="tire_black")
                common.transform(bm, rot=(math.pi / 2, 0.0, 0.0), loc=(x + dx, y, 0.2))
                m.add(bm)
                m.add(block((0.3, 0.04, 0.08), loc=(x + dx, y, 0.42), color="rust_dark"))


def build_train_car(m):
    """One metro car 17 m long: shell, door gap on the -Y side, windows, bogies, interior, grime."""
    _shell(m)
    _lining(m)
    _windows(m)
    _door(m)
    _interior(m)
    _bogies(m)
    for k, (x, y) in enumerate(((-6.0, 1.45), (2.0, -1.45), (7.0, 1.45), (-3.0, -1.46))):
        m.add(blob(x, y, 1.0, 0.25, 0.04, 0.15, "rust_dark", seed=400 + k))  # rust blotches on the walls
    m.add(blob(-0.2, 1.46, 0.6, 0.3, 0.03, 0.1, "grime_green", seed=430))


def build_train_door_open(m):
    """Standalone open door leaf 0.6 m wide, 2.3 m high, with a window, rubber edges and a hinge bar."""
    h = DOOR_TOP - FLOOR_Z
    m.add(block((0.6, 0.05, h), loc=(0.0, 0.0, h / 2), color="car_white"))
    m.add(block((0.4, 0.06, 1.0), loc=(0.0, 0.0, 1.5), color="glass_dark"))
    m.add(block((0.64, 0.06, 0.02), loc=(0.0, 0.0, h), color="tire_black"))
    m.add(block((0.02, 0.06, h), loc=(-0.3, 0.0, h / 2), color="tire_black"))
    m.add(block((0.02, 0.06, h), loc=(0.3, 0.0, h / 2), color="tire_black"))
    m.add(rod((0.0, -0.1, 0.0), (0.0, -0.1, h), 0.04, "metal"))  # hinge bar
    m.add(rod((0.25, -0.2, 1.0), (0.25, -0.2, 1.5), 0.03, "chrome"))  # handrail


def cutaway_preview(name):
    """Preview only: the car with its +Y wall, windows and roof side cut away, seen from +Y (the inside).
    Runs on the exported car object still in the scene, after the .glb is written."""
    obj = bpy.data.objects.get(name)
    if obj is None:
        return
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    cut = [f for f in bm.faces if f.calc_center_median().y > INNER_Y + 0.01 and f.calc_center_median().z < ROOF_Z]
    bmesh.ops.delete(bm, geom=cut, context="FACES")
    bm.to_mesh(obj.data)
    bm.free()
    common.render_preview(name + "_inside", obj, view=(0.25, 1.0, 0.55))


def build_all():
    """Builds the car and the door leaf; returns (name, ok) pairs. Also writes the inside cutaway preview."""
    specs = (
        ("subway_train_car", build_train_car, 25000, None, FRONT_VIEW),
        ("subway_train_door_open", build_train_door_open, 15000, None, FRONT_VIEW),
    )
    results = []
    for name, build_fn, budget, grip, view in specs:
        ok = common.run_model(name, CAT, budget, build_fn, grip=grip, view=view)
        if name == "subway_train_car":
            cutaway_preview(name)
        results.append((name, ok))
    return results
