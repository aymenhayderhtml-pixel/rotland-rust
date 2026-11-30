"""motor_boat (drivable) and motor_boat_wrecked: a 3.6 m open workboat with an outboard on the transom.

Built on the rowing hull (boat_parts.py, so the seat height matches). Parts: ribs, floor boards, a bow deck
and thwart, a driver seat on a post, a fuel can with a hose, rub rails, a worn waterline stripe, the outboard
(motor_engine.py). The wreck has 14 open quads (a 1.8 m jagged hole, 3 strakes missing), a torn rail, a broken
transom corner, the engine tipped on its clamp with the cowling open, the seat torn loose on the floor, sand and
mud inside, weeds and rust streaks. Every part touches another one (checked with gap_check.py).
Origin: bottom centre of the export. Bow is +Y.
"""
import math  # noqa: F401
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bmesh  # noqa: E402
import bpy  # noqa: E402
from mathutils import Matrix  # noqa: E402
import common  # noqa: E402
import boat_parts as bp  # noqa: E402
import boat_preview  # noqa: E402
import motor_engine as eng  # noqa: E402
import wreck_parts as wp  # noqa: E402

NAME, CATEGORY, BUDGET = "motor_boat", "props", 2500
WRECK_NAME = "motor_boat_wrecked"
SEAT_TOP_Z = 0.30  # rowing thwart top; the driver seat base sits on a post above the floor
DRIVER_Y = -0.45
# new: DECISIONS 2026-11-30 (R50-10: the driver seat top was 0.69 m up, too high for the rig's legs to reach the
# floor; 0.1175 m lower puts the cushion top at 0.5735 m, about 0.48 m above the floor, a normal boat seat height.
# The pelvis then rests on it (about 1 cm gap, R50-10 fix pass).)
DRIVER_SEAT_DROP = 0.1165
CUSHION_FRONT_SLOPE = 0.17  # new: DECISIONS 2026-11-30 (R50-10 fix: front top edge of the cushion slopes down so the thigh's underside clears it)
FLOOR_Z = -0.24  # posts start here: inside the planks, under the inner floor (-0.224 at the centre)
WRECK_ROLL = -0.22  # the wreck lies over with its starboard (holed) side up
WRECK_TILT = -0.30  # the engine hangs off its clamp, tipped about the clamp pivot
# (strake, segment) quads left open in the wreck: a jagged hole on the starboard side, strakes 1-3
WRECK_HOLES = {(1, 3), (1, 4), (1, 5), (1, 6), (2, 3), (2, 4), (2, 5), (2, 6), (2, 7),
               (3, 4), (3, 5), (3, 6), (3, 7), (3, 8)}
BOARD_SPANS = [(-1.7, -1.3), (-1.3, -0.9), (-0.9, -0.5), (-0.5, -0.1), (-0.1, 0.3), (0.3, 0.7), (0.7, 1.1)]
RIB_STATIONS = [-1.5, -0.1, 0.45, 1.05]


def _box(size, loc, color):
    return common.make_box(size, loc=loc, color=color)


def _pedestal(x, y, top, size):
    """A solid post from the hull floor up to `top`."""
    height = top - FLOOR_Z
    return _box((size, size, height), (x, y, FLOOR_Z + height / 2), "wood_crate")


def _cushion(drop):
    """Driver cushion, 0.46 x 0.32 x 0.07 m. Its top falls towards the front edge (CUSHION_FRONT_SLOPE), so the
    thigh's underside, which dips forward of the hips, clears it."""
    bm = common.make_box((0.46, 0.32, 0.07), loc=(0.0, DRIVER_Y - 0.02, SEAT_TOP_Z + 0.035 - drop), color="leather")
    top = SEAT_TOP_Z + 0.035 - drop + 0.035
    for v in bm.verts:
        if v.co.z > top - 0.001 and v.co.y > DRIVER_Y:
            v.co.z -= CUSHION_FRONT_SLOPE * (v.co.y - DRIVER_Y)
    return bm


def _seat():
    """Driver seat: post, base, cushion and backrest. The backrest is behind the driver (stern side, -Y)."""
    drop = DRIVER_SEAT_DROP
    return [_pedestal(0.0, DRIVER_Y, SEAT_TOP_Z - 0.20 - drop, 0.26),
            _box((0.42, 0.34, 0.20), (0.0, DRIVER_Y, SEAT_TOP_Z - 0.10 - drop), "wood_crate"),
            _cushion(drop),
            _box((0.46, 0.06, 0.26), (0.0, DRIVER_Y - 0.20, SEAT_TOP_Z + 0.16 - drop), "leather")]


def _fuel():
    """Red fuel can on a post in the stern, its cap and handle, and a hose running aft to the engine fitting."""
    x, y = -0.30, -1.25
    cap = common.make_frustum(0.03, 0.03, SEAT_TOP_Z + 0.24, SEAT_TOP_Z + 0.27, segments=6,
                              center=(x + 0.05, y), color="gun_black")
    return [_pedestal(x, y, SEAT_TOP_Z, 0.18),
            _box((0.22, 0.30, 0.24), (x, y, SEAT_TOP_Z + 0.12), "red_paint"), cap,
            _box((0.16, 0.02, 0.03), (x, y, SEAT_TOP_Z + 0.29), "gun_black"),
            _box((0.035, 0.56, 0.035), (-0.20, -1.52, 0.40), "gun_black"),  # hose
            _box((0.06, 0.06, 0.06), (-0.20, -1.83, 0.40), "gun_black")]  # fitting on the transom


def _transom_and_cleats():
    return [_box((0.80, 0.05, 0.36), (0.0, -1.78, 0.30), "bark_dark"),
            _box((0.10, 0.06, 0.04), (-0.28, -1.74, 0.50), "metal"),
            _box((0.10, 0.06, 0.04), (0.28, -1.74, 0.50), "metal")]


def _bow_and_deck():
    """Bow thwart, a small bow deck plate, a rope coil on it, a bow cleat and two oarlock brackets."""
    coil = [common.make_frustum(0.10, 0.10, 0.47, 0.52, segments=8, center=(0.0, 1.30), color="wheat_gold"),
            common.make_frustum(0.06, 0.06, 0.52, 0.54, segments=8, center=(0.0, 1.30), color="wheat_gold")]
    oarlocks = [_box((0.10, 0.12, 0.08), (side * 0.61, 0.50, 0.44), "metal") for side in (-1, 1)]
    return ([_box((0.80, 0.20, 0.06), (0.0, 0.90, SEAT_TOP_Z), "wood_crate"),
             _box((0.36, 0.40, 0.04), (0.0, 1.30, 0.45), "wood_crate"),
             _box((0.12, 0.06, 0.04), (0.0, 1.62, 0.52), "metal")] + coil + oarlocks)


def _stripes():
    """Waterline stripe as smooth strips, with worn-away stretches (the gaps are where the paint is gone)."""
    gaps = {1: ((-0.7, -0.4), (0.8, 1.1)), -1: ((-1.0, -0.7), (0.2, 0.5))}
    parts = []
    for side, cuts in gaps.items():
        ends = [-1.6] + [b for cut in cuts for b in cut] + [1.6]
        for y0, y1 in zip(ends[0::2], ends[1::2]):
            parts.append(wp.sweep_strip(side, y0, y1, wp.ring_at(2 if side > 0 else 7), wp.STRIPE_CROSS, "red_paint"))
    return parts


def _interior():
    return (wp.floor_boards(BOARD_SPANS) + wp.ribs(RIB_STATIONS))


def build(model):
    """The working motor boat: a whole hull, full rails, fenders, a stripe and the outboard."""
    parts = [bp.hull_bm(), bp.keel_bm(), bp.rail_bm(1), bp.rail_bm(-1)]
    for side in (1, -1):
        parts.append(wp.sweep_strip(side, -1.5, 1.5, wp.gunwale_at(side), wp.FENDER_CROSS, "gun_black"))
    parts += _stripes()
    parts += [wp.outer_patch(1, -0.4, 0.25, "bark_light"), wp.outer_patch(-1, 0.9, 0.20, "bark_light")]
    parts += _interior() + _seat() + _fuel() + _transom_and_cleats() + _bow_and_deck()
    parts += eng.clamp_parts() + eng.engine_parts(open_cowling=False)
    for bm in parts:
        model.add(bm)


def _tilt(bm):
    """Tips one part about the clamp pivot (the engine hangs off its bracket)."""
    bmesh.ops.rotate(bm, verts=list(bm.verts), cent=(0.0, eng.PIVOT_Y, eng.PIVOT_Z),
                     matrix=Matrix.Rotation(WRECK_TILT, 4, "X"))


def _torn_seat():
    """The driver seat base and cushion torn loose and lying on the floor (rests on the inner keel line)."""
    base = _box((0.42, 0.34, 0.20), (0.0, 0.0, 0.0), "wood_crate")
    cush = _box((0.46, 0.36, 0.07), (0.0, 0.0, 0.135), "leather")
    for bm in (base, cush):
        common.transform(bm, rot=(0.12, 0.0, 0.5), loc=(0.20, -0.70, 0.0))
    low = min(v.co.z for bm in (base, cush) for v in bm.verts)
    for bm in (base, cush):
        bmesh.ops.translate(bm, vec=(0.0, 0.0, wp.inner_floor_z(-0.70) - low), verts=list(bm.verts))
    return [base, cush]


def _wreck_hull():
    """Hull with the holed starboard side, sun-faded strakes, the keel and broken rails."""
    parts = [wp.hull_with_holes(WRECK_HOLES, faded=True, rim=False), bp.keel_bm()]
    parts += wp.rail_strips(1, [(-1.8, -0.9), (0.9, 1.8)], color="bark_dark")
    parts += wp.rail_strips(-1, [(-1.8, -0.2), (0.4, 1.8)])
    for y, side, idx in ((-0.9, 1, 2), (0.9, 1, 3), (-0.3, 1, 1)):  # bent plank ends at the hole edge
        x, z = bp.ring(y)[idx]
        plank = _box((0.03, 0.40, 0.12), (0.0, 0.0, 0.0), "bark_light")
        common.transform(plank, rot=(0.4 if y > 0 else -0.4, 0.0, 0.0), loc=(x + 0.02, y, z))
        parts.append(plank)
    return parts


def _wreck_stern():
    """Broken transom corner: the port top corner is gone, with a splinter hanging at the break."""
    splinter = _box((0.05, 0.05, 0.22), (0.0, 0.0, 0.0), "bark_light")
    common.transform(splinter, rot=(0.0, 0.0, 0.5), loc=(-0.27, -1.80, 0.48))
    return [_box((0.62, 0.05, 0.36), (0.09, -1.78, 0.30), "bark_dark"), splinter]


def _wreck_inside():
    """Floor boards (some gone), stub of the seat post, sand and mud piles, weeds, and ribs showing."""
    parts = _interior_wreck()
    parts.append(_pedestal(0.0, DRIVER_Y, FLOOR_Z + 0.12, 0.26))
    parts += _torn_seat()
    for x, y, color, radii in ((-0.25, -1.3, "sand_light", (0.35, 0.50, 0.08)),
                               (0.25, -0.2, "sand_light", (0.30, 0.40, 0.07)),
                               (0.0, 0.5, "swamp_mud", (0.35, 0.45, 0.09)),
                               (-0.2, -1.0, "swamp_mud", (0.25, 0.35, 0.06))):
        parts.append(wp.mud_pile(x, y, wp.inner_floor_z(y), radii, color=color, seed=len(parts)))
    for x, y, h in ((-0.30, -1.5, 0.22), (0.30, -0.9, 0.25), (-0.10, 0.40, 0.20), (0.15, -1.0, 0.30)):
        parts.append(wp.weed(x, y, wp.inner_floor_z(y), h))
    return parts


def _interior_wreck():
    spans = [span for k, span in enumerate(BOARD_SPANS) if k not in (2, 3)]
    return wp.floor_boards(spans) + wp.ribs(RIB_STATIONS)


def build_wreck(model):
    """The wrecked boat: see the module doc. Everything is built unrolled, then rolled together."""
    parts = _wreck_hull() + _wreck_stern() + _wreck_inside()
    parts += [wp.outer_patch(1, -0.3, 0.25, "rust"), wp.outer_patch(1, 1.2, 0.20, "rust"),
              wp.outer_patch(-1, -1.0, 0.30, "rust")]
    engine = eng.engine_parts(open_cowling=True)
    for bm in engine:
        _tilt(bm)
    parts += engine
    parts += [bm for bm in eng.clamp_parts()]  # the clamp stays on the transom (not tilted)
    for bm in parts:
        common.transform(bm, rot=(0.0, WRECK_ROLL, 0.0))
    for bm in parts:
        model.add(bm)


def _run(name, build_fn):
    ok = common.run_model(name, CATEGORY, BUDGET, build_fn)
    obj = bpy.data.objects.get(name)
    if obj is not None:
        obj.hide_render = False
        boat_preview.render_views(name, obj)
        boat_preview.render_edge(name, obj, 0.9)
    return ok


def make():
    """Builds, exports and renders the motor boat and its wreck variant."""
    ok_a = _run(NAME, build)
    ok_b = _run(WRECK_NAME, build_wreck)
    return ok_a and ok_b


if __name__ == "__main__":
    sys.exit(0 if make() else 1)
