"""Saddle surfaces built ON the horse coat (R52-03).

- blanket: a woven red blanket with cream stripes. Its top is the coat under the saddle (|x| <= 0.20),
  pushed straight up 0.9 cm. Its sides run down the barrel to z = -0.40, so it shows past the flaps.
- seat: the blanket top lifted by a shape: dipped across the middle, a swell in front (horn on it),
  a raised curved cantle behind. Tan leather. It fades to 0 at the blanket edges.
- flap_L / flap_R: tan leather on the barrel sides, pushed 1.8 cm off the coat (on top of the blanket).
  They stop at z = -0.32 and at y -0.28 / 0.24, so the blanket shows 8+ cm beyond them.
- horn: a small tan cone whose base centre is a seat vertex on the swell.
Every surface is made from the horse's own outer triangles, so it follows the barrel exactly.
"""
import math

from mathutils import Vector

import common
from saddle_horse import OFF, to_local
from saddle_shapes import cone, finish

LEATHER = "dog_tan"  # tan saddle leather (readable on bay, chestnut, black and dapple)
BLANKET_RED = "red_paint"
BLANKET_CREAM = "dog_cream"
BLANKET_X = 0.20  # new: DECISIONS 2026-12-02 (R52-03: blanket top half width)
SIDE_X = 0.30  # new: DECISIONS 2026-12-02 (R52-03: blanket side reaches just outside the barrel)
BLANKET_Z_MIN = -0.42  # new: DECISIONS 2026-12-02 (R52-03: blanket hangs 8+ cm below the flaps)
FLAP_Z_MIN = -0.32  # new: DECISIONS 2026-12-02 (R52-03: flaps hang about 0.3 m below the seat)
FLAP_Y_MIN = -0.17  # new: DECISIONS 2026-12-02 (R52-03: flaps end 9 cm short of the blanket at the rear, where the coat ends at y -0.26)
FLAP_Y_MAX = 0.19  # new: DECISIONS 2026-12-02 (R52-03: flaps end 9 cm short of the blanket at the front, where the coat ends at y 0.28)
LY_MIN = -0.38  # new: DECISIONS 2026-12-02 (R52-03: blanket rear edge, behind the cantle)
LY_MAX = 0.32  # new: DECISIONS 2026-12-02 (R52-03: blanket front edge, in front of the swell)
FLAP_OFF = 0.018  # new: DECISIONS 2026-12-02 (R52-03: flaps lie on the blanket, 1.8 cm off the coat)
TOP_NZ = 0.8  # new: DECISIONS 2026-12-02 (R52-03: faces steeper than 37 deg are shoulders, not top)
SURF_TOL = 0.02  # new: DECISIONS 2026-12-02 (R52-03: a face counts as outer coat within 2 cm of the ray hit)
HORN_Y = 0.20  # new: DECISIONS 2026-12-02 (R52-03: horn sits on the swell, 20 cm forward of the joint)
STRIPE_M = 0.07  # new: DECISIONS 2026-12-02 (R52-03: blanket stripe width, front to back)


def seat_lift(lx, ly):
    """Height the seat rises above the blanket at local (lx, ly). Metres; all new."""
    wx = _clamp((BLANKET_X - abs(lx)) / 0.05)
    wy = _clamp((ly - LY_MIN) / 0.04) * _clamp((LY_MAX - ly) / 0.04)
    base = 0.07 + 0.05 * (lx / BLANKET_X) ** 2  # dipped in the middle: about 5 cm lower than the edges
    swell = 0.05 * math.exp(-((ly - HORN_Y) / 0.07) ** 2)  # raised swell in front
    cantle = 0.13 * _clamp((-0.18 - ly) / 0.10) * (1.0 - 0.3 * (lx / BLANKET_X) ** 2)  # raised curved cantle
    return wx * wy * (base + swell + cantle)


def _clamp(v):
    return max(0.0, min(1.0, v))


def _in_band(c):
    return LY_MIN <= c.y <= LY_MAX


def _is_outer_top(horse, f, c):
    """True when the face is the topmost coat at its spot (the mesh also has inner faces)."""
    top = horse.top_local(c.x, c.y)
    return top is not None and abs(top[0].z - c.z) <= SURF_TOL


def _is_outer_side(horse, c):
    """True when the face is the outermost coat on its side at its height."""
    side = horse.side_x(c.y, c.z, 1.0 if c.x > 0 else -1.0)
    return side is not None and abs(side[0] - c.x) <= SURF_TOL


def _surface(faces, color, lift=False, anchors=None, vertical=False, off=OFF):
    """Builds a painted, triangulated surface from horse faces, each vertex pushed off the coat by `off`."""
    bm = common.new_bm()
    vmap = {}
    for f in faces:
        for v in f.verts:
            if v in vmap:
                continue
            if vertical:  # flat top faces: straight up, so the height above the coat is exactly `off`
                co = to_local(v.co) + Vector((0.0, 0.0, off))
            else:
                co = to_local(v.co + v.normal * off)
            if lift:
                co.z += seat_lift(co.x, co.y)
            vmap[v] = bm.verts.new(co)
            if anchors is not None:
                anchors.append((co.copy(), v.normal.copy()))
        bm.faces.new([vmap[v] for v in f.verts])
    bm.verts.ensure_lookup_table()
    common.paint(bm, color)
    return finish(bm)


def _woven(bm):
    """Red blanket with cream stripes running across it (bands of STRIPE_M, every third band cream)."""
    cream = [f for f in bm.faces if int(math.floor((f.calc_center_median().y - LY_MIN) / STRIPE_M)) % 3 == 0]
    common.paint_faces(bm, cream, BLANKET_CREAM)
    return bm


def _classify(horse):
    top, side, flap_l, flap_r = [], [], [], []
    for f, c in horse.faces_local():
        if not _in_band(c):
            continue
        if abs(c.x) <= BLANKET_X and f.normal.z > TOP_NZ and _is_outer_top(horse, f, c):
            top.append(f)
        elif abs(c.x) <= SIDE_X and c.z >= BLANKET_Z_MIN and f.normal.x * c.x > 0 and _is_outer_side(horse, c):
            side.append(f)
            if c.z >= FLAP_Z_MIN and FLAP_Y_MIN <= c.y <= FLAP_Y_MAX and abs(c.x) <= SIDE_X:
                (flap_l if c.x < 0 else flap_r).append(f)
    return top, side, flap_l, flap_r


def build_surfaces(horse):
    """Returns the blanket, seat, horn, flaps and the flap anchors (position, normal) for the straps."""
    top, side, flap_l, flap_r = _classify(horse)
    anchors_l, anchors_r = [], []
    blanket_top = _surface(top, BLANKET_RED, vertical=True)
    blanket_side = _surface(side, BLANKET_RED)
    blanket = finish(common.combine([blanket_top, blanket_side]))
    _woven(blanket)
    out = {
        "blanket": blanket,
        "seat": _surface(top, LEATHER, lift=True, vertical=True),
        "flap_L": _surface(flap_l, LEATHER, anchors=anchors_l, off=FLAP_OFF),
        "flap_R": _surface(flap_r, LEATHER, anchors=anchors_r, off=FLAP_OFF),
        "anchors_L": anchors_l,
        "anchors_R": anchors_r,
    }
    base = _horn_base(out["seat"])
    out["horn"] = cone(base, 0.06, 0.022, LEATHER)
    out["horn_base"] = base
    return out


def _horn_base(seat_bm):
    """The seat vertex nearest the swell centre (x = 0, y = HORN_Y); the highest of equal picks."""
    best = None
    for v in seat_bm.verts:
        p = v.co
        key = (round(p.x * p.x + (p.y - HORN_Y) ** 2, 4), -p.z)
        if best is None or key < best[0]:
            best = (key, p.copy())
    return best[1]
