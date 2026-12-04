"""camp_trader_stall: plank counter under a striped canvas awning, with a price board, a crate and a sack.

Footprint 3.2 m wide (x) by 2.0 m deep (y); the front (+Y) faces the trader. The counter and the two front
posts are solid (collider). The awning is visual only, so the player can walk under it.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_trader_stall", "buildings", 1800
STRIPES = ("red_paint", "white", "red_paint", "white", "red_paint")


def build(model):
    k = kit.Kit(model)

    # Back posts (visual) and front posts (solid)
    for x in (-1.45, 1.45):
        k.box((x - 0.07, -0.95, 0.0), (x + 0.07, -0.81, 2.35), "bark_dark")
        k.solid((x - 0.07, 0.81, 0.0), (x + 0.07, 0.95, 2.35), "bark_dark", base="stall_post")

    # Plank counter (solid) with plank seams and a worn top board
    k.solid((-1.5, 0.45, 0.0), (1.5, 0.95, 1.0), "wood_crate", base="stall_counter")
    for z in (0.25, 0.55, 0.85):
        k.box((-1.51, 0.44, z), (1.51, 0.96, z + 0.03), "bark_dark")
    for x in (-1.1, -0.4, 0.4, 1.1):
        k.box((x, 0.94, 0.05), (x + 0.02, 0.97, 0.95), "bark_dark")
    k.box((-1.55, 0.40, 1.0), (1.55, 1.0, 1.06), "bark_light")
    k.box((-1.2, 0.62, 1.06), (-0.9, 0.80, 1.10), "metal")  # cash tin
    k.box((0.7, 0.62, 1.06), (1.0, 0.80, 1.14), "brass")  # scale weight
    k.box((0.2, 0.60, 1.06), (0.5, 0.78, 1.20), "rock_light")  # tin cups

    # Price board on the front, between the posts
    k.box((-1.0, 0.88, 1.55), (1.0, 0.94, 2.05), "wood_crate")
    k.box((-1.05, 0.86, 2.02), (1.05, 0.91, 2.08), "bark_dark")
    for i, (x, color) in enumerate(((-0.75, "red_paint"), (-0.35, "white"), (0.05, "red_paint"), (0.45, "white"))):
        k.box((x, 0.93, 1.70 + 0.07 * (i % 2)), (x + 0.28, 0.96, 1.78 + 0.07 * (i % 2)), color)
    for z in (1.66, 1.84):
        k.box((-0.8, 0.94, z), (0.8, 0.96, z + 0.03), "gun_black")

    # Striped canvas awning: five slanted stripes, back high, front low (visual only)
    ridge_y, eave_y = -0.9, 1.3
    for i, color in enumerate(STRIPES):
        cx = -1.36 + i * 0.68
        slab = kit._plane_bm((cx, ridge_y, 2.5), (cx, eave_y, 2.2), (1.0, 0.0, 0.0), 0.68, 0.06, color)
        model.add(slab, roof=True)
    k.box((-1.7, 1.25, 2.10), (1.7, 1.33, 2.26), "rock_dark")  # front valance
    for x in (-1.7, 1.7):  # frame rails along the roof edges, from ridge to eave (no overhang)
        model.add(kit._plane_bm((x, ridge_y, 2.5 + 0.03), (x, eave_y, 2.2 + 0.03), (1.0, 0.0, 0.0), 0.06, 0.06, "metal"))

    # Crate and sack on the left (visual props, walkable beside)
    k.box((-1.25, -0.55, 0.0), (-0.65, -0.05, 0.6), "wood_crate")
    k.box((-1.27, -0.57, 0.28), (-0.63, -0.03, 0.31), "bark_dark")
    k.box((-1.27, -0.57, 0.54), (-0.63, -0.03, 0.57), "bark_dark")
    k.box((-1.04, -0.60, 0.0), (-0.86, -0.56, 0.6), "bark_dark")  # corner post of the crate
    for sx, sy, r in ((0.9, -0.5, 0.30), (0.25, -0.45, 0.26)):  # two sacks
        model.add(common.make_frustum(r, r * 0.55, 0.0, 0.55, segments=8, center=(sx, sy), color="canvas_khaki"))
        model.add(common.make_frustum(0.05, 0.05, 0.5, 0.62, segments=6, center=(sx, sy), color="rust"))
    # Crate beside the counter at the right end, with a lid board
    k.box((1.15, -0.10, 0.0), (1.60, 0.40, 0.55), "wood_crate")
    k.box((1.13, -0.12, 0.52), (1.62, 0.42, 0.57), "bark_dark")
    k.box((1.17, 0.14, 0.24), (1.58, 0.16, 0.30), "bark_dark")

    # Empties: none


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, view=kit.FRONT_VIEW) else 1


if __name__ == "__main__":
    sys.exit(main())
