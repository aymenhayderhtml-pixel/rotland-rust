"""Shared helpers for the two camp pens (camp_stable and camp_kennel).

Model frame: Z is up, +Y is the front (the pen gap faces it), the pen is centred on (0, 0).
Every part is listed ONCE in a list of tuples, and that same list makes the visual and the
colliders, so the two can never disagree:
    (name, lo, hi, color, mode)   mode: "vis" (visual box), "both" (visual + collider),
                                  "col" (collider only, for long fence runs)
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
import kit  # noqa: E402
from mathutils import Vector  # noqa: E402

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


def roof_rows(model, ridge, eave, span, width, colors, rows=6, thick=0.07):
    """Roof boards: `rows` plank rows from the ridge down to one eave, alternating colours (visual only)."""
    ridge, eave = Vector(ridge), Vector(eave)
    for i in range(rows):
        a = ridge.lerp(eave, i / rows)
        b = ridge.lerp(eave, min(1.0, (i + 1) / rows + 0.03))
        model.add(kit._plane_bm(a, b, span, width, thick, colors[i % len(colors)]), roof=True)


def ridge_beam(name, ridge, axis, length, color="bark_dark"):
    """Beam along `axis` (0 = X, 1 = Y) through the ridge point: visual only."""
    lo = [ridge[0] - 0.07, ridge[1] - 0.07, ridge[2] - 0.02]
    hi = [ridge[0] + 0.07, ridge[1] + 0.07, ridge[2] + 0.12]
    lo[axis] = ridge[axis] - length / 2
    hi[axis] = ridge[axis] + length / 2
    return part(name, lo, hi, color)


def rafter_tails(prefix, eave, axis, width, step=0.7):
    """Rafter ends sticking out under one eave. `axis` is the eave's run (0 = X, 1 = Y); `eave[axis]` is its centre."""
    other = 1 - axis
    parts = []
    n = max(1, round(width / step))
    for i in range(n + 1):
        p = eave[axis] - width / 2 + width * i / n
        lo = [0.0, 0.0, eave[2] - 0.16]
        hi = [0.0, 0.0, eave[2] + 0.03]
        lo[axis], hi[axis] = p - 0.04, p + 0.04
        lo[other], hi[other] = eave[other] - 0.05, eave[other] + 0.05
        parts.append(part(f"{prefix}_rafter{i}", lo, hi, "bark_dark"))
    return parts


def round_bale(model, name, centre, radius, length, axis=0, color="wheat_gold"):
    """Round hay bale lying along `axis` (0 = X, 1 = Y), with four straps. Visual, plus one box collider."""
    rot = (0.0, math.pi / 2, 0.0) if axis == 0 else (-math.pi / 2, 0.0, 0.0)
    start = list(centre)
    start[axis] -= length / 2
    model.add(_lay(common.make_frustum(radius, radius, 0.0, length, segments=10, color=color), start, rot))
    for j, t in enumerate((0.15, 0.38, 0.62, 0.85)):
        pos = list(start)
        pos[axis] += t * length - 0.015
        model.add(_lay(common.make_frustum(radius + 0.012, radius + 0.012, 0.0, 0.03, segments=10,
                                           color="bark_dark"), pos, rot))
    size = [2 * radius, 2 * radius, 2 * radius]
    size[axis] = length
    model.add_collider(name + "_col", common.make_box(size, loc=centre, color="white"))


def _lay(bm, loc, rot):
    common.transform(bm, loc=loc, rot=rot)
    return bm


# ---- yard ground detail (visual only, no colliders) ----
DIRT_SHADES = ("dirt", "soil_dark", "potato_brown", "swamp_mud")
PEBBLE_SHADES = ("rock_light", "rock_mid", "rock_dark")
GRASS_SHADES = ("grass", "leaf_mid", "crop_green")


def _patches(model, rng, half_x, half_y, count):
    """Flat dirt patches of four earth shades, each a little higher or lower than the next."""
    for i in range(count):
        x = rng.uniform(-half_x + 0.4, half_x - 0.4)
        y = rng.uniform(-half_y + 0.4, half_y - 0.4)
        sx, sy = rng.uniform(0.6, 1.6), rng.uniform(0.5, 1.3)
        z = rng.uniform(0.03, 0.045)
        model.add(common.make_box((sx, sy, 0.02), loc=(x, y, z), color=DIRT_SHADES[i % len(DIRT_SHADES)]))


def _straw(model, rng, half_x, half_y, count):
    """Straw clumps: 5 to 7 thin blades each, lying at random angles, a few lifted at one end."""
    for _ in range(count):
        cx = rng.uniform(-half_x + 0.6, half_x - 0.6)
        cy = rng.uniform(-half_y + 0.6, half_y - 0.6)
        for _ in range(rng.randint(5, 7)):
            length = rng.uniform(0.22, 0.4)
            bm = common.make_box((length, 0.022, 0.018), color="wheat_gold")
            lift = rng.uniform(0.0, 0.06) if rng.random() < 0.3 else 0.0
            common.transform(bm, loc=(cx + rng.uniform(-0.12, 0.12), cy + rng.uniform(-0.12, 0.12),
                                      0.03 + lift),
                             rot=(rng.uniform(-0.2, 0.2), lift * 3, rng.uniform(0.0, math.pi)))
            model.add(bm)


def _pebbles(model, rng, half_x, half_y, count):
    """Small low-poly stones (icosphere, flattened) in three greys."""
    for i in range(count):
        x = rng.uniform(-half_x + 0.3, half_x - 0.3)
        y = rng.uniform(-half_y + 0.3, half_y - 0.3)
        r = rng.uniform(0.05, 0.1)
        model.add(common.make_icosphere(subdiv=0, jitter=0.15, seed=i, radius=(r, r, r * 0.6),
                                        loc=(x, y, r * 0.5), color=PEBBLE_SHADES[i % 3]))


def _marks(model, rng, half_x, half_y, count, kind):
    """Hoof marks (pairs of dark ovals in a line) or paw marks (pad plus four toes)."""
    for _ in range(count):
        x = rng.uniform(-half_x + 0.8, half_x - 0.8)
        y = rng.uniform(-half_y + 0.8, half_y - 0.8)
        angle = rng.uniform(0.0, math.pi)
        for k in range(4 if kind == "hoof" else 1):
            dx, dy = math.cos(angle) * 0.35 * k, math.sin(angle) * 0.35 * k
            if kind == "hoof":
                sx, sy = 0.12, 0.1
                bm = common.make_box((sx, sy, 0.012), color="soil_dark")
                common.transform(bm, loc=(x + dx, y + dy, 0.035), rot=(0.0, 0.0, angle))
                model.add(bm)
            else:
                pad = common.make_box((0.16, 0.14, 0.012), loc=(x, y, 0.035), color="soil_dark")
                model.add(pad)
                for t in range(4):
                    ta = t * math.pi / 2.6 - 0.5
                    toe = common.make_box((0.05, 0.05, 0.012), loc=(x + 0.14 * math.cos(ta),
                                                                     y + 0.14 * math.sin(ta), 0.035),
                                          color="soil_dark")
                    model.add(toe)


def _grass(model, rng, half_x, half_y, gap):
    """Grass tufts (4 blades each) along the inside of the fence, skipping the gate gap."""
    spots = []
    for t in range(-4, 5):
        u = t / 4.0
        spots.append((u * (half_x - 0.45), -half_y + 0.45))
        spots.append((u * (half_x - 0.45), half_y - 0.45))
    for t in range(-2, 3):
        v = t / 2.0
        spots.append((-half_x + 0.45, v * (half_y - 0.45)))
        spots.append((half_x - 0.45, v * (half_y - 0.45)))
    for sx, sy in spots:
        if sy > 0 and abs(sx) < gap / 2 + 0.2:
            continue  # keep the gate gap clear
        for _ in range(4):
            bm = common.make_box((0.03, 0.03, rng.uniform(0.12, 0.22)), color=rng.choice(GRASS_SHADES))
            common.transform(bm, loc=(sx + rng.uniform(-0.1, 0.1), sy + rng.uniform(-0.1, 0.1), 0.0),
                             rot=(rng.uniform(-0.25, 0.25), rng.uniform(-0.25, 0.25), 0.0))
            model.add(bm)


def ground_detail(model, half_x, half_y, gap, marks, seed=7):
    """Adds all yard ground detail for one pen. `marks` is "hoof" or "paw"."""
    rng = random.Random(seed)
    _patches(model, rng, half_x, half_y, 12)
    _straw(model, rng, half_x, half_y, 12)
    _pebbles(model, rng, half_x, half_y, 16)
    _marks(model, rng, half_x, half_y, 3, marks)
    _grass(model, rng, half_x, half_y, gap)
