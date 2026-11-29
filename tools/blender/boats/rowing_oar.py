"""rowing_oar: one wooden oar, origin at the rowlock pivot, loom along +X (blade outboard). No collider.

Loom: handle end at x = -0.9 (inboard), blade tip at x = +1.67 (outboard). The game draws two of these
per boat and turns them around the pivot (the origin). Budget about 300 triangles.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "rowing_oar", "props", 300


def _along_x(bm):
    """Turns a bmesh built along Z (z -> x) so the oar lies sideways."""
    return common.transform(bm, rot=(0.0, math.pi / 2.0, 0.0))


def _loom():
    return _along_x(common.make_frustum(0.022, 0.018, -0.9, 1.2, segments=8, color="wood_crate"))


def _grip():
    """Rope wrap on the handle, inboard end."""
    return _along_x(common.make_frustum(0.03, 0.03, -0.9, -0.45, segments=8, color="dirt"))


def _collar():
    """Leather collar where the oar sits in the rowlock."""
    return _along_x(common.make_frustum(0.034, 0.034, -0.03, 0.03, segments=8, color="leather"))


def _binding():
    """Iron binding ring on the loom, outboard of the pivot."""
    return _along_x(common.make_frustum(0.026, 0.026, 0.52, 0.58, segments=8, color="metal"))


def _blade(model):
    """Paddle blade as three stepped boards (wide, narrower, tip), thin in Y, with a dark chip."""
    model.add(common.make_box((0.24, 0.012, 0.14), loc=(1.32, 0.0, 0.0), color="pine_mid"))
    model.add(common.make_box((0.18, 0.012, 0.11), loc=(1.53, 0.0, 0.0), color="pine_mid"))
    model.add(common.make_box((0.05, 0.012, 0.05), loc=(1.645, 0.0, 0.0), color="pine_dark"))
    model.add(common.make_box((0.03, 0.014, 0.03), loc=(1.42, 0.0, 0.06), color="bark_dark"))


def build(model):
    model.add(_loom())
    model.add(_grip())
    model.add(_collar())
    model.add(_binding())
    _blade(model)


def make():
    """Builds, exports and renders the oar (one 3/4 preview)."""
    return common.run_model(NAME, CATEGORY, BUDGET, build, grip=(0.0, 0.0, 0.0))


if __name__ == "__main__":
    sys.exit(0 if make() else 1)
