"""Shared helpers for the two camp pens (camp_stable and camp_kennel).

Model frame: Z is up, +Y is the front (the pen gap faces it), the pen is centred on (0, 0).
Every part is listed ONCE in a list of tuples, and that same list makes the visual and the
colliders, so the two can never disagree:
    (name, lo, hi, color, mode)   mode: "vis" (visual box), "both" (visual + collider),
                                  "col" (collider only, for long fence runs)
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import kit  # noqa: E402

POST_W = 0.14
RAIL_T = 0.08


def part(name, lo, hi, color, mode="vis"):
    return (name, tuple(lo), tuple(hi), color, mode)


def _span(axis, fixed, t_lo, t_hi, z_lo, z_hi, thick):
    """A box running along `axis` (0 = X, 1 = Y) from t_lo to t_hi, at `fixed` on the other axis."""
    if axis == 0:
        return (t_lo, fixed - thick / 2, z_lo), (t_hi, fixed + thick / 2, z_hi)
    return (fixed - thick / 2, t_lo, z_lo), (fixed + thick / 2, t_hi, z_hi)


def fence_run(prefix, a, b, height, rails=(0.35, 0.75, 1.15), step=2.2,
              post_color="bark_dark", rail_color="bark_light"):
    """Posts, rails and one collider for an axis-aligned fence run from point a to point b (x, y)."""
    axis = 0 if a[1] == b[1] else 1
    fixed = a[1] if axis == 0 else a[0]
    lo_v, hi_v = sorted([a[axis], b[axis]])
    length = hi_v - lo_v
    count = max(1, round(length / step))
    parts = []
    for i in range(count + 1):
        p = lo_v + length * i / count
        lo, hi = _span(axis, fixed, p - POST_W / 2, p + POST_W / 2, 0.0, height + 0.08, POST_W)
        parts.append(part(f"{prefix}_post_{i}", lo, hi, post_color))
    for k, z in enumerate(rails):
        lo, hi = _span(axis, fixed, lo_v, hi_v, z - RAIL_T / 2, z + RAIL_T / 2, RAIL_T)
        parts.append(part(f"{prefix}_rail_{k}", lo, hi, rail_color))
    lo, hi = _span(axis, fixed, lo_v, hi_v, 0.0, height, RAIL_T)
    parts.append(part(f"{prefix}_wall", lo, hi, rail_color, "col"))
    return parts


def pen_segments(half_x, half_y, gap):
    """The five fence runs of a pen: (name, a, b). One gate gap of `gap` metres sits on the +Y side."""
    x0, x1, y0, y1 = -half_x, half_x, -half_y, half_y
    h = gap / 2
    return [
        ("s", (x0, y0), (x1, y0)),
        ("w", (x0, y0), (x0, y1)),
        ("e", (x1, y0), (x1, y1)),
        ("nl", (x0, y1), (-h, y1)),
        ("nr", (h, y1), (x1, y1)),
    ]


def pen_fence(prefix, half_x, half_y, height, gap, **kw):
    """Posts, rails and colliders for the pen's five fence runs (see pen_segments)."""
    parts = []
    for name, a, b in pen_segments(half_x, half_y, gap):
        parts += fence_run(f"{prefix}_{name}", a, b, height, **kw)
    return parts


def build_parts(model, parts):
    """Adds every part of the list: visual boxes, visual+collider boxes, or collider-only boxes."""
    k = kit.Kit(model)
    for name, lo, hi, color, mode in parts:
        if mode == "both":
            k.solid(lo, hi, color, base=name)
        elif mode == "col":
            k.collider(lo, hi, base=name)
        else:
            k.box(lo, hi, color)
    return k


def preview_view(default):
    """Preview camera direction. Set PEN_PREVIEW_VIEW="x,y,z" to render another side (previews only)."""
    raw = os.environ.get("PEN_PREVIEW_VIEW")
    return tuple(float(v) for v in raw.split(",")) if raw else default


def add_roof(model, ridge, eave, span, width, color, thick=0.12):
    """Sloped roof slab, visual only (no collider: a roof cannot be walked into)."""
    model.add(kit._plane_bm(ridge, eave, span, width, thick, color), roof=True)
