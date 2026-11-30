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


def hull_with_holes(holes, faded=False, rim=True):
    """The rowing hull shell (boat_parts.hull_bm) with the quads in `holes` left open. Unscaled.
    rim=False leaves the top edge open (a broken gunwale: no thin sliver along the top)."""
    bm = common.new_bm()
    outer = bp._grid(bm, inset=False)
    inner = bp._grid(bm, inset=True)
    _shell(bm, outer, +1, holes, faded)
    _shell(bm, inner, -1, holes, faded)
    if rim:
        bp._rim(bm, outer, inner)
    bp._ends(bm, outer, inner)
    return bm


def _sc(sc):
    return sc if sc is not None else (1.0, 1.0, 1.0)


# Cross-sections (outward, up) in metres, swept along the hull curve. Outward is multiplied by the side sign.
RAIL_CROSS = ((0.035, 0.07), (-0.035, 0.07), (-0.035, 0.0), (0.035, 0.0))  # the 7 cm square rail on the gunwale
FENDER_CROSS = ((0.08, 0.03), (-0.01, 0.03), (-0.01, -0.07), (0.08, -0.07))  # black rub rail outside the rail
STRIPE_CROSS = ((0.008, 0.025), (-0.022, 0.025), (-0.022, -0.025), (0.008, -0.025))  # thin painted stripe
BAND_CROSS = ((0.012, 0.07), (-0.02, 0.07), (-0.02, -0.07), (0.012, -0.07))  # 14 cm algae or mud band


def gunwale_at(side):
    """Station -> (x, z) of the gunwale on one side."""
    return lambda y: bp.gunwale_point(y, side)


def ring_at(index):
    """Station -> (x, z) of one hull-profile point (see boat_parts.ring)."""
    return lambda y: bp.ring(y)[index]


def sweep_strip(side, y0, y1, pts_at, cross, color, sc=None):
    """One smooth strip swept along the hull from y0 to y1 (every station in between, so it follows the curve).
    Its ends are flat (a cut or a break). `pts_at(y)` gives the (x, z) of the strip's line, unscaled."""
    sc = _sc(sc)
    ys = sorted({y0, y1} | {s for s in bp.STATIONS if y0 < s < y1})
    bm = common.new_bm()
    rows = []
    for y in ys:
        x, z = pts_at(y)
        cx, cz, cy = x * sc[0], z * sc[2], y * sc[1]
        rows.append([bm.verts.new((cx + side * ox, cy, cz + oz)) for ox, oz in cross])
    bp._sweep(bm, rows, lambda s: color)
    return bm


def rail_strips(side, spans, sc=None, color="bark_light"):
    """The gunwale rail as one strip per kept span (gaps are the broken stretches)."""
    return [sweep_strip(side, y0, y1, gunwale_at(side), RAIL_CROSS, color, sc) for y0, y1 in spans]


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
