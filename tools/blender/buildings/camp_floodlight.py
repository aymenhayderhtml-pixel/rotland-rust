"""camp_floodlight: 6 m braced lattice mast with a wide cross-arm and two hooded lamp heads (no light).

Four legs with horizontal ties and diagonal braces, a base plate with bolts, a small ladder platform,
a cable and a junction box. Each lamp glass faces -Y (Blender) tilted 15 degrees down, which is +Z
(and a little down) in the exported Y-up model. The two glass centres are at x = +/- LAMP_X.
The lens centre (midpoint) goes in `floodlightLens` and the half spacing in `floodlightLensSpacing`
(data/camp_layout.json).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_floodlight", "buildings", 1400
MAST_TOP = 6.0
LEG = 0.16  # legs sit at +/- LEG on both axes
LAMP_Z = 5.45
LAMP_Y = -0.12
LAMP_X = 0.8
TILT = math.radians(15.0)  # lamps point 15 degrees down
GLASS_T = 0.03
HOUSING_L = 0.34
# Unit direction the lamp faces (Blender): -Y and down. Rotating +Z by ALPHA gives this direction.
DIR = (0.0, -math.cos(TILT), -math.sin(TILT))
ALPHA = math.pi / 2 + TILT


def _along(point, dist):
    return (point[0] + DIR[0] * dist, point[1] + DIR[1] * dist, point[2] + DIR[2] * dist)


def _lamp(model, k, x):
    centre = (x, LAMP_Y, LAMP_Z)
    housing = common.make_frustum(0.31, 0.28, 0.0, HOUSING_L, segments=8, center=(0.0, 0.0), color="gun_black")
    common.transform(housing, rot=(ALPHA, 0.0, 0.0), loc=centre)
    model.add(housing)
    rim = common.make_frustum(0.34, 0.34, 0.0, 0.03, segments=8, center=(0.0, 0.0), color="metal")
    common.transform(rim, rot=(ALPHA, 0.0, 0.0), loc=_along(centre, HOUSING_L - 0.02))
    model.add(rim)
    glass = common.make_frustum(0.27, 0.27, 0.0, GLASS_T, segments=8, center=(0.0, 0.0), color="white")
    common.transform(glass, rot=(ALPHA, 0.0, 0.0), loc=_along(centre, HOUSING_L))
    model.add(glass)
    # Hood: a box over the top of the lamp, and a bracket up to the cross-arm
    hx = 0.34
    k.box((x - hx, LAMP_Y - 0.36, LAMP_Z + 0.26), (x + hx, LAMP_Y + 0.08, LAMP_Z + 0.36), "metal")
    k.box((x - 0.05, LAMP_Y - 0.12, LAMP_Z + 0.36), (x + 0.05, LAMP_Y + 0.04, LAMP_Z + 0.44), "gun_black")
    k.box((x - 0.07, LAMP_Y - 0.02, LAMP_Z + 0.30), (x + 0.07, LAMP_Y + 0.10, MAST_TOP - 0.12), "gun_black")


def build(model):
    k = kit.Kit(model)

    # Base plate (solid) with four bolts and a rust patch
    k.solid((-0.35, -0.35, 0.0), (0.35, 0.35, 0.08), "rock_dark", base="fl_base")
    for bx in (-0.27, 0.27):
        for by in (-0.27, 0.27):
            model.add(common.make_frustum(0.035, 0.035, 0.08, 0.13, segments=6, center=(bx, by), color="metal"))
    k.box((0.10, -0.22, 0.08), (0.20, -0.10, 0.09), "rust")

    # Mast core (solid, the collider), four legs and braces (visual)
    k.solid((-0.12, -0.12, 0.08), (0.12, 0.12, MAST_TOP), "metal", base="fl_mast")
    for lx in (-LEG, LEG):
        for ly in (-LEG, LEG):
            k.box((lx - 0.035, ly - 0.035, 0.08), (lx + 0.035, ly + 0.035, MAST_TOP), "metal")
    levels = (0.8, 2.0, 3.2, 4.4, 5.4)
    for z in levels:  # horizontal ties on all four faces
        k.box((-LEG, -LEG - 0.02, z), (LEG, -LEG + 0.02, z + 0.05), "metal")
        k.box((-LEG, LEG - 0.02, z), (LEG, LEG + 0.02, z + 0.05), "metal")
        k.box((-LEG - 0.02, -LEG, z), (-LEG + 0.02, LEG, z + 0.05), "metal")
        k.box((LEG - 0.02, -LEG, z), (LEG + 0.02, LEG, z + 0.05), "metal")
    for z0, z1 in zip(levels[:-1], levels[1:]):  # diagonal braces on the front and side faces
        for face_y in (-LEG, LEG):
            a = (-LEG, face_y, z0)
            b = (LEG, face_y, z1)
            c = (LEG, face_y, z0)
            d = (-LEG, face_y, z1)
            model.add(kit._plane_bm(a, b, (0.0, 1.0, 0.0), 0.05, 0.05, "rock_dark"))
            model.add(kit._plane_bm(c, d, (0.0, 1.0, 0.0), 0.05, 0.05, "rock_dark"))
        for face_x in (-LEG, LEG):
            a = (face_x, -LEG, z0)
            b = (face_x, LEG, z1)
            c = (face_x, LEG, z0)
            d = (face_x, -LEG, z1)
            model.add(kit._plane_bm(a, b, (0.0, 0.0, 1.0), 0.05, 0.05, "rock_dark"))
            model.add(kit._plane_bm(c, d, (0.0, 0.0, 1.0), 0.05, 0.05, "rock_dark"))

    # Wide cross-arm on top with a centre post, and a tie beam under it
    k.box((-LAMP_X - 0.2, -0.06, MAST_TOP - 0.10), (LAMP_X + 0.2, 0.06, MAST_TOP - 0.02), "metal")
    k.box((-0.05, -0.05, MAST_TOP - 0.02), (0.05, 0.05, MAST_TOP + 0.10), "metal")
    k.box((-LAMP_X - 0.04, -0.04, 5.60), (LAMP_X + 0.04, 0.04, 5.66), "rock_dark")  # tie beam under the arm
    for x in (-LAMP_X, LAMP_X):
        _lamp(model, k, x)

    # Small ladder platform on the back (+Y) face, with a ladder up to it
    k.box((-0.45, 0.30, 3.55), (0.45, 0.80, 3.62), "rock_dark")  # deck
    k.box((-0.45, 0.30, 3.62), (0.45, 0.34, 3.80), "metal")  # front rail
    k.box((-0.45, 0.76, 3.62), (0.45, 0.80, 3.80), "metal")  # back rail
    k.box((-0.46, 0.30, 3.62), (-0.42, 0.80, 3.80), "metal")
    k.box((0.42, 0.30, 3.62), (0.46, 0.80, 3.80), "metal")
    k.box((-0.45, 0.28, 3.44), (-0.40, 0.34, 3.56), "gun_black")  # deck brackets
    k.box((0.40, 0.28, 3.44), (0.45, 0.34, 3.56), "gun_black")
    k.ladder(0.0, 0.24, 3.55, half_w=0.2, rung_gap=0.32)

    # Cable from the arm down the mast to the junction box, and the junction box at the foot
    k.box((LAMP_X - 0.02, -0.04, 0.30), (LAMP_X + 0.02, 0.04, 5.66), "gun_black")
    k.box((0.14, -0.30, 0.08), (0.30, -0.18, 0.34), "red_paint")
    k.box((0.14, -0.30, 0.34), (0.30, -0.18, 0.36), "metal")

    # Maintenance rungs on the -Y face (visual)
    for z in (0.5, 1.0, 1.5, 2.0):
        k.box((-0.18, -0.19, z), (0.18, -0.15, z + 0.04), "metal")


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, view=(0.7, -1.0, 0.45)) else 1


if __name__ == "__main__":
    sys.exit(main())
