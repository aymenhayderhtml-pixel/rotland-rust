"""camp_red_smoke: rusty barrel with a red stain and a tall ~8 m drifting plume of ~10 lumpy red puffs.

Origin at the barrel base centre. NO collider.
Used as the 24 h siege warning prop at camp (visible over a 3.2 m wall).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_red_smoke", "buildings", 1200


def build(model):
    # 1. Rusty oil barrel (10 segments so barrel + 10 subdiv=2 puffs stay comfortably under budget 1200)
    model.add(common.make_frustum(0.30, 0.30, 0.02, 0.88, segments=10, color="rust"))
    model.add(common.make_frustum(0.31, 0.31, 0.0, 0.04, segments=10, color="rock_dark"))
    model.add(common.make_frustum(0.28, 0.28, 0.87, 0.90, segments=10, color="gun_black"))
    for z in (0.10, 0.40, 0.70):
        model.add(common.make_frustum(0.312, 0.312, z, z + 0.03, segments=10, color="metal"))

    # Lid vent collar and glowing red flare charge inside
    model.add(common.make_frustum(0.08, 0.08, 0.89, 0.93, segments=8, center=(0.04, 0.0), color="gun_black"))
    model.add(common.make_frustum(0.055, 0.055, 0.92, 0.955, segments=8, center=(0.04, 0.0), color="car_red"))

    # Red stain & drip marks embedded inside barrel and pushed 2 cm proud (no coplanar faces)
    model.add(common.make_box((0.22, 0.05, 0.48), loc=(0.05, 0.295, 0.52), color="car_red"))
    model.add(common.make_box((0.06, 0.05, 0.18), loc=(0.14, 0.295, 0.22), color="red_paint"))
    model.add(common.make_box((0.10, 0.05, 0.08), loc=(-0.08, 0.295, 0.08), color="car_red"))
    model.add(common.make_box((0.20, 0.20, 0.03), loc=(-0.10, 0.0, 0.905), color="car_red"))
    model.add(common.make_box((0.05, 0.14, 0.24), loc=(-0.295, 0.02, 0.50), color="shirt_red"))

    # Rust dents and soot grime embedded inside barrel and pushed proud
    model.add(common.make_box((0.09, 0.05, 0.14), loc=(-0.18, -0.275, 0.58), color="rust_dark"))
    model.add(common.make_box((0.11, 0.05, 0.11), loc=(0.18, -0.28, 0.28), color="rust_dark"))
    model.add(common.make_box((0.05, 0.10, 0.12), loc=(0.295, -0.08, 0.72), color="soot"))

    # 2. Tall red smoke plume: 10 lumpy puffs rising to ~8 m and drifting toward +X
    puffs = (
        (0.03, 0.00, 1.15, 0.34, "car_red"),
        (0.10, 0.06, 1.70, 0.42, "red_paint"),
        (0.18, -0.05, 2.35, 0.50, "shirt_red"),
        (0.30, 0.08, 3.05, 0.58, "leaf_red"),
        (0.44, -0.07, 3.80, 0.64, "car_red"),
        (0.58, 0.09, 4.60, 0.68, "red_paint"),
        (0.74, -0.06, 5.45, 0.66, "shirt_red"),
        (0.90, 0.07, 6.25, 0.60, "leaf_red"),
        (1.06, -0.04, 7.00, 0.52, "car_red"),
        (1.22, 0.03, 7.68, 0.44, "red_paint"),
    )
    for i, (x, y, z, r, col) in enumerate(puffs):
        model.add(common.make_icosphere(
            subdiv=2,
            jitter=0.16,
            seed=41 + i,
            radius=(r, r, r * 0.92),
            loc=(x, y, z),
            color=col,
        ))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, grip=(0.0, 0.0, 0.0), view=(1.0, 1.0, 0.35)) else 1


if __name__ == "__main__":
    sys.exit(main())
