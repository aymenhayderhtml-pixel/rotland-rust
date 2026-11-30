"""Shared boat pieces for the R50 boat models: a hull shell with holes, rail, fender and stripe pieces,
ribs, floor boards, mud, weeds, rust streaks and rest helpers.

Coordinates are build metres (bow +Y, Z up). Functions that take `sc` map station coordinates
(unscaled rowing-hull metres) to the scaled model: x * sc[0], y * sc[1], z * sc[2].
Strake segments: starboard 1-3, port 5-7 (segment 4 is the open top, keel segments 0 and 8).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bmesh  # noqa: E402
from mathutils import Vector  # noqa: E402
import common  # noqa: E402
import boat_parts as bp  # noqa: E402

RAIL_PIECE = 0.07  # the rail bar is 7 cm square (same as boat_parts.RAIL_HALF * 2)


def _shell(bm, grid, sign, holes, faded):
    """Side surface of one shell, skipping the quads listed in `holes` ((strake, segment) pairs)."""
    n = len(grid[0])
    for s in range(len(grid) - 1):
        for i in range(n):
            if i == bp.GUNWALE_SEG or (i, s) in holes:
                continue
            j = (i + 1) % n
            corners = [grid[s][i], grid[s][j], grid[s + 1][j], grid[s + 1][i]]
            mid = sum((v.co for v in corners), Vector()) / 4.0
            if sign > 0:
                color = bp.SEG_COLORS[i]
                if faded and 0 < i < 8:
                    color = "wood_crate"  # sun-faded strakes
            else:
                color = "bark_dark"
            bp._quad(bm, corners, bp._radial(mid, sign), color)


def hull_with_holes(holes, faded=False):
    """The rowing hull shell (boat_parts.hull_bm) with the quads in `holes` left open. Unscaled."""
    bm = common.new_bm()
    outer = bp._grid(bm, inset=False)
    inner = bp._grid(bm, inset=True)
    _shell(bm, outer, +1, holes, faded)
    _shell(bm, inner, -1, holes, faded)
    bp._rim(bm, outer, inner)
    bp._ends(bm, outer, inner)
    return bm


def _sc(sc):
    return sc if sc is not None else (1.0, 1.0, 1.0)


def rail_pieces(side, y0, y1, sc=None, step=0.30, color="bark_light"):
    """Gunwale rail from y0 to y1 in short bars (a missing stretch is a broken rail). Each bar sits on the gunwale."""
    sc = _sc(sc)
    out = []
    y = y0
    while y < y1 - 1e-6:
        y2 = min(y + step, y1)
        ym = (y + y2) / 2
        x, z = bp.gunwale_point(ym, side)
        out.append(common.make_box((RAIL_PIECE * sc[0], (y2 - y + 0.01) * sc[1], RAIL_PIECE * sc[2]),
                                   loc=(x * sc[0], ym * sc[1], (z + RAIL_PIECE / 2) * sc[2]), color=color))
        y = y2
    return out


def fender_pieces(side, y0, y1, sc=None, step=0.30):
    """Black rubber rub rail on the outside of the gunwale, in pieces (touches the rail and the hull)."""
    sc = _sc(sc)
    out = []
    y = y0
    while y < y1 - 1e-6:
        y2 = min(y + step, y1)
        ym = (y + y2) / 2
        x, z = bp.gunwale_point(ym, side)
        out.append(common.make_box((0.09 * sc[0], (y2 - y + 0.01) * sc[1], 0.10 * sc[2]),
                                   loc=((x + side * 0.035) * sc[0], ym * sc[1], (z - 0.02) * sc[2]),
                                   color="gun_black"))
        y = y2
    return out


def stripe_pieces(side, y0, y1, sc=None, step=0.30, skip=(), color="red_paint"):
    """Painted waterline stripe on the outside, in pieces; indices in `skip` are worn away."""
    sc = _sc(sc)
    out = []
    k = 0
    y = y0
    while y < y1 - 1e-6:
        y2 = min(y + step, y1)
        ym = (y + y2) / 2
        if k not in skip:
            x, z = bp.ring(ym)[2 if side > 0 else 7]
            out.append(common.make_box((0.03 * sc[0], (y2 - y + 0.01) * sc[1], 0.05 * sc[2]),
                                       loc=((x + side * 0.005) * sc[0], ym * sc[1], z * sc[2]), color=color))
        y = y2
        k += 1
    return out


def outer_patch(side, y, length, color, sc=None):
    """A patch or streak stuck on the outside of the hull, hanging down from the hull profile at station y.
    Its inner face sits in the planks, so it touches the hull."""
    sc = _sc(sc)
    x, z = bp.ring(y)[3 if side > 0 else 6]
    return common.make_box((0.032 * sc[0], 0.12 * sc[1], length * sc[2]),
                           loc=((x + side * 0.004) * sc[0], y * sc[1], (z - length / 2) * sc[2]), color=color)


def ribs(stations, sc=None, color="bark_light"):
    """Ribs across the inside of the hull at the given stations (frames the hull, shows through holes)."""
    sc = _sc(sc)
    out = []
    for y in stations:
        half = 0.54 * bp.beam_scale(y)
        out.append(common.make_box((2 * half * sc[0], 0.05 * sc[1], 0.10 * sc[2]),
                                   loc=(0.0, y * sc[1], -0.02 * sc[2]), color=color))
    return out


def inner_floor_z(y):
    """Height of the inside floor (the inner keel line) at station y, unscaled."""
    return bp.ring(y)[0][1] + bp.INSET_UP


def floor_boards(spans, sc=None, missing=(), color="wood_crate"):
    """Boards across the inside floor, one per (y0, y1) span; each sits on the inner keel line."""
    sc = _sc(sc)
    out = []
    for k, (y0, y1) in enumerate(spans):
        if k in missing:
            continue
        ym = (y0 + y1) / 2
        hw = min(0.24, 0.42 * bp.beam_scale(ym))
        z = inner_floor_z(ym) + 0.0175
        out.append(common.make_box((2 * hw * sc[0], (y1 - y0) * sc[1], 0.035 * sc[2]),
                                   loc=(0.0, ym * sc[1], z * sc[2]), color=color))
    return out


def mud_pile(x, y, z, radii, color="dirt", seed=0):
    """A flattened lump of sand, mud or silt; its centre sits on z, so half of it is in the planks."""
    return common.make_icosphere(subdiv=1, jitter=0.12, seed=seed, radius=radii, loc=(x, y, z), color=color)


def weed(x, y, z0, height, color="leaf_dark"):
    """A thin weed stalk standing on z0."""
    return common.make_box((0.025, 0.025, height), loc=(x, y, z0 + height / 2), color=color)


def rest_on(bm, z):
    """Moves a bmesh so its lowest point is at height z (it then rests on whatever is at z)."""
    low = min(v.co.z for v in bm.verts)
    bmesh.ops.translate(bm, vec=(0.0, 0.0, z - low), verts=list(bm.verts))
    return bm
