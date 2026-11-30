"""fishing_boat_wreck: a sunk wooden fishing cutter (about 6 m long, 2.4 m wide), lying over on the lake bed.

Built from the rowing hull (boat_parts.py), stretched to cutter size (SC), with two large holes in the starboard
side, broken rails, a wheelhouse cabin, a deck hatch, a winch, a snapped mast, a net with floats, algae and mud
below the waterline, and rust streaks. It stands tilted: about 15 degrees of list (starboard up) and a small trim
(the stern lower). Origin: bottom centre of the export (lowest point = 0). Bow is +Y.
Colliders: the lower hull (one box) and the wheelhouse (one box). Scratch checks: gap_check.py (touching parts).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bpy  # noqa: E402
import common  # noqa: E402
import boat_parts as bp  # noqa: E402
import boat_preview  # noqa: E402
import fishing_cabin as cab  # noqa: E402
import wreck_parts as wp  # noqa: E402

NAME, CATEGORY, BUDGET = "fishing_boat_wreck", "props", 3500
SC = (1.57, 1.67, 1.30)  # rowing hull (3.6 m, 1.4 m) stretched to a 6.0 m, 2.4 m cutter
ROLL = -0.27  # radians (about 15.5 degrees): starboard up, port side sinks
PITCH = 0.07  # radians (about 4 degrees): the stern is lower
# holes in the starboard strakes (strakes 1-3): segments 2-5 (stations -1.2 to 0.0) and 8-10 (0.6 to 1.5)
HOLE_A = {(i, s) for i in (1, 2, 3) for s in range(2, 6)}
HOLE_B = {(i, s) for i in (1, 2) for s in range(8, 11)}
HOLES = HOLE_A | HOLE_B
RIB_STATIONS = (-1.5, -0.6, 0.3, 1.05)  # unscaled stations of the ribs inside the hull
PORT_GAPS = ((-0.4, 0.2),)  # the port rail is broken here
STBD_RAIL_KEPT = ((-1.8, -1.2), (0.3, 0.6), (1.5, 1.8))  # starboard rail survives only in these stretches


def _hull():
    """Holed shell, keel and broken rails, all stretched to the cutter size."""
    hull = wp.hull_with_holes(HOLES, faded=True)
    keel = bp.keel_bm()
    for bm in (hull, keel):
        common.transform(bm, scale=SC)
    parts = [hull, keel]
    parts += wp.rail_strips(1, list(STBD_RAIL_KEPT), sc=SC)
    parts += wp.rail_strips(-1, [(-1.8, PORT_GAPS[0][0]), (PORT_GAPS[0][1], 1.8)], sc=SC)
    return parts


def _hole_edges():
    """Bent plank ends hanging at the four hole edges (each one is fixed in the strake next to it)."""
    parts = []
    for yu, idx, tilt in ((-1.2, 2, 0.4), (0.0, 2, -0.4), (0.6, 1, 0.4), (1.5, 2, -0.4)):
        x, z = bp.ring(yu)[idx]
        plank = common.make_box((0.04, 0.34 * SC[1], 0.12 * SC[2]), color="bark_light")
        common.transform(plank, rot=(tilt, 0.0, 0.0), loc=(x * SC[0] - 0.03, yu * SC[1], z * SC[2]))
        parts.append(plank)
    return parts


def _deck():
    """Deck boards across the hull at the gunwale height, each as wide as the hull is there."""
    parts = []
    y = -2.9
    while y < 2.4 - 1e-6:
        ym = y + 0.15
        hw = min(0.95, 0.95 * bp.beam_scale(ym / SC[1]))
        parts.append(common.make_box((2 * hw, 0.30, 0.05), loc=(0.0, ym, cab.DECK_Z - 0.025), color="wood_crate"))
        y += 0.30
    return parts


NET_Y = (-2.90, -2.70, -2.50, -2.30, -2.10, -1.95)  # metres along the hull, aft part of the starboard side
NET_FLOAT_Y = (-2.80, -2.55, -2.30, -2.05)  # floats along the lower edge of the net


def _net_profile(y_m):
    """Net cross-section at station y_m (metres): on the deck, over the gunwale, then hanging down the outside of
    the hull 3.5 cm off the planks. Returns the (x, z) points, first on the deck, last at the lower edge."""
    yu = y_m / SC[1]
    xg, zg = bp.gunwale_point(yu, 1)
    pts = [(xg * SC[0] - 0.30, cab.DECK_Z - 0.02), (xg * SC[0], zg * SC[2] + 0.03)]
    for idx in (3, 2):
        x, z = bp.ring(yu)[idx]
        pts.append((x * SC[0] + 0.035, z * SC[2]))
    return pts


def _net():
    """A draped net: one sheet of bent panels from the deck, over the starboard gunwale, down the outside of the
    hull (within 5 cm of it). Floats sit along the lower edge. Nothing sticks straight out."""
    rows = [_net_profile(y) for y in NET_Y]
    bm = common.new_bm()
    grid = [[bm.verts.new((x, y_m, z)) for x, z in row] for row, y_m in zip(rows, NET_Y)]
    for r in range(len(grid) - 1):
        for c in range(len(grid[0]) - 1):
            bm.faces.new([grid[r][c], grid[r][c + 1], grid[r + 1][c + 1], grid[r + 1][c]])
    common.paint(bm, "tarp_blue")
    parts = [bm]
    for y_m in NET_FLOAT_Y:
        row = _net_profile(y_m)
        x, z = row[-1]
        parts.append(common.make_frustum(0.08, 0.08, z - 0.04, z + 0.04, segments=6,
                                         center=(x + 0.02, y_m), color="red_paint"))
    return parts


def _over_hole(yu):
    """True if station yu (unscaled) is inside one of the two starboard holes."""
    return -1.2 <= yu <= 0.0 or 0.6 <= yu <= 1.5


def _waterline_band():
    """A continuous algae band (starboard, at the waterline) and mud band (port, under water) along the hull.
    Smooth strips that follow the hull curve; the starboard band stops at the holes."""
    parts = []
    for side, color in ((1, "grime_green"), (-1, "swamp_mud")):
        spans = [(-3.0, 3.0)]
        if side > 0:
            spans = [(-3.0, -1.2), (0.0, 0.6), (1.5, 3.0)]
        for y0, y1 in spans:
            parts.append(wp.sweep_strip(side, y0 / SC[1], y1 / SC[1], wp.ring_at(2 if side > 0 else 7),
                                        wp.BAND_CROSS, color, sc=SC))
    return parts


def _rust_streaks():
    """Rust streaks running down from the gunwale on the high (starboard) side."""
    return [wp.outer_patch(1, yu, 0.35, "rust", sc=SC) for yu in (-0.9, 0.9)]


def _colliders():
    """Lower hull and wheelhouse boxes (they follow the hull and cabin sizes)."""
    lower = common.make_box((1.6, 5.6, 0.8), loc=(0.0, 0.0, 0.0), color="white")
    cabin = common.make_box((1.6, 1.8, 1.1), loc=(0.0, -0.9, cab.DECK_Z + 0.55), color="white")
    return lower, cabin


def build(model):
    parts = _hull() + _hole_edges() + _deck() + _net() + _waterline_band() + _rust_streaks()
    parts += wp.ribs(RIB_STATIONS, sc=SC)  # ribs show through the two holes
    parts += cab.walls() + cab.door() + cab.roof() + cab.mast_and_boom() + cab.winch_and_gear()
    lower, cabin = _colliders()
    for bm in parts + [lower, cabin]:
        common.transform(bm, rot=(PITCH, ROLL, 0.0))
    for bm in parts:
        model.add(bm)
    model.add_collider("hull", lower)
    model.add_collider("wheelhouse", cabin)


def make():
    """Builds, exports and renders the fishing cutter wreck."""
    ok = common.run_model(NAME, CATEGORY, BUDGET, build)
    obj = bpy.data.objects.get(NAME)
    if obj is not None:
        obj.hide_render = False
        boat_preview.render_views(NAME, obj)
        boat_preview.render_edge(NAME, obj, 1.6)
    return ok


if __name__ == "__main__":
    sys.exit(0 if make() else 1)
