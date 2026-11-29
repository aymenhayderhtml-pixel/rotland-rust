"""rowing_boat: a dirty, lived-in wooden rowing boat with thwarts, rowlocks, a bucket and rope (no collider).

Origin: hull centre on the waterline, bow along +Y (see boat_parts.py). The game moves and floats it.
Oar pivots (the rowlock tops, for rowing_oar): x = +/-(gunwale x + 0.02), y = -0.45 or +0.45,
z = gunwale z + 0.14. Those are the points the oars turn around.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bpy  # noqa: E402
import common  # noqa: E402
from boat_parts import STATIONS, beam_scale, gunwale_point, hull_bm, ring  # noqa: E402

NAME, CATEGORY, BUDGET = "rowing_boat", "props", 2500
# new: DECISIONS 2026-11-29 (R49-03: detail first, few boats in the game)
ROWLOCK_Y = (-0.45, 0.45)
THWART_Y = (-0.9, 0.0, 0.9)
STERN_SHEET_Y = -1.5


def _hull(model):
    model.add(hull_bm())


def _floor(model):
    """Four loose floor boards lying along the bottom, a little apart."""
    for x in (-0.24, -0.08, 0.08, 0.24):
        model.add(common.make_box((0.14, 2.0, 0.03), loc=(x, 0.0, -0.19), color="wood_crate"))


def _keel(model):
    """Keel as one box per station gap, so it follows the rising ends."""
    for ya, yb in zip(STATIONS[:-1], STATIONS[1:]):
        zk = (ring(ya)[0][1] + ring(yb)[0][1]) / 2.0
        size = (0.06, yb - ya + 0.02, 0.05)
        model.add(common.make_box(size, loc=(0.0, (ya + yb) / 2.0, zk - 0.03), color="bark_dark"))


def _rails(model):
    """Gunwale rails on both sides, one box per station gap. A few gaps are darker (worn)."""
    for side in (1, -1):
        for i, (ya, yb) in enumerate(zip(STATIONS[:-1], STATIONS[1:])):
            xa, za = gunwale_point(ya, side)
            xb, zb = gunwale_point(yb, side)
            loc = ((xa + xb) / 2.0, (ya + yb) / 2.0, (za + zb) / 2.0 + 0.035)
            color = "bark_dark" if i % 4 == 3 else "bark_light"
            model.add(common.make_box((0.075, yb - ya + 0.02, 0.07), loc=loc, color=color))


def _thwarts(model):
    """Three bench boards with knees under each end, and a small carved notch on the middle one."""
    for y in THWART_Y:
        half = 0.70 * beam_scale(y) * 0.78
        model.add(common.make_box((2 * half, 0.26, 0.04), loc=(0.0, y, 0.28), color="wood_crate"))
        for sign in (-1, 1):
            knee = common.make_box((0.04, 0.04, 0.24), loc=(sign * (half - 0.04), y, 0.19),
                                   color="bark_dark")
            common.transform(knee, rot=(0.0, sign * 0.6, 0.0))
            model.add(knee)
    model.add(common.make_box((0.10, 0.10, 0.012), loc=(0.25, 0.0, 0.305), color="bark_dark"))


def _stern_sheet(model):
    """Back bench across the stern, with a coil of old rope on it."""
    half = 0.70 * beam_scale(STERN_SHEET_Y) * 0.78
    model.add(common.make_box((2 * half, 0.24, 0.035), loc=(0.0, STERN_SHEET_Y, 0.30), color="wood_crate"))
    for k in range(3):
        coil = common.make_frustum(0.12, 0.12, 0.32 + k * 0.03, 0.35 + k * 0.03, segments=8,
                                   center=(0.2, STERN_SHEET_Y), color="dirt")
        model.add(coil)


def _oarlocks(model):
    """Two pairs of wooden rowlocks: a post and a forked top on each gunwale."""
    for y in ROWLOCK_Y:
        for side in (1, -1):
            x, z = gunwale_point(y, side)
            px = x + side * 0.02  # x is already signed (port is negative)
            model.add(common.make_box((0.035, 0.05, 0.12), loc=(px, y, z + 0.06), color="bark_dark"))
            model.add(common.make_box((0.02, 0.07, 0.03), loc=(px, y, z + 0.14), color="bark_dark"))


def _fittings(model):
    """Things on the boat: a tin bucket, a line, a dented can, a wet rag, paint flakes and rust."""
    fore = THWART_Y[-1]
    model.add(common.make_frustum(0.11, 0.13, 0.30, 0.50, segments=8, center=(-0.22, fore), color="metal"))
    model.add(common.make_frustum(0.105, 0.112, 0.30, 0.33, segments=8, center=(-0.22, fore), color="rust"))
    model.add(common.make_box((0.22, 0.012, 0.012), loc=(-0.22, fore, 0.52), color="bark_dark"))
    model.add(common.make_frustum(0.016, 0.016, 0.04, 0.50, segments=5, center=(0.0, 1.86), color="dirt"))
    model.add(common.make_frustum(0.035, 0.035, -0.175, -0.085, segments=8, center=(0.2, -0.45),
                                  color="rock_mid"))
    model.add(common.make_box((0.13, 0.10, 0.015), loc=(-0.15, -0.5, -0.165), color="cloth_olive"))
    for y in (-1.2, -0.3, 0.3, 1.1):
        for side in (1, -1):
            x, z = ring(y)[2] if side > 0 else ring(y)[7]
            x = side * (abs(x) + 0.01)
            model.add(common.make_box((0.012, 0.10, 0.08), loc=(x, y, z), color="bark_light"))
    for y in (-1.2, -0.6, 0.0, 0.6, 1.2):
        for side in (1, -1):
            pts = ring(y)
            x, z = pts[1] if side > 0 else pts[8]
            x = side * (abs(x) + 0.012)
            model.add(common.make_box((0.016, 0.016, 0.016), loc=(x, y, z + 0.02), color="metal"))
            x2, z2 = pts[2] if side > 0 else pts[7]
            x2 = side * (abs(x2) + 0.012)
            model.add(common.make_box((0.016, 0.016, 0.016), loc=(x2, y, z2 + 0.02), color="metal"))
    model.add(common.make_box((0.10, 0.04, 0.10), loc=(0.2, -1.84, -0.05), color="bark_dark"))


def _stem_and_stern(model):
    model.add(common.make_box((0.07, 0.12, 0.80), loc=(0.0, 1.80, 0.12), color="bark_dark"))
    model.add(common.make_box((0.80, 0.07, 0.07), loc=(0.0, -1.80, 0.55), color="bark_dark"))


def build(model):
    _hull(model)
    _keel(model)
    _floor(model)
    _rails(model)
    _thwarts(model)
    _stern_sheet(model)
    _oarlocks(model)
    _fittings(model)
    _stem_and_stern(model)


def make():
    """Builds, exports and renders the boat: 3/4 view and top (by run_model), then side and bow views."""
    ok = common.run_model(NAME, CATEGORY, BUDGET, build, grip=(0.0, 0.0, 0.0), top_preview=True)
    obj = bpy.data.objects.get(NAME)
    if obj is not None:
        obj.hide_render = False
        common.render_preview(NAME + "_side", obj, view=(1.0, 0.0, 0.12))
        common.render_preview(NAME + "_bow", obj, view=(0.0, 1.0, 0.25))
    return ok


if __name__ == "__main__":
    sys.exit(0 if make() else 1)
