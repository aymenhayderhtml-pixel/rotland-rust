"""camp_gunsmith_press: bench-mounted reloading press on a plank stand (frame, lever arm, die head, shell tray).

Footprint about 1.2 m (x) by 1.0 m (y). The stand (legs and bench top) is solid. The press frame, lever and
tray are visual only. Front (+Y) faces the bench user.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_gunsmith_press", "buildings", 1000
TOP_Z = 0.90


def build(model):
    k = kit.Kit(model)

    # Stand: four legs (solid, the collider is the stand block) and a bench top plank
    k.solid((-0.50, -0.40, 0.0), (0.50, 0.40, TOP_Z), "wood_crate", base="press_stand")
    for x in (-0.46, 0.46):
        for y in (-0.36, 0.36):
            k.box((x - 0.04, y - 0.04, 0.0), (x + 0.04, y + 0.04, TOP_Z), "bark_dark")
    k.box((-0.56, -0.46, TOP_Z), (0.56, 0.46, TOP_Z + 0.06), "bark_light")

    # C-frame: two cast uprights, a top arm, a bolt clamp on the bench
    base_z = TOP_Z + 0.06
    for x in (-0.30, 0.10):
        k.box((x, -0.22, base_z), (x + 0.10, -0.06, 1.85), "gun_black")
    k.box((-0.30, -0.25, 1.78), (0.20, 0.22, 1.90), "gun_black")
    k.box((-0.25, -0.27, 1.60), (0.15, -0.20, 1.64), "rust")  # rust blotch on the arm
    k.box((-0.36, -0.28, base_z), (-0.24, 0.04, base_z + 0.10), "metal")  # clamp foot
    k.box((-0.46, -0.26, base_z + 0.08), (-0.20, 0.00, base_z + 0.16), "metal")  # clamp bolt head
    k.box((-0.26, -0.06, 1.25), (0.06, 0.10, 1.32), "metal")  # mid brace between the uprights

    # Ram rod and a bolted die head under the arm
    k.box((-0.05, -0.02, 1.35), (0.05, 0.02, 1.80), "metal")  # ram rod
    ram_cap = common.make_frustum(0.10, 0.10, 0.0, 0.10, segments=8, center=(0.0, 0.0), color="gun_black")
    model.add(ram_cap)
    k.box((-0.13, -0.13, 1.14), (0.13, 0.13, 1.35), "brass")  # die head body
    for dx in (-0.06, 0.06):
        die = common.make_frustum(0.035, 0.035, 0.0, 0.20, segments=6, center=(dx, 0.0), color="metal")
        common.transform(die, loc=(0.0, 0.0, 0.95))
        model.add(die)
    k.box((-0.14, -0.14, 1.10), (0.14, 0.14, 1.14), "gun_black")  # lock ring
    k.box((-0.07, -0.04, 1.32), (0.07, 0.03, 1.36), "gun_black")  # ram lock nut

    # Lever arm: a wooden handle that sticks out to the right, with a knob
    k.box((0.10, -0.05, 1.80), (0.20, 0.05, 1.92), "gun_black")  # pivot boss
    k.box((0.20, -0.04, 1.84), (0.92, 0.04, 1.90), "wood_crate")
    k.box((0.20, -0.04, 1.88), (0.92, 0.04, 1.90), "bark_dark")  # wood grain seam
    knob = common.make_frustum(0.06, 0.06, 0.0, 0.10, segments=6, center=(0.0, 0.0), color="bark_light")
    common.transform(knob, rot=(0.0, math.pi / 2, 0.0), loc=(0.92, 0.0, 1.87))
    model.add(knob)

    # Shell tray on the left, a powder measure and a bucket on the bench
    k.box((-0.62, -0.18, TOP_Z + 0.06), (-0.40, 0.18, TOP_Z + 0.14), "metal")  # tray
    k.box((-0.60, -0.16, TOP_Z + 0.14), (-0.42, 0.16, TOP_Z + 0.16), "brass")  # shell cases
    k.box((-0.50, -0.10, TOP_Z + 0.16), (-0.46, 0.10, TOP_Z + 0.20), "brass")
    measure = common.make_frustum(0.07, 0.07, 0.0, 0.22, segments=8, center=(0.42, -0.22), color="metal")
    common.transform(measure, loc=(0.0, 0.0, TOP_Z + 0.06))
    model.add(measure)
    k.box((0.42, -0.30, TOP_Z + 0.20), (0.52, -0.22, TOP_Z + 0.24), "gun_black")  # measure handle
    bucket = common.make_frustum(0.11, 0.09, 0.0, 0.18, segments=8, center=(0.20, 0.25), color="rust")
    common.transform(bucket, loc=(0.0, 0.0, TOP_Z + 0.06))
    model.add(bucket)
    k.box((0.10, 0.25, TOP_Z + 0.18), (0.30, 0.27, TOP_Z + 0.20), "gun_black")  # bucket hoop

    # Empties: none


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, view=kit.FRONT_VIEW) else 1


if __name__ == "__main__":
    sys.exit(main())
