"""torch: hand-held wooden torch with a tar-wrapped head and a small flame cap (<= 150 tris).

The flame is part of the model (a small orange cone); the game adds the light and the flicker
(data/lamps.json kind "torch"). Origin at the bottom of the handle, 1 m long.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "torch", "props", 150


def build(model):
    # Wooden handle: a slightly tapered stick from the ground up to the head
    model.add(common.make_frustum(0.022, 0.030, 0.0, 0.80, segments=6, color="bark_dark"))
    # Iron band just under the head
    model.add(common.make_frustum(0.036, 0.036, 0.76, 0.80, segments=6, color="metal"))
    # Tar-wrapped head: a short fat cone with a rounded top
    model.add(common.make_frustum(0.034, 0.042, 0.80, 0.90, segments=6, color="soot"))
    model.add(common.make_icosphere(subdiv=1, jitter=0.08, seed=77, radius=(0.042, 0.042, 0.03),
                                    loc=(0.0, 0.0, 0.90), color="soot"))
    # Flame: an orange cone with a yellow core, standing on the wrap
    model.add(common.make_frustum(0.048, 0.0, 0.92, 1.12, segments=6, color="carrot_orange"))
    model.add(common.make_frustum(0.024, 0.0, 0.93, 1.02, segments=5, color="wheat_gold"))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
