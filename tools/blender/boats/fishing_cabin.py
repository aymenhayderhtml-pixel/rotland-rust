"""Wheelhouse, deck, mast and gear for fishing_boat_wreck, in metres (the hull is scaled to these sizes).

The cabin stands on the deck boards at DECK_Z. Walls are plank columns with window and door openings cut in
them; window frames sit in the openings, a door hangs open from one hinge, the roof is a sagging set of rafters
with boards on top (some boards are missing, so the rafters show). Each piece touches the next one.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)
import bmesh  # noqa: E402
import common  # noqa: E402
import wreck_parts as wp  # noqa: E402

DECK_Z = 0.55  # top of the deck boards (the gunwale height at the cabin)
WALL_TOP = 1.64
XW = 0.80  # half width of the walls (outer face of the plank)
YF, YB = 0.0, -1.80  # front and back faces of the cabin
T = 0.06  # plank thickness
PW = 0.14  # plank width along the wall
RAFTER_X = (-0.72, -0.36, 0.0, 0.36, 0.72)
MISSING_BOARDS = {1, 3}  # roof boards not there: the rafters show through
WINDOW_Z = (0.66, 1.06)


def roof_z(x):
    """Height of the roof at x: it sags, lowest in the middle."""
    return 1.65 - 0.10 * (1.0 - (x / 0.90) ** 2)


def _column_pieces(c0, c1, openings, base, top):
    """Vertical pieces (z0, z1) for one plank column from c0 to c1, cut by the openings (a0, a1, z0, z1)."""
    mid = (c0 + c1) / 2
    hit = [o for o in openings if o[0] < mid < o[1]]
    if not hit:
        return [(base, top)]
    o = hit[0]
    pieces = []
    if o[2] > base:
        pieces.append((base, o[2]))
    if top > o[3]:
        pieces.append((o[3], top))
    return pieces


def _wall(along, pos, lo, hi, openings):
    """A plank wall. along 'x': a wall at y = pos spanning x lo..hi. along 'y': a wall at x = pos."""
    parts = []
    c = lo
    while c < hi - 1e-6:
        c1 = min(c + PW, hi)
        for z0, z1 in _column_pieces(c, c1, openings, DECK_Z - 0.05, WALL_TOP):
            span = c1 - c + 0.005
            cen = (c + c1) / 2
            zc = (z0 + z1) / 2
            if along == "x":
                parts.append(common.make_box((span, T, z1 - z0), loc=(cen, pos, zc), color="wood_crate"))
            else:
                parts.append(common.make_box((T, span, z1 - z0), loc=(pos, cen, zc), color="wood_crate"))
        c = c1
    return parts


def _frame(along, pos, a0, a1, z0, z1, broken=()):
    """Window frame around an opening: jambs, head and sill (a side in `broken` is missing)."""
    depth = 0.07
    parts = []
    am, zm = (a0 + a1) / 2, (z0 + z1) / 2

    def add(a_c, z_c, a_size, z_size, tag):
        if tag in broken:
            return
        if along == "x":
            parts.append(common.make_box((a_size, depth, z_size), loc=(a_c, pos, z_c), color="bark_dark"))
        else:
            parts.append(common.make_box((depth, a_size, z_size), loc=(pos, a_c, z_c), color="bark_dark"))

    add(a0 - 0.02, zm, 0.04, z1 - z0 + 0.08, "left")
    add(a1 + 0.02, zm, 0.04, z1 - z0 + 0.08, "right")
    add(am, z1 + 0.02, a1 - a0 + 0.08, 0.04, "head")
    add(am, z0 - 0.02, a1 - a0 + 0.08, 0.04, "sill")
    return parts


def _glass(along, pos, a0, a1, z0, z1, shards=True):
    """Glass in a window, with a few jagged shards left on the jambs."""
    am, zm = (a0 + a1) / 2, (z0 + z1) / 2
    parts = []
    if along == "x":
        parts.append(common.make_box((a1 - a0, 0.02, z1 - z0), loc=(am, pos - 0.04, zm), color="glass_dark"))
    else:
        parts.append(common.make_box((0.02, a1 - a0, z1 - z0), loc=(pos - 0.04, am, zm), color="glass_dark"))
    if shards:
        for k in range(2):
            a_c = a0 + 0.04 + 0.02 * k
            if along == "x":
                shard = common.make_box((0.03, 0.01, 0.10), color="glass_dark")
                common.transform(shard, rot=(0.0, 0.5, 0.0), loc=(a_c, pos - 0.04, z1 - 0.06))
            else:
                shard = common.make_box((0.01, 0.03, 0.10), color="glass_dark")
                common.transform(shard, rot=(0.5, 0.0, 0.0), loc=(pos - 0.04, a_c, z1 - 0.06))
            parts.append(shard)
    return parts


def walls():
    """Four plank walls with the windows (front x2, port x1, starboard smashed) and the door opening."""
    parts = []
    front_win = [(-0.62, -0.22) + WINDOW_Z + ("w",), (0.22, 0.62) + WINDOW_Z + ("w",)]
    parts += _wall("x", YF - T / 2, -XW, XW, [o[:4] for o in front_win])
    parts += _wall("x", YB + T / 2, -XW, XW, [])
    port_win = [(-0.62, -0.22) + WINDOW_Z]
    parts += _wall("y", -XW, YB, YF, port_win)
    star_openings = [(-1.70, -1.10, DECK_Z, 1.50), (-0.60, -0.20) + WINDOW_Z]
    parts += _wall("y", XW, YB, YF, star_openings)
    for a0, a1 in ((-0.62, -0.22), (0.22, 0.62)):
        parts += _frame("x", YF - 0.03, a0, a1, *WINDOW_Z)
        parts += _glass("x", YF - 0.03, a0, a1, *WINDOW_Z)
    parts += _frame("y", -XW, -0.62, -0.22, *WINDOW_Z)
    parts += _glass("y", -XW, -0.62, -0.22, *WINDOW_Z)
    parts += _frame("y", XW, -0.60, -0.20, *WINDOW_Z, broken=("left", "sill"))  # smashed: only head and one jamb
    return parts


def door():
    """The starboard door, hanging open from its back hinge (it touches the wall at the hinge)."""
    leaf = common.make_box((0.04, 0.60, 0.95), loc=(0.0, 0.30, 0.475), color="pine_dark")
    common.transform(leaf, rot=(0.0, 0.0, -1.2), loc=(XW, -1.70, DECK_Z))
    return [leaf]


def roof():
    """Rafters under sagging roof boards; some boards are missing so the rafters show."""
    parts = []
    for k, x in enumerate(RAFTER_X):
        zr = roof_z(x)
        parts.append(common.make_box((0.06, YF - YB, 0.08), loc=(x, (YF + YB) / 2, zr - 0.04), color="bark_light"))
        if k not in MISSING_BOARDS:
            parts.append(common.make_box((0.30, YF - YB, 0.04), loc=(x, (YF + YB) / 2, zr + 0.02),
                                         color="wood_crate"))
    return parts


def mast_and_boom():
    """Mast on the deck at (0, 0.75), snapped at 2.1 m; the top piece rests on the stub; a boom on the mast."""
    mx, my = 0.0, 0.75
    top_z = DECK_Z + 2.10
    parts = [common.make_frustum(0.07, 0.05, DECK_Z, top_z, segments=8, center=(mx, my), color="bark_light")]
    snapped = common.make_box((0.05, 0.05, 0.90), color="bark_light")
    common.transform(snapped, rot=(0.9, 0.0, 0.0))
    end = min(snapped.verts, key=lambda v: v.co.z)  # the broken end rests on the stub's top centre
    bmesh.ops.translate(snapped, vec=(mx - end.co.x, my - end.co.y, top_z - end.co.z),
                        verts=list(snapped.verts))
    parts.append(snapped)
    parts.append(common.make_box((0.04, 1.20, 0.04), loc=(mx, my + 0.60, DECK_Z + 1.10), color="bark_light"))
    return parts


def winch_and_gear():
    """Winch with a drum and crank, a deck hatch with a frame and lid, and a coil of rope on the deck."""
    parts = [common.make_box((0.36, 0.30, 0.22), loc=(0.40, 0.60, DECK_Z + 0.11), color="metal"),
             common.make_frustum(0.09, 0.09, DECK_Z + 0.22, DECK_Z + 0.30, segments=8, center=(0.40, 0.60),
                                 color="rust"),
             common.make_box((0.04, 0.22, 0.04), loc=(0.60, 0.60, DECK_Z + 0.22), color="metal")]
    hx, hy = -0.40, 0.55
    parts += [common.make_box((0.56, 0.05, 0.06), loc=(hx, hy - 0.275, DECK_Z + 0.03), color="bark_dark"),
              common.make_box((0.56, 0.05, 0.06), loc=(hx, hy + 0.275, DECK_Z + 0.03), color="bark_dark"),
              common.make_box((0.05, 0.50, 0.06), loc=(hx - 0.275, hy, DECK_Z + 0.03), color="bark_dark"),
              common.make_box((0.05, 0.50, 0.06), loc=(hx + 0.275, hy, DECK_Z + 0.03), color="bark_dark"),
              common.make_box((0.46, 0.46, 0.04), loc=(hx, hy, DECK_Z + 0.04), color="wood_crate")]
    parts += [common.make_frustum(0.13, 0.13, DECK_Z, DECK_Z + 0.08, segments=8, center=(-0.30, 0.25),
                                  color="wheat_gold"),
              common.make_frustum(0.09, 0.09, DECK_Z + 0.08, DECK_Z + 0.11, segments=8, center=(-0.30, 0.25),
                                  color="wheat_gold")]
    return parts
