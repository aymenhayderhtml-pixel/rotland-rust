"""camp_wall_concrete_damaged: 4 m damaged concrete wall (cracked blocks, 2 knocked-out blocks hole at mid height, rubble, bent rebar, scorch).

Tiling along X (-2.0 to +2.0), centered on X, thickness along Y.
Colliders: SAME solid concrete wall as camp_wall_concrete.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_wall_concrete_damaged", "buildings", 1200
LENGTH = 4.0
HALF_L = LENGTH / 2.0  # 2.0 m
HEIGHT = 3.2

# Match camp_wall_concrete origin/collider alignment
WALL_GRIP = (0.0, -0.00675, 0.0)


def _add_angled_rebar(model, p0, p1, thickness=0.024, color="rust"):
    """Tilted rebar rod connecting two 3D points."""
    x0, y0, z0 = p0
    x1, y1, z1 = p1
    dx, dy, dz = x1 - x0, y1 - y0, z1 - z0
    length = math.sqrt(dx * dx + dy * dy + dz * dz)
    if length < 1e-4:
        return
    from mathutils import Vector
    vec = Vector((dx, dy, dz)).normalized()
    quat = Vector((0.0, 0.0, 1.0)).rotation_difference(vec)
    bm = common.make_box((thickness, thickness, length), color=color)
    common.transform(bm, loc=((x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5), rot=quat.to_euler("XYZ"))
    model.add(bm)


def _add_cracked_block(model, x_lo, x_hi, y_cen, depth, z0, z1, col_l, col_r):
    """Block split by a diagonal crack into two slightly shifted halves with a dark core."""
    xm = (x_lo + x_hi) * 0.5
    hd = depth * 0.5
    # Dark inner mortar/crack core
    core = common.make_box((x_hi - x_lo - 0.04, depth * 0.72, z1 - z0 - 0.02),
                           loc=(xm, y_cen, (z0 + z1) * 0.5), color="rock_dark")
    model.add(core)
    # Left half tilted slightly left
    w_l = xm - x_lo - 0.02
    bm_l = common.make_box((w_l, depth, z1 - z0), color=col_l)
    common.transform(bm_l, loc=(x_lo + w_l * 0.5, y_cen, (z0 + z1) * 0.5), rot=(0.02, -0.03, 0.0))
    model.add(bm_l)
    # Right half tilted slightly forward/right
    w_r = x_hi - xm - 0.02
    bm_r = common.make_box((w_r, depth, z1 - z0), color=col_r)
    common.transform(bm_r, loc=(x_hi - w_r * 0.5, y_cen + 0.015, (z0 + z1) * 0.5), rot=(-0.025, 0.035, 0.0))
    model.add(bm_r)


def build(model):
    k = kit.Kit(model)

    # 1. Base footing / plinth (z = 0.0 to 0.20)
    k.box((-HALF_L, -0.24, 0.0), (HALF_L, 0.22, 0.20), "rock_dark")
    # Scorch patch embedded inside plinth (y0=0.19) and pushed 2.5 cm proud (y1=0.245)
    k.box((-0.95, 0.19, 0.02), (0.65, 0.245, 0.18), "soot")

    # 2. Four courses of concrete blocks
    courses = [
        (0.20, 0.95, -0.03, 0.36),
        (0.95, 1.70, 0.00, 0.35),
        (1.70, 2.45, 0.03, 0.34),
        (2.45, 3.20, 0.06, 0.33),
    ]
    colors = ["rock_mid", "rock_light", "rock_mid", "rock_dark"]
    even_splits = [-2.0, -1.0, 0.0, 1.0, 2.0]
    odd_splits = [-2.0, -1.5, -0.5, 0.5, 1.5, 2.0]

    for c_idx, (z0, z1, y_cen, depth) in enumerate(courses):
        splits = even_splits if (c_idx % 2 == 0) else odd_splits
        half_d = depth * 0.5

        for b_idx in range(len(splits) - 1):
            bx0 = splits[b_idx]
            bx1 = splits[b_idx + 1]
            gap_l = 0.01 if bx0 > -HALF_L else 0.0
            gap_r = 0.01 if bx1 < HALF_L else 0.0
            x_lo = bx0 + gap_l
            x_hi = bx1 - gap_r
            paint = colors[(c_idx * 2 + b_idx) % 4]

            # Knocked-out block #1: Course 1 center (-0.5..0.5) -> leave jagged stumps only
            if c_idx == 1 and bx0 == -0.5:
                k.box((x_lo, y_cen - half_d, z0), (-0.34, y_cen + half_d, 1.38), "rock_dark")
                k.box((0.32, y_cen - half_d, z0), (x_hi, y_cen + half_d, 1.44), "rock_dark")
                continue

            # Knocked-out block #2: Course 2 center-left (-1.0..0.0) -> leave jagged edge stumps
            if c_idx == 2 and bx0 == -1.0:
                k.box((x_lo, y_cen - half_d, z0), (-0.82, y_cen + half_d, 2.15), "rock_dark")
                k.box((-0.16, y_cen - half_d, 1.98), (x_hi, y_cen + half_d, z1), "rock_dark")
                continue

            # Top broken crater in Course 3 (0.5..1.5)
            if c_idx == 3 and bx0 == 0.5:
                k.box((0.51, y_cen - half_d, z0), (0.75, y_cen + half_d, 2.85), paint)
                k.box((0.75, y_cen - half_d, z0), (1.25, y_cen + half_d, 2.65), "rock_dark")
                k.box((1.25, y_cen - half_d, z0), (1.49, y_cen + half_d, 2.95), paint)
                continue

            # Cracked blocks (split with tilt and dark core)
            if (c_idx == 0 and bx0 in (-1.0, 0.0)) or (c_idx == 1 and bx0 == 0.5) or (c_idx == 2 and bx0 == 0.0):
                _add_cracked_block(model, x_lo, x_hi, y_cen, depth, z0, z1, paint, "concrete_stain")
                continue

            # Chipped top corner block in Course 3 (-1.5..-0.5)
            if c_idx == 3 and bx0 == -1.5:
                k.box((x_lo, y_cen - half_d, z0), (x_hi, y_cen + half_d, 2.95), paint)
                k.box((-1.25, y_cen - half_d, 2.95), (x_hi, y_cen + half_d, z1), "rock_dark")
                continue

            k.box((x_lo, y_cen - half_d, z0), (x_hi, y_cen + half_d, z1), paint)

    # 3. Chipped hazard stripe across Course 1 (proud by 2.5 cm of y_front=0.175; broken at -0.5..0.5)
    y_front = 0.175
    th = 0.025
    num_stripes = 10
    s_w = LENGTH / num_stripes
    for s_i in range(num_stripes):
        sx0 = -HALF_L + s_i * s_w
        sx1 = sx0 + s_w
        if sx1 > -0.48 and sx0 < 0.48:
            continue  # knocked out in the hole
        s_col = "red_paint" if (s_i % 2 == 0) else "white"
        k.box((sx0 + 0.015, y_front + 0.005, 1.18), (sx1 - 0.015, y_front + th, 1.48), s_col)

    # 4. Blast scorch marks (stepped soot / rock_dark blotches, embedded behind face and 2-3 cm proud)
    scorch_patches = [
        ((-1.15, 0.13, 0.58), (-0.42, 0.182, 0.88), "soot"),
        ((-0.55, 0.13, 0.68), (0.28, 0.192, 0.93), "rock_dark"),
        ((-0.15, 0.13, 0.45), (0.45, 0.174, 0.75), "soot"),
        ((-1.32, 0.155, 1.05), (-0.54, 0.212, 1.56), "soot"),
        ((-0.95, 0.155, 1.48), (-0.52, 0.222, 1.68), "rock_dark"),
        ((0.52, 0.155, 1.02), (1.02, 0.215, 1.46), "rock_dark"),
        ((0.12, 0.18, 1.76), (0.52, 0.228, 2.28), "soot"),
        ((-1.38, 0.18, 1.82), (-1.02, 0.225, 2.25), "rock_dark"),
    ]
    for lo, hi, col in scorch_patches:
        k.box(lo, hi, col)

    # 5. Exposed bent rebar (top crater + mid-height hole!)
    # Top crater rebars
    _add_angled_rebar(model, (0.80, 0.05, 2.65), (0.76, 0.12, 3.38), color="rust")
    _add_angled_rebar(model, (0.96, 0.04, 2.65), (1.02, 0.02, 3.48), color="gun_black")
    _add_angled_rebar(model, (1.12, 0.07, 2.65), (1.20, 0.16, 3.20), color="rust")
    # Mid-height hole rebars poking out from all sides of the breach
    _add_angled_rebar(model, (-0.52, 0.02, 1.15), (-0.10, 0.14, 1.32), color="rust")
    _add_angled_rebar(model, (-0.50, -0.02, 1.50), (-0.08, 0.06, 1.42), color="gun_black")
    _add_angled_rebar(model, (0.48, 0.03, 1.25), (0.06, 0.16, 1.12), color="rust")
    _add_angled_rebar(model, (0.48, -0.04, 1.62), (0.12, 0.08, 1.72), color="gun_black")
    _add_angled_rebar(model, (-0.12, 0.02, 0.92), (-0.02, 0.10, 1.38), color="rust")
    _add_angled_rebar(model, (-0.42, 0.04, 2.45), (-0.30, 0.16, 1.92), color="rust")
    _add_angled_rebar(model, (-0.72, 0.02, 2.45), (-0.64, -0.08, 1.98), color="gun_black")

    # 6. Concrete rubble chunks piled at the foot (+Y outside and -Y inside)
    rubble_specs = [
        ((-0.65, 0.42, 0.15), (0.24, 0.18, 0.14), (0.2, 0.4, 0.5), "rock_light", 11),
        ((-0.30, 0.48, 0.17), (0.28, 0.22, 0.16), (-0.3, 0.2, 1.1), "rock_mid", 12),
        ((0.05, 0.38, 0.13), (0.20, 0.16, 0.12), (0.4, -0.2, 0.8), "rock_dark", 13),
        ((0.38, 0.52, 0.14), (0.22, 0.18, 0.13), (0.1, 0.5, 2.0), "concrete_stain", 14),
        ((-0.92, 0.35, 0.12), (0.18, 0.15, 0.10), (-0.2, 0.3, 1.6), "rock_mid", 15),
        ((-0.15, 0.62, 0.11), (0.16, 0.14, 0.09), (0.3, -0.4, 0.2), "rock_light", 16),
        ((0.72, 0.36, 0.12), (0.17, 0.14, 0.10), (0.2, 0.1, 2.4), "rock_dark", 17),
        ((-0.45, -0.38, 0.13), (0.22, 0.16, 0.12), (-0.2, 0.4, 0.9), "rock_mid", 18),
        ((0.12, -0.42, 0.12), (0.18, 0.15, 0.10), (0.3, -0.3, 1.8), "rock_light", 19),
    ]
    for loc, rad, rot, col, seed in rubble_specs:
        chunk = common.make_icosphere(subdiv=1, jitter=0.32, seed=seed, radius=rad, loc=loc, rot=rot, color=col)
        model.add(chunk)
    # Chunk with chipped hazard red paint
    paint_chunk = common.make_box((0.24, 0.20, 0.14), color="rock_mid")
    common.transform(paint_chunk, loc=(-0.12, 0.36, 0.20), rot=(0.28, -0.35, 0.4))
    model.add(paint_chunk)
    paint_cap = common.make_box((0.22, 0.18, 0.03), color="red_paint")
    common.transform(paint_cap, loc=(-0.12, 0.36, 0.28), rot=(0.28, -0.35, 0.4))
    model.add(paint_cap)

    # 7. Collider: IDENTICAL to camp_wall_concrete
    k.collider((-HALF_L, -0.22, 0.0), (HALF_L, 0.22, HEIGHT), base="concrete_wall")


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, grip=WALL_GRIP, view=kit.FRONT_VIEW) else 1


if __name__ == "__main__":
    sys.exit(main())
