"""hollow_lab_desk: rusted lab desk with broken glassware and a shelf (3-8k tris)."""
import math
import os
import random
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "hollow_lab_desk", "props", 8000

TOP_Z = 0.85  # desk top surface height (m)


def _beaker(model, x, y, height, broken, liquid):
    """Glass cylinder with optional liquid inside. A broken one is cut short with a jagged top."""
    model.add(common.make_frustum(0.045, 0.045, TOP_Z, TOP_Z + height, segments=10,
                                  center=(x, y), color="glass_tint"))
    if liquid:
        model.add(common.make_frustum(0.040, 0.040, TOP_Z, TOP_Z + height * 0.45, segments=10,
                                      center=(x, y), color=liquid))
    if broken:
        # Jagged rim: a few thin shards standing up around the cut edge
        for k in range(4):
            a = k * math.tau / 4 + 0.4
            shard = common.make_box((0.03, 0.008, 0.05), color="glass_tint")
            common.transform(shard, loc=(x + 0.045 * math.cos(a), y + 0.045 * math.sin(a), TOP_Z + height + 0.02),
                             rot=(0.0, 0.0, a))
            model.add(shard)


def build(model):
    rng = random.Random(31)
    # Tabletop 1.10 x 0.60 m, slab 0.05 thick
    model.add(common.make_box((1.10, 0.60, 0.05), loc=(0.0, 0.0, TOP_Z - 0.025), color="rust"))
    # Front drawer panel and a rusted lower shelf
    model.add(common.make_box((1.02, 0.02, 0.18), loc=(0.0, -0.31, TOP_Z - 0.12), color="metal"))
    model.add(common.make_box((0.96, 0.52, 0.03), loc=(0.0, 0.0, 0.30), color="rust_dark"))
    # Four legs, slightly splayed look from thin frames
    for sx in (-0.50, 0.50):
        for sy in (-0.25, 0.25):
            model.add(common.make_box((0.05, 0.05, TOP_Z - 0.025), loc=(sx, sy, (TOP_Z - 0.025) / 2), color="metal"))
            model.add(common.make_box((0.035, 0.035, 0.30), loc=(sx, sy, 0.15), color="rust_dark"))
    # Lower crossbars under the top
    for sy in (-0.25, 0.25):
        model.add(common.make_box((1.0, 0.03, 0.04), loc=(0.0, sy, TOP_Z - 0.07), color="metal"))
    # Glassware on the top: two intact beakers, one broken, one tipped flask, one dropped jar
    _beaker(model, -0.30, -0.10, 0.14, broken=False, liquid="water_blue")
    _beaker(model, -0.18, 0.12, 0.10, broken=False, liquid="blood_dark")
    _beaker(model, 0.22, -0.05, 0.07, broken=True, liquid=None)
    model.add(common.make_icosphere(subdiv=3, jitter=0.05, seed=5, radius=(0.07, 0.07, 0.08),
                                    loc=(0.40, 0.14, TOP_Z + 0.07), color="glass_tint"))
    model.add(common.make_frustum(0.035, 0.035, TOP_Z + 0.04, TOP_Z + 0.12, segments=8,
                                  center=(0.40, 0.14), color="soda_purple"))
    # Glass shards scattered on the top and the floor below
    for i in range(24):
        x, y = rng.uniform(-0.45, 0.45), rng.uniform(-0.22, 0.22)
        shard = common.make_box((0.05, 0.03, 0.006), color="glass_tint")
        common.transform(shard, loc=(x, y, TOP_Z + 0.004), rot=(0.0, 0.0, rng.uniform(0.0, math.tau)))
        model.add(shard)
    # Rusted tin and a pile of scrap on the shelf
    model.add(common.make_frustum(0.07, 0.07, 0.33, 0.45, segments=8, center=(-0.30, 0.10), color="rust"))
    model.add(common.make_box((0.18, 0.12, 0.04), loc=(0.25, 0.05, 0.35), color="rust_dark"))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
