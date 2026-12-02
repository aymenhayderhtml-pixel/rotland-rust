"""Saddle surfaces built ON the horse coat (R52-03 rework).

- blanket: the top of the coat under the saddle (|x| <= 0.20), pushed 0.9 cm off the coat along each normal.
- seat: the same patch lifted up by a shape: dipped across the middle, a swell in front (horn on it),
  a raised curved cantle behind. It fades to 0 at the blanket edges, so it joins the blanket.
- flap_L / flap_R: the coat sides (0.20 < |x| <= 0.30) from the blanket edge down to z = -0.40 (about 0.3 m
  below the back), pushed 0.9 cm off the coat. They hang down both sides of the barrel.
- horn: a small cone whose base centre is a seat vertex, on the swell.
Every surface is made from the horse's own triangles, so it follows the barrel exactly.
"""
import math

import common
from mathutils import Vector

from saddle_horse import JOINT, OFF, to_local
from saddle_shapes import cone, finish

BLANKET_X = 0.20  # new: DECISIONS 2026-12-02 (R52-03: blanket half width, the saddle tree is about 0.4 m wide)
FLAP_X = 0.30  # new: DECISIONS 2026-12-02 (R52-03: flap outer edge, just outside the barrel)
LY_MIN = -0.38  # new: DECISIONS 2026-12-02 (R52-03: blanket rear edge, behind the cantle)
LY_MAX = 0.32  # new: DECISIONS 2026-12-02 (R52-03: blanket front edge, in front of the swell)
FLAP_Z_MIN = -0.32  # new: DECISIONS 2026-12-02 (R52-03: flaps hang about 0.3 m below the seat, as a western fender)
TOP_NZ = 0.8  # new: DECISIONS 2026-12-02 (R52-03: faces steeper than 37 deg are shoulders, they go to the flaps)
SURF_TOL = 0.02  # new: DECISIONS 2026-12-02 (R52-03: a face counts as outer coat within 2 cm of the ray hit)
HORN_Y = 0.20  # new: DECISIONS 2026-12-02 (R52-03: horn sits on the swell, 20 cm forward of the joint)


def seat_lift(lx, ly):
    """Height the seat rises above the blanket at local (lx, ly). Numbers are metres; all new."""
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
    return all(abs(v.co.x - JOINT.x) <= BLANKET_X + 0.02 for v in f.verts) and top is not None \
        and abs(top[0].z - c.z) <= SURF_TOL


def _is_outer_side(horse, c):
    """True when the face is the outermost coat on its side at its height."""
    side = horse.side_x(c.y, c.z, 1.0 if c.x > 0 else -1.0)
    return side is not None and abs(side[0] - c.x) <= SURF_TOL


def _surface(faces, color, lift=False, anchors=None, vertical=False):
    """Builds a painted, triangulated surface from horse faces, each vertex pushed off the coat by OFF."""
    bm = common.new_bm()
    vmap = {}
    for f in faces:
        for v in f.verts:
            if v in vmap:
                continue
            if vertical:  # flat top faces: straight up, so the height above the coat is exactly OFF
                co = to_local(v.co) + Vector((0.0, 0.0, OFF))
            else:
                co = to_local(v.co + v.normal * OFF)
            if lift:
                co.z += seat_lift(co.x, co.y)
            vmap[v] = bm.verts.new(co)
            if anchors is not None:
                anchors.append((co.copy(), v.normal.copy()))
        bm.faces.new([vmap[v] for v in f.verts])
    bm.verts.ensure_lookup_table()
    common.paint(bm, color)
    return finish(bm)


def build_surfaces(horse):
    """Returns {'blanket', 'seat', 'horn', 'flap_L', 'flap_R', 'anchors_L', 'anchors_R'} (bmeshes unless noted)."""
    blanket, flap_l, flap_r = [], [], []
    for f, c in horse.faces_local():
        if not _in_band(c):
            continue
        if abs(c.x) <= BLANKET_X and f.normal.z > TOP_NZ and _is_outer_top(horse, f, c):
            blanket.append(f)
        elif abs(c.x) <= FLAP_X and c.z >= FLAP_Z_MIN and f.normal.x * c.x > 0 and _is_outer_side(horse, c):
            (flap_l if c.x < 0 else flap_r).append(f)
    anchors_l, anchors_r = [], []
    out = {
        "blanket": _surface(blanket, "shirt_red", vertical=True),
        "seat": _surface(blanket, "leather", lift=True, vertical=True),
        "flap_L": _surface(flap_l, "leather", anchors=anchors_l),
        "flap_R": _surface(flap_r, "leather", anchors=anchors_r),
        "anchors_L": anchors_l,
        "anchors_R": anchors_r,
    }
    base = _horn_base(out["seat"])
    out["horn"] = cone(base, 0.06, 0.022, "leather")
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
