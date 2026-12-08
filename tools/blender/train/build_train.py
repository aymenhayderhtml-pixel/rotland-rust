"""Builds the R101 train models into assets/models/train/ and their previews.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/train/build_train.py
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
import train_cars  # noqa: E402
import train_world  # noqa: E402

CAT = "train"
SIDE_VIEW = (1.1, 0.9, 0.45)


def main():
    ok = True
    ok &= common.run_model("train_loco", CAT, train_cars.BUDGET, train_cars.build_loco, view=SIDE_VIEW)
    ok &= common.run_model("train_car", CAT, train_cars.BUDGET, train_cars.build_car, view=SIDE_VIEW)
    ok &= common.run_model("train_track", CAT, train_world.BUDGET_TRACK, train_world.build_track, view=(1.2, 0.9, 0.6))
    ok &= common.run_model("train_platform", CAT, train_world.BUDGET_PLATFORM, train_world.build_platform, view=(1.0, -1.0, 0.5))
    ok &= common.run_model("train_shelter", CAT, train_world.BUDGET_SHELTER, train_world.build_shelter, view=(1.0, -1.0, 0.5))
    ok &= common.run_model("train_sign", CAT, train_world.BUDGET_SIGN, train_world.build_sign, view=(0.4, -1.0, 0.35))
    ok &= common.run_model("train_wreck", CAT, train_world.BUDGET_WRECK, train_world.build_wreck, view=(1.1, 0.9, 0.45))
    print("TRAIN BUILD OK" if ok else "TRAIN BUILD OVER BUDGET")


if __name__ == "__main__":
    main()
