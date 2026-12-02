"""Straps, stirrups, studs, fringe, saddlebags and bedroll for the saddle (R52-03 rework).

Every piece starts or ends ON a flap vertex (an anchor), on the coat, or on another piece, so nothing floats.
Saddle-local metres, Blender Z up. Numbers below are new (DECISIONS 2026-12-02, R52-03).
"""
import common
from mathutils import Vector
from saddle_shapes import chain, ellipsoid, finish, ring, ring_points, stick

LEATHER = "dog_tan"  # tan saddle leather
TRIM = "horse_dark"  # dark stitching, girth and fringe
METAL = "metal"
WOOD = "wood_crate"  # light wooden tread
STIRRUP_Y = 0.04  # new: DECISIONS 2026-12-02 (R52-03: stirrups hang at the middle of the flap)
STIRRUP_X = 0.30  # new: DECISIONS 2026-12-02 (R52-03 owner: rider soles at x = +/-0.30, outside the flaps)
TREAD_HALF_Y = 0.06  # new: DECISIONS 2026-12-02 (R52-03: tread 0.12 m wide, rider foot length)
SEAT_EDGE_X = 0.17  # new: DECISIONS 2026-12-02 (R52-03: leather hangs from the seat edge at this x)
STIRRUP_LEATHER_MID_Z = -0.20  # new: DECISIONS 2026-12-02 (R52-03: leather crosses the flap here)
STIRRUP_IRON_Z = -0.58  # new: DECISIONS 2026-12-02 (R52-03: ring centre, tread about 0.61 below the seat joint)
GIRTH_CENTRE = (0.0, -0.02, -0.26)  # new: DECISIONS 2026-12-02 (R52-03: inside the barrel, girth wraps round it)
GIRTH_ANGLES = range(-165, -14, 10)  # new: DECISIONS 2026-12-02 (R52-03: 16 points, left flap to right, under the belly)
GIRTH_OFF = 0.012  # new: DECISIONS 2026-12-02 (R52-03: girth 1.2 cm off the coat)
BAG_Y = -0.46  # new: DECISIONS 2026-12-02 (R52-03: saddlebags sit on the rump behind the cantle)
BAG_X = 0.20  # new: DECISIONS 2026-12-02 (R52-03: saddlebag centre, over the rump at each side)
BEDROLL_Y = -0.40  # new: DECISIONS 2026-12-02 (R52-03: bedroll behind the cantle)


def build_straps(horse, anchors_l, anchors_r, seat_pts):
    """Returns [(label, bmesh)] for every strap piece, in a fixed order."""
    parts = []
    for side, sign, anchors in (("L", -1.0, anchors_l), ("R", 1.0, anchors_r)):
        parts += _stirrup(side, sign, seat_pts, anchors)
        parts.append((f"studs_{side}", _studs(anchors)))
        parts.append((f"fringe_{side}", _fringe(anchors)))
        parts.append((f"stitch_{side}", _stitch(anchors)))
        parts.append((f"bag_{side}", _bag(horse, sign)))
        parts.append((f"bag_strap_{side}", _bag_strap(horse, sign)))
    girth, buckle, ends = _girth(horse, anchors_l, anchors_r)
    parts.append(("girth", girth))
    parts.append(("buckle", buckle))
    parts.append(("girth_keeper_L", ends[0]))
    parts.append(("girth_keeper_R", ends[1]))
    parts.append(("bedroll", _bedroll(horse)))
    return parts


def _stirrup(side, sign, seat_pts, anchors):
    """Leather from the seat edge, over the flap, down to a ring (iron) outside it, with a wooden tread."""
    seat_top = min(seat_pts, key=lambda p: (p.x - sign * SEAT_EDGE_X) ** 2 + (p.y - STIRRUP_Y) ** 2 - 10.0 * p.z)
    flap_mid = min(anchors, key=lambda a: (a[0].y - STIRRUP_Y) ** 2 + (a[0].z - STIRRUP_LEATHER_MID_Z) ** 2)[0]
    centre = (sign * STIRRUP_X, STIRRUP_Y, STIRRUP_IRON_Z)
    radii = (TREAD_HALF_Y + 0.025, 0.028)
    pts = ring_points(centre, radii, "yz", 8)  # pts[2] = top, pts[5] / pts[7] = tread ends
    return [
        (f"stirrup_leather_{side}", chain([seat_top, flap_mid, pts[2]], 0.010, LEATHER)),
        (f"stirrup_iron_{side}", ring(centre, radii, "yz", 8, 0.008, METAL)),
        (f"stirrup_tread_{side}", stick(pts[5], pts[7], 0.02, WOOD)),
    ]


def _girth(horse, anchors_l, anchors_r):
    """Girth under the belly: from the left flap, along the coat underside, to the right flap."""
    coat = horse.cross_section(GIRTH_CENTRE, list(GIRTH_ANGLES), GIRTH_OFF)
    left = min(anchors_l, key=lambda a: (a[0] - coat[0]).length)[0]
    right = min(anchors_r, key=lambda a: (a[0] - coat[-1]).length)[0]
    path = [left] + coat + [right]
    girth = chain(path, 0.010, TRIM)
    buckle = ellipsoid(coat[len(coat) // 2], (0.008, 0.012, 0.008), METAL)
    keepers = [ellipsoid(left, (0.006, 0.006, 0.006), TRIM, bands=2, segs=4),
               ellipsoid(right, (0.006, 0.006, 0.006), TRIM, bands=2, segs=4)]
    return girth, buckle, keepers


def _spread(items, count):
    """`count` items spread evenly across the list (the list order is kept)."""
    if len(items) <= count:
        return list(items)
    step = (len(items) - 1) / (count - 1)
    return [items[round(i * step)] for i in range(count)]


def _studs(anchors):
    """Nine brass studs standing on the flap, centred on anchors (their bottom pole is on the anchor)."""
    band = sorted((a for a in anchors if -0.28 <= a[0].z <= -0.06), key=lambda a: a[0].y)
    bms = []
    for pos, normal in _spread(band, 9):
        bms.append(ellipsoid(tuple(pos + normal * 0.006), (0.006, 0.006, 0.006), "brass", bands=2, segs=4))
    return finish(common.combine(bms))


def _fringe(anchors):
    """Nine rawhide strings hanging from the bottom edge of the flap; each top end is an anchor."""
    edge = sorted((a for a in anchors if a[0].z < -0.26), key=lambda a: a[0].y)
    bars = [stick(pos, pos - Vector((0.0, 0.0, 0.07)), 0.006, TRIM) for pos, _ in _spread(edge, 9)]
    return finish(common.combine(bars))


def _stitch(anchors):
    """A row of stitching across the flap at z = -0.14: a chain through every third anchor."""
    row = sorted((a for a in anchors if abs(a[0].z + 0.14) < 0.02), key=lambda a: a[0].y)
    picked = [pos for pos, _ in row[::3]]
    if len(picked) < 2:
        picked = [pos for pos, _ in row]
    return chain(picked, 0.005, TRIM)


def _shrinkwrap(horse, bm):
    """Pushes every vertex that sits under the coat up onto it (+4 mm), so the piece rests on the horse."""
    for v in bm.verts:
        top = horse.top_z(v.co.x, v.co.y)
        if top is not None and v.co.z < top + 0.004:
            v.co.z = top + 0.004
    bm.normal_update()
    return finish(bm)


def _bag(horse, sign):
    cx, cy = sign * BAG_X, BAG_Y
    top = horse.top_z(cx, cy)
    bm = ellipsoid((cx, cy, top + 0.02), (0.07, 0.10, 0.10), LEATHER)
    return _shrinkwrap(horse, bm)


def _bag_strap(horse, sign):
    """A strap from the back of the seat down over the bag's top pole (both ends on a surface or a pole)."""
    cx, cy = sign * BAG_X, BAG_Y
    top = horse.top_z(cx, cy)
    back_x = sign * 0.14
    back_top = horse.top_z(back_x, -0.34)
    return stick((back_x, -0.34, back_top + 0.004), (cx, cy, top + 0.02 + 0.10), 0.02, TRIM)


def _bedroll(horse):
    top = horse.top_z(0.0, BEDROLL_Y)
    bm = ellipsoid((0.0, BEDROLL_Y, top + 0.07), (0.20, 0.07, 0.07), "cloth_olive")
    return _shrinkwrap(horse, bm)

