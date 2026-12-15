"""hollow_symbol_stone: knee-high carved stone with three rings on its face, one ring open (1-3k tris)."""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "hollow_symbol_stone", "props", 3000

FACE_Y = 0.27  # front face of the stone (+Y is the front; Godot -Z)


def _carved_ring(model, radius, center_z, segments, gap_from=None, gap_to=None):
    """A ring of small raised bars standing in the XZ plane on the stone's front face.
    Bars between gap_from..gap_to (radians) are left out, so the ring looks open."""
    for i in range(segments):
        a = math.tau * i / segments
        if gap_from is not None and gap_from <= a <= gap_to:
            continue
        arc = math.tau * radius / segments * 1.15
        bar = common.make_box((arc, 0.035, 0.035), color="rock_light")
        # Bar long axis follows the ring tangent at angle a
        common.transform(bar, loc=(radius * math.cos(a), FACE_Y, center_z + radius * math.sin(a)),
                         rot=(0.0, a + math.pi / 2, 0.0))
        model.add(bar)


def build(model):
    # Main stone body, bigger than wide: 0.80 x 0.60 x 0.54 m, a little uneven
    model.add(common.make_icosphere(
        subdiv=4, jitter=0.12, seed=7, radius=(0.40, 0.30, 0.27),
        loc=(0.0, 0.0, 0.27), color="rock_mid",
    ))
    # Three rings, one open (the middle ring has a gap facing down-right)
    _carved_ring(model, radius=0.20, center_z=0.27, segments=16)
    _carved_ring(model, radius=0.13, center_z=0.27, segments=14, gap_from=math.pi * 1.6, gap_to=math.pi * 1.95)
    _carved_ring(model, radius=0.06, center_z=0.27, segments=10)
    # Two chipped pebbles at the foot
    model.add(common.make_icosphere(subdiv=1, jitter=0.2, seed=9, radius=(0.07, 0.06, 0.05),
                                    loc=(0.36, 0.14, 0.04), color="rock_dark"))
    model.add(common.make_icosphere(subdiv=1, jitter=0.2, seed=10, radius=(0.05, 0.05, 0.04),
                                    loc=(-0.33, 0.20, 0.03), color="rock_dark"))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
