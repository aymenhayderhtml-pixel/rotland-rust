"""snare: a low wire snare loop with four wooden pegs (<= 300 tris). No collider."""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "snare", "props", 300


def build(model):
    # Four wooden pegs holding the loop on the ground
    for i in range(4):
        a = i * math.pi / 2 + math.pi / 4
        x, y = 0.19 * math.cos(a), 0.19 * math.sin(a)
        model.add(common.make_frustum(0.014, 0.008, 0.0, 0.09, segments=5, center=(x, y), color="bark_dark"))
        model.add(common.make_frustum(0.018, 0.018, 0.09, 0.105, segments=5, center=(x, y), color="bark_light"))
    # Low wire loop: thin boxes laid flat in a 12-sided ring
    for i in range(12):
        a = i * math.tau / 12
        seg = common.make_box((0.10, 0.008, 0.008), color="chrome")
        common.transform(seg, loc=(0.145 * math.cos(a), 0.145 * math.sin(a), 0.025),
                         rot=(0.0, 0.0, a + math.pi / 2))
        model.add(seg)
    # Small trigger plate in the middle
    model.add(common.make_box((0.07, 0.07, 0.01), loc=(0.0, 0.0, 0.02), color="metal"))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
