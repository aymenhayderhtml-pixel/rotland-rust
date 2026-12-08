"""Renders 800 px locomotive and carriage pictures (3/4 and side) into docs/screenshots/r101.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/train/render_previews.py
"""
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
import train_cars  # noqa: E402

OUT = os.path.join(common.ROOT, "docs", "screenshots", "r101")
FRONT = (1.1, 0.9, 0.45)
SIDE = (-1.0, 0.0, 0.08)


def shot(model_name, build, budget, view, tag):
    common.PREVIEW_SIZE = 800
    common.run_model(model_name, "train", budget, build, view=view)
    src = os.path.join(common.PREVIEW_DIR, model_name + ".png")
    os.makedirs(OUT, exist_ok=True)
    dst = os.path.join(OUT, f"{model_name}_{tag}.png")
    shutil.copy(src, dst)
    print(f"PICTURE {dst}")


def main():
    shot("train_loco", train_cars.build_loco, train_cars.BUDGET, FRONT, "front")
    shot("train_loco", train_cars.build_loco, train_cars.BUDGET, SIDE, "side")
    shot("train_car", train_cars.build_car, train_cars.BUDGET, FRONT, "front")
    shot("train_car", train_cars.build_car, train_cars.BUDGET, SIDE, "side")


if __name__ == "__main__":
    main()
