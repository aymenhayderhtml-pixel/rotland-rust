"""fishing_boat_wreck: a half-sunk wooden fishing cutter (about 6 m long, 2.2 m wide) lying over on the lake bed.

Built from the rowing hull (boat_parts.py) stretched to cutter size, then rolled so the port side sinks
into the water. Origin: bottom centre of the export (lowest point = 0). Bow is +Y.
The water surface is at 0.80 m above the lowest point (see Worker notes for the measured waterline).
Broken parts: wheelhouse with a smashed window, snapped mast, torn starboard rail, loose planks, net and floats.
Colliders: three boxes (lower hull, wheelhouse, deck box), not one big box.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bpy  # noqa: E402
import common  # noqa: E402
from boat_parts import hull_bm, keel_bm, rail_bm  # noqa: E402

NAME, CATEGORY, BUDGET = "fishing_boat_wreck", "props", 3500
SCALE = (1.57, 1.67, 1.30)  # rowing hull (3.6 m, 1.4 m) stretched to a 6 m, 2.2 m cutter
ROLL = -0.25  # radians: starboard rises, port side sinks into the water
DECK_Z = 0.56  # gunwale height of the stretched hull, before the roll


def _hull_parts():
    """Stretched hull, keel and the starboard rail only (the port rail is torn off)."""
    parts = [hull_bm(), keel_bm(), rail_bm(1)]
    for bm in parts:
        common.transform(bm, scale=SCALE)
    return parts


def _wheelhouse(model_parts, colliders):
    """Wheelhouse box on the deck, aft of midships, with a broken window and window frames."""
    y0 = -0.9
    body = common.make_box((1.60, 1.70, 1.05), loc=(0.0, y0, DECK_Z + 0.53), color="wood_crate")
    model_parts.append(body)
    colliders.append(common.make_box((1.66, 1.76, 1.10), loc=(0.0, y0, DECK_Z + 0.55), color="white"))
    model_parts.append(common.make_box((1.84, 1.92, 0.08), loc=(0.0, y0, DECK_Z + 1.09), color="rust"))
    # window frames on the bow side (+Y face of the wheelhouse)
    front = y0 + 0.86
    model_parts.append(common.make_box((0.52, 0.04, 0.46), loc=(-0.42, front, DECK_Z + 0.78), color="glass_dark"))
    model_parts.append(common.make_box((0.04, 0.05, 0.50), loc=(-0.64, front + 0.01, DECK_Z + 0.78), color="bark_dark"))
    model_parts.append(common.make_box((0.04, 0.05, 0.50), loc=(-0.20, front + 0.01, DECK_Z + 0.78), color="bark_dark"))
    model_parts.append(common.make_box((0.60, 0.05, 0.04), loc=(-0.42, front + 0.01, DECK_Z + 1.03), color="bark_dark"))
    model_parts.append(common.make_box((0.56, 0.05, 0.04), loc=(-0.42, front + 0.01, DECK_Z + 0.55), color="bark_dark"))
    # the starboard window is smashed: only frame slivers and a shard of glass on the deck
    model_parts.append(common.make_box((0.04, 0.05, 0.50), loc=(0.42, front + 0.01, DECK_Z + 0.78), color="bark_dark"))
    model_parts.append(common.make_box((0.10, 0.03, 0.06), loc=(0.55, front - 0.20, DECK_Z + 0.06),
                                       color="glass_dark"))
    # door, dark and slightly open
    model_parts.append(common.make_box((0.40, 0.04, 0.80), loc=(0.45, y0 - 0.86, DECK_Z + 0.50), color="pine_dark"))


def _mast_and_rigging(model_parts):
    """A wooden mast snapped at 2.1 m, its top hanging off a rope; a rope stay to the bow."""
    model_parts.append(common.make_frustum(0.07, 0.05, DECK_Z, DECK_Z + 2.10, segments=8,
                                           center=(0.0, 0.55), color="bark_light"))
    snapped = common.make_box((0.05, 0.05, 0.85), color="bark_light")
    common.transform(snapped, rot=(0.0, 0.5, 0.0), loc=(0.20, 0.55, DECK_Z + 2.36))
    model_parts.append(snapped)
    model_parts.append(common.make_box((0.04, 1.40, 0.04), loc=(0.0, 1.25, DECK_Z + 1.20), color="wheat_gold"))
    model_parts.append(common.make_box((0.02, 0.90, 0.02), loc=(-0.20, -0.30, DECK_Z + 0.95), color="wheat_gold"))


def _net_and_floats(model_parts):
    """A heap of net on the aft deck, with red floats along its edge and a loose coil of rope."""
    for i in range(6):
        model_parts.append(common.make_box((0.60, 0.03, 0.04), loc=(-0.30, -1.90 + 0.22 * i, DECK_Z + 0.10 + 0.04 * (i % 2)),
                                           color="tarp_blue"))
    for i in range(5):
        model_parts.append(common.make_frustum(0.10, 0.10, DECK_Z + 0.10, DECK_Z + 0.22, segments=6,
                                               center=(-0.62, -2.00 + 0.30 * i), color="red_paint"))
    model_parts.append(common.make_frustum(0.14, 0.14, DECK_Z + 0.02, DECK_Z + 0.16, segments=8,
                                           center=(0.55, 1.20), color="wheat_gold"))


def _winch_and_deck(model_parts):
    """Winch with a drum and a crank handle, two loose deck planks and a bucket."""
    model_parts.append(common.make_box((0.36, 0.30, 0.22), loc=(0.40, 0.60, DECK_Z + 0.11), color="metal"))
    model_parts.append(common.make_frustum(0.09, 0.09, DECK_Z + 0.22, DECK_Z + 0.30, segments=8,
                                           center=(0.40, 0.60), color="rust"))
    model_parts.append(common.make_box((0.04, 0.22, 0.04), loc=(0.62, 0.60, DECK_Z + 0.40), color="metal"))
    model_parts.append(common.make_box((0.10, 0.60, 0.02), loc=(0.85, 0.10, DECK_Z + 0.20), color="bark_light"))
    model_parts.append(common.make_frustum(0.12, 0.10, DECK_Z + 0.00, DECK_Z + 0.22, segments=6,
                                           center=(-0.70, 0.90), color="rust_dark"))


def _broken_rail(model_parts):
    """Stub of the torn port rail, and a broken plank hanging off the starboard side (fixed to the hull)."""
    model_parts.append(common.make_box((0.08, 0.50, 0.08), loc=(-SCALE[0] * 0.70, -0.8, DECK_Z), color="bark_dark"))
    plank = common.make_box((0.05, 0.60, 0.22), color="bark_light")
    common.transform(plank, rot=(0.0, 0.0, 0.25), loc=(SCALE[0] * 0.66, 0.8, 0.08))
    model_parts.append(plank)


def _mud_and_rust(model_parts):
    """Dark mud stuck on the sunk (port) side and along the keel, and rust streaks down the wheelhouse."""
    for y in (-2.1, -0.4, 1.3):
        model_parts.append(common.make_box((0.14, 1.10, 0.30), loc=(-SCALE[0] * 0.62, y, -0.10), color="dirt"))
    model_parts.append(common.make_box((0.80, 2.60, 0.14), loc=(0.0, -0.10, -0.30), color="soot"))
    for x in (-0.55, 0.20, 0.70):
        model_parts.append(common.make_box((0.05, 0.02, 0.36), loc=(x, -0.90 - 0.85, DECK_Z + 0.70),
                                           color="rust"))


def _roll_all(parts, colliders):
    for bm in parts + colliders:
        common.transform(bm, rot=(0.0, ROLL, 0.0))


def build(model):
    parts = _hull_parts()
    colliders = []
    colliders.append(common.make_box((2.6, 5.8, 0.80), loc=(0.0, 0.0, 0.15), color="white"))
    _wheelhouse(parts, colliders)
    _mast_and_rigging(parts)
    _net_and_floats(parts)
    _winch_and_deck(parts)
    _broken_rail(parts)
    _mud_and_rust(parts)
    _roll_all(parts, colliders)
    for bm in parts:
        model.add(bm)
    model.add_collider("hull", colliders[0])
    model.add_collider("wheelhouse", colliders[1])


def make():
    """Builds, exports and renders the fishing cutter wreck."""
    ok = common.run_model(NAME, CATEGORY, BUDGET, build, top_preview=True)
    obj = bpy.data.objects.get(NAME)
    if obj is not None:
        obj.hide_render = False
        common.render_preview(NAME + "_side", obj, view=(1.0, 0.0, 0.12))
        common.render_preview(NAME + "_bow", obj, view=(0.0, 1.0, 0.25))
    return ok


if __name__ == "__main__":
    sys.exit(0 if make() else 1)
