"""motor_boat: a small open workboat with an outboard engine on the transom, a fuel can, a tiller and a driver seat.

Uses the same hull, keel and gunwale rails as rowing_boat (boat_parts.py), so the seat height matches:
the driver seat cushion sits on a base whose top is at z = 0.30 (the rowing thwart top).
Origin: bottom centre of the exported model (lowest point = 0). Bow is +Y.
Also builds motor_boat_wrecked: the same boat rolled over with a rail torn off and a broken plank.
Coordinates in this file are build coordinates (hull centre on the waterline); the export shifts them.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bpy  # noqa: E402
import common  # noqa: E402
from boat_parts import STATIONS, beam_scale, hull_bm, keel_bm, rail_bm  # noqa: E402

NAME, CATEGORY, BUDGET = "motor_boat", "props", 2500
WRECK_NAME = "motor_boat_wrecked"
# new: DECISIONS 2026-11-29 (R50 motor boat: same hull and seat height as the rowing boat)
TRANSOM_Y = -1.8
SEAT_TOP_Z = 0.30  # rowing thwart top; the driver seat base sits on it
DRIVER_Y = -0.45
WRECK_ROLL = 0.22  # radians, the wreck lies over on its side
WRECK_DROP = (0.0, 0.0, -0.10)


def _hull(model):
    model.add(hull_bm())
    model.add(keel_bm())
    model.add(rail_bm(1))
    model.add(rail_bm(-1))


FLOOR_Z = -0.24  # inside floor under the seat and the fuel can: the post bottom sits in the planks


def _pedestal(x, y, top, size=0.20):
    """A solid post from the hull floor up to `top`, so the seat or the can stands on the boat."""
    height = top - FLOOR_Z
    return common.make_box((size, size, height), loc=(x, y, FLOOR_Z + height / 2), color="wood_crate")


def _seat(model):
    """Driver seat: a post from the floor, a base, a padded cushion on top and a low backrest."""
    model.add(_pedestal(0.0, DRIVER_Y, SEAT_TOP_Z - 0.20, size=0.26))
    model.add(common.make_box((0.42, 0.34, 0.20), loc=(0.0, DRIVER_Y, SEAT_TOP_Z - 0.10), color="wood_crate"))
    model.add(common.make_box((0.46, 0.36, 0.07), loc=(0.0, DRIVER_Y, SEAT_TOP_Z + 0.035), color="leather"))
    model.add(common.make_box((0.46, 0.06, 0.26), loc=(0.0, DRIVER_Y + 0.20, SEAT_TOP_Z + 0.16),
                              color="leather"))
    for sign in (-1, 1):  # two steel brackets fixing the base to the floor
        model.add(common.make_box((0.04, 0.30, 0.03), loc=(sign * 0.19, DRIVER_Y, SEAT_TOP_Z - 0.19),
                                  color="metal"))


def _fuel_tank(model):
    """A red plastic fuel can on the stern sheet, with a cap and a carry handle."""
    x, y = -0.30, -1.25
    model.add(_pedestal(x, y, SEAT_TOP_Z, size=0.18))
    model.add(common.make_box((0.22, 0.30, 0.24), loc=(x, y, SEAT_TOP_Z + 0.12), color="red_paint"))
    model.add(common.make_frustum(0.03, 0.03, SEAT_TOP_Z + 0.24, SEAT_TOP_Z + 0.27, segments=6,
                                  center=(x + 0.05, y), color="gun_black"))
    model.add(common.make_box((0.16, 0.02, 0.03), loc=(x, y, SEAT_TOP_Z + 0.29), color="gun_black"))


def _engine(model):
    """Outboard on the transom: a clamp bracket, a long lower leg, a cowling (bonnet) and a propeller."""
    cx = 0.0
    # clamp bracket fixed to the transom top
    model.add(common.make_box((0.16, 0.10, 0.18), loc=(cx, TRANSOM_Y - 0.05, 0.50), color="metal"))
    # swivel tube and tilt tube
    model.add(common.make_frustum(0.04, 0.04, 0.22, 0.52, segments=8, center=(cx, TRANSOM_Y - 0.12),
                                  color="metal"))
    # cowling: a rounded bonnet with a darker lower band and a dark seam line
    model.add(common.make_frustum(0.16, 0.19, 0.58, 0.78, segments=10, center=(cx, TRANSOM_Y - 0.20),
                                  color="rust"))
    model.add(common.make_frustum(0.19, 0.17, 0.78, 0.86, segments=10, center=(cx, TRANSOM_Y - 0.20),
                                  color="red_paint"))
    model.add(common.make_box((0.30, 0.02, 0.02), loc=(cx, TRANSOM_Y - 0.37, 0.70), color="gun_black"))
    # lower unit: the long leg with a fin under the hull and a small skeg
    model.add(common.make_box((0.10, 0.14, 0.52), loc=(cx, TRANSOM_Y - 0.26, 0.04), color="rust_dark"))
    model.add(common.make_box((0.04, 0.22, 0.10), loc=(cx, TRANSOM_Y - 0.30, -0.14), color="rust_dark"))
    # propeller: a hub and two blades
    model.add(common.make_frustum(0.03, 0.05, -0.02, 0.02, segments=6, center=(cx, TRANSOM_Y - 0.36),
                                  color="metal"))
    model.add(common.make_box((0.02, 0.02, 0.22), loc=(cx, TRANSOM_Y - 0.36, -0.02), color="metal"))


def _tiller(model):
    """Tiller arm from the engine head forward to a black twist grip, next to the driver."""
    model.add(common.make_box((0.05, 0.55, 0.05), loc=(0.0, TRANSOM_Y + 0.45, 0.84),
                              color="gun_black"))
    model.add(common.make_frustum(0.025, 0.028, 0.0, 0.14, segments=8, center=(0.0, TRANSOM_Y + 0.72),
                                  color="gun_black"))
    model.add(common.make_frustum(0.03, 0.03, 0.80, 0.86, segments=8, center=(0.0, TRANSOM_Y + 0.02),
                                  color="metal"))


def _transom(model):
    """Dark transom board the engine is clamped to, with the stern light on top."""
    model.add(common.make_box((0.80, 0.05, 0.36), loc=(0.0, TRANSOM_Y + 0.02, 0.30), color="bark_dark"))
    model.add(common.make_box((0.06, 0.04, 0.05), loc=(0.30, TRANSOM_Y - 0.02, 0.55), color="brass"))


def _rolled(bm_list, roll, drop):
    """Rolls and drops finished parts together (a rotation about the Y axis, then a drop)."""
    for bm in bm_list:
        common.transform(bm, rot=(0.0, roll, 0.0), loc=drop)
    return bm_list


def _bow_gear(model):
    """Rope coil on the bow deck, a bow cleat, and two oarlock brackets on the gunwales."""
    model.add(common.make_frustum(0.13, 0.13, 0.36, 0.44, segments=8, center=(0.0, 1.25), color="wheat_gold"))
    model.add(common.make_frustum(0.09, 0.09, 0.44, 0.48, segments=8, center=(0.0, 1.25), color="wheat_gold"))
    model.add(common.make_box((0.12, 0.06, 0.04), loc=(0.0, 1.62, 0.52), color="metal"))
    for sign in (-1, 1):
        model.add(common.make_box((0.10, 0.12, 0.08), loc=(sign * 0.61, 0.50, 0.44), color="metal"))


def build(model):
    _hull(model)
    _transom(model)
    _seat(model)
    _fuel_tank(model)
    _engine(model)
    _tiller(model)
    _bow_gear(model)


def build_wreck(model):
    """Same boat, rolled over: the port rail is torn off, a plank is broken loose, a rope trails from the transom."""
    parts = [hull_bm(), keel_bm(), rail_bm(1)]  # the port rail (-1) is missing: it broke away
    parts.append(_pedestal(0.0, DRIVER_Y, SEAT_TOP_Z - 0.20, size=0.26))
    parts.append(common.make_box((0.42, 0.34, 0.20), loc=(0.0, DRIVER_Y, SEAT_TOP_Z - 0.10), color="wood_crate"))
    parts.append(common.make_box((0.46, 0.36, 0.07), loc=(0.0, DRIVER_Y, SEAT_TOP_Z + 0.035), color="leather"))
    parts.append(common.make_box((0.80, 0.05, 0.36), loc=(0.0, TRANSOM_Y + 0.02, 0.30), color="bark_dark"))
    parts.append(common.make_box((0.16, 0.10, 0.18), loc=(0.0, TRANSOM_Y - 0.05, 0.50), color="metal"))
    parts.append(common.make_frustum(0.16, 0.19, 0.58, 0.78, segments=10, center=(0.0, TRANSOM_Y - 0.20),
                                     color="rust"))
    parts.append(common.make_box((0.10, 0.14, 0.52), loc=(0.0, TRANSOM_Y - 0.26, 0.04), color="rust_dark"))
    # stub of the torn port rail, still fixed to the gunwale
    parts.append(common.make_box((0.08, 0.40, 0.08), loc=(-0.66, -0.70, 0.44), color="bark_dark"))
    # a plank broken loose at the starboard side, its end hanging out
    plank = common.make_box((0.10, 0.80, 0.02), color="bark_light")
    common.transform(plank, rot=(0.0, 0.0, 0.35), loc=(0.66, 0.40, 0.34))
    parts.append(plank)
    # a rope from the bow cleat trailing over the side
    rope = common.make_box((0.03, 0.70, 0.03), color="wheat_gold")
    common.transform(rope, rot=(0.0, 0.0, 0.0), loc=(0.0, 1.45, 0.50))
    parts.append(rope)
    for bm in _rolled(parts, WRECK_ROLL, WRECK_DROP):
        model.add(bm)


def _run(name, build_fn):
    ok = common.run_model(name, CATEGORY, BUDGET, build_fn, top_preview=True)
    obj = bpy.data.objects.get(name)
    if obj is not None:
        obj.hide_render = False
        common.render_preview(name + "_side", obj, view=(1.0, 0.0, 0.12))
        common.render_preview(name + "_bow", obj, view=(0.0, 1.0, 0.25))
    return ok


def make():
    """Builds, exports and renders the motor boat and its wreck variant."""
    ok_a = _run(NAME, build)
    ok_b = _run(WRECK_NAME, build_wreck)
    return ok_a and ok_b


if __name__ == "__main__":
    sys.exit(0 if make() else 1)
