"""camp_gunsmith_canopy: timber canopy with four solid posts, a corrugated metal roof and a hanging lamp hook.

Footprint 3.2 m (x) by 2.4 m (y). The four posts are solid (collider); the roof, beams, rafters, the hook
and the stones under the posts are visual only. The roof slopes down toward the front (+Y).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_gunsmith_canopy", "buildings", 1500
POST_Z = 2.45
RIDGE = (-1.2, 2.72)  # (y, z) of the back roof line
EAVE = (1.2, 2.40)  # (y, z) of the front roof line


def build(model):
    k = kit.Kit(model)

    # Four timber posts (solid) with stones under them
    for x in (-1.45, 1.45):
        for y in (-1.05, 1.05):
            k.solid((x - 0.09, y - 0.09, 0.0), (x + 0.09, y + 0.09, POST_Z), "bark_dark", base="canopy_post")
            k.box((x - 0.16, y - 0.16, 0.0), (x + 0.16, y + 0.16, 0.10), "rock_mid")  # stone footing

    # Beams along X at the front and back, rafters along Y
    for y in (-1.10, 1.10):
        k.box((-1.6, y - 0.06, POST_Z - 0.10), (1.6, y + 0.06, POST_Z + 0.02), "bark_light")
    for x in (-1.5, -0.75, 0.0, 0.75, 1.5):
        k.box((x - 0.05, -1.2, POST_Z + 0.02), (x + 0.05, 1.2, POST_Z + 0.12), "bark_dark")
    for x in (-1.45, 1.45):
        k.box((x - 0.04, -1.2, POST_Z - 0.02), (x + 0.04, 1.2, POST_Z + 0.02), "bark_dark")  # side plates

    # Corrugated roof: five sheets across X, each with ridges, sloping to the front
    sheets = 5
    width = 3.2 / sheets
    for i in range(sheets):
        cx = -1.6 + width * (i + 0.5)
        ridge = (cx, RIDGE[0], RIDGE[1] + 0.12)
        eave = (cx, EAVE[0], EAVE[1] + 0.12)
        model.add(kit._plane_bm(ridge, eave, (1.0, 0.0, 0.0), width, 0.05, "metal"), roof=True)
        for j in range(3):
            fx = cx - width * 0.3 + j * width * 0.3
            r_pt = (fx, RIDGE[0], RIDGE[1] + 0.17)
            e_pt = (fx, EAVE[0], EAVE[1] + 0.17)
            model.add(kit._plane_bm(r_pt, e_pt, (1.0, 0.0, 0.0), 0.04, 0.03, "rock_dark"), roof=True)
    k.box((-1.66, RIDGE[0] - 0.03, RIDGE[1] + 0.12), (1.66, RIDGE[0] + 0.05, RIDGE[1] + 0.22), "rock_mid", roof=True)
    k.box((-1.66, EAVE[0] - 0.02, EAVE[1] + 0.06), (1.66, EAVE[0] + 0.06, EAVE[1] + 0.18), "rust", roof=True)  # drip edge
    for x in (-1.45, -0.5, 0.5, 1.45):
        k.box((x - 0.03, EAVE[0] + 0.05, EAVE[1] - 0.10), (x + 0.03, EAVE[0] + 0.07, EAVE[1] + 0.06), "rock_dark")  # roof nails

    # Hanging lamp hook from the front beam (visual only, no lamp, no light)
    k.box((0.0 - 0.02, 0.2 - 0.02, POST_Z - 0.55), (0.0 + 0.02, 0.2 + 0.02, POST_Z + 0.02), "metal")
    k.box((-0.04, 0.20, POST_Z - 0.58), (0.04, 0.26, POST_Z - 0.52), "metal")
    k.box((-0.05, 0.24, POST_Z - 0.60), (0.05, 0.30, POST_Z - 0.56), "metal")

    # Tie beams across the front and back posts, under the beams (visual)
    for y in (-1.05, 1.05):
        k.box((-1.5, y - 0.06, POST_Z - 0.50), (1.5, y + 0.06, POST_Z - 0.38), "bark_light")

    # Corner braces: from each post up to the beam, in the front and back planes
    for x in (-1.45, 1.45):
        sx = 1 if x > 0 else -1
        for y in (-1.05, 1.05):
            model.add(kit._plane_bm((x, y, POST_Z - 0.85), (x - sx * 0.55, y, POST_Z - 0.10), (0.0, 1.0, 0.0), 0.10, 0.08, "bark_dark"))

    # Hanging lantern on the chain under the hook (visual only, no light)
    for r, h, color in ((0.12, 0.40, "rust"), (0.09, 0.34, "rock_light")):
        lantern = common.make_frustum(r, r, 0.0, h, segments=6, center=(0.0, 0.2), color=color)
        common.transform(lantern, loc=(0.0, 0.0, 1.48))
        model.add(lantern)
    k.box((-0.14, 0.04, 1.84), (0.14, 0.36, 1.88), "gun_black")  # lantern cap
    k.box((-0.01, 0.19, 1.86), (0.01, 0.21, 1.92), "metal")  # chain link
    k.box((-0.04, 0.17, 1.90), (0.04, 0.23, 1.94), "metal")

    # Empties: none


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, view=(1.0, 0.9, 0.2)) else 1


if __name__ == "__main__":
    sys.exit(main())
