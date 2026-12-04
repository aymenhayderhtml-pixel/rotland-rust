"""settlement_breached: the camp settlement with its base palisade broken open at the two north spots
beside the gate (x = -6 and x = +6, the two 4 m wall sections the camp walls lose when Breached).

Same build as settlement.py (markers, guard posts, buildings, clutter). Only the north palisade differs:
no posts, rails or collider in the two gaps (x = -8..-4 and x = 4..8), snapped stumps at the gap edges,
and fallen, snapped logs and splinters lying on the ground inside and outside the gap. The rest of the
palisade uses the same seed and the same random draws as settlement_parts.palisade, so only the gaps differ.

Used when the camp walls are Breached (data/camp_layout.json `breachedSettlementModel`).
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402
import settlement  # noqa: E402
import settlement_parts as parts  # noqa: E402

NAME, CATEGORY, BUDGET = "settlement_breached", "buildings", 7200
HALF = parts.HALF
GAP_CENTERS = (-6.0, 6.0)  # data: camp_layout.json breachGapCoords
GAP_HALF = 2.0  # half of a 4 m wall section (data: camp_layout.json wallSectionLength)
GAP_SPANS = sorted((c - GAP_HALF, c + GAP_HALF) for c in GAP_CENTERS)  # [(-8, -4), (4, 8)]


def in_gap(x):
    return any(g0 < x < g1 for g0, g1 in GAP_SPANS)


def on_gap_edge(x):
    return any(abs(x - e) < 1e-6 for span in GAP_SPANS for e in span)


def solid_spans(lo, hi):
    """The parts of [lo, hi] that are not inside a gap (sorted, no overlap)."""
    spans, cur = [], lo
    for g0, g1 in GAP_SPANS:
        if g1 <= lo or g0 >= hi:
            continue
        if g0 > cur:
            spans.append((cur, g0))
        cur = max(cur, g1)
    if cur < hi:
        spans.append((cur, hi))
    return spans


def stump(k, rng, x, y):
    """A post snapped off at the gap edge: a short jagged stump."""
    h = rng.uniform(0.9, 1.6)
    k.model.add(common.make_frustum(parts.POST_R, parts.POST_R * 0.7, 0.0, h, segments=6, center=(x, y),
                                    rot_z=rng.uniform(0.0, 1.0), color="bark_light"))


def fallen_logs(k, rng):
    """Snapped logs lying on the ground across and beside each gap, a broken rail and splinters."""
    for c in GAP_CENTERS:
        side = math.copysign(1.0, c)
        # One long log lying along X, pushed out past the wall line
        log = common.make_frustum(0.14, 0.12, 0.0, 4.6, segments=7, color="bark_light")
        common.transform(log, rot=(0.0, math.pi / 2, 0.0), loc=(c - 2.3, HALF + 0.35, 0.14))
        k.model.add(log)
        # A broken piece lying along Y, on the inside of the gap
        piece = common.make_frustum(0.13, 0.11, 0.0, 1.3, segments=7, color="bark_dark")
        common.transform(piece, rot=(math.pi / 2, 0.0, 0.0), loc=(c + 0.6 * side, HALF - 0.1, 0.13))
        k.model.add(piece)
        # A broken rail on the ground, along X
        k.box((c - 1.7, HALF - 0.35, 0.02), (c + 0.9, HALF - 0.22, 0.14), "bark_dark")
        for _ in range(4):  # splinters
            sx = c + rng.uniform(-1.8, 1.8)
            sy = HALF + rng.uniform(-0.8, 0.9)
            k.box((sx - 0.04, sy - 0.04, 0.0), (sx + 0.04, sy + 0.04, rng.uniform(0.06, 0.14)), "bark_light")


def breached_palisade(k):
    """parts.palisade with the north gaps open. Same seed and draw order as the normal palisade."""
    model = k.model
    rng = random.Random(15)
    stump_rng = random.Random(51)
    step = 2 * HALF / 80  # a post every 0.5 m, as in settlement_parts
    xs = [-HALF + i * step for i in range(81)]
    spots = [(x, -HALF) for x in xs]  # south
    spots += [(x, HALF) for x in xs if abs(x) >= parts.JAMB_X + parts.JAMB_R + parts.POST_R]  # north
    spots += [(-HALF, y) for y in xs[1:-1]]  # west
    spots += [(HALF, y) for y in xs[1:-1]]  # east
    for x, y in spots:
        height = rng.uniform(2.85, 3.25)  # drawn even for gap posts, so the rest stays identical
        rot = rng.uniform(0.0, 1.0)
        if y == HALF and in_gap(x):
            continue
        if y == HALF and on_gap_edge(x):
            stump(k, stump_rng, x, y)
            continue
        model.add(common.make_frustum(parts.POST_R, 0.0, 0.0, height, segments=6, center=(x, y),
                                      rot_z=rot, color="bark_light"))
    for jx in (-parts.JAMB_X, parts.JAMB_X):
        model.add(common.make_frustum(parts.JAMB_R, 0.0, 0.0, 3.2, segments=6, center=(jx, HALF - 0.07),
                                      color="bark_dark"))

    for z0 in (0.9, 2.0):  # lashing rails, inside face (north ones cut at the gaps)
        k.box((-HALF, -HALF + 0.2, z0), (HALF, -HALF + 0.3, z0 + 0.1), "bark_dark")  # south
        k.box((-HALF + 0.2, -HALF, z0), (-HALF + 0.3, HALF, z0 + 0.1), "bark_dark")  # west
        k.box((HALF - 0.3, -HALF, z0), (HALF - 0.2, HALF, z0 + 0.1), "bark_dark")  # east
        for a, b in solid_spans(-HALF, -parts.JAMB_X) + solid_spans(parts.JAMB_X, HALF):
            k.box((a, HALF - 0.3, z0), (b, HALF - 0.2, z0 + 0.1), "bark_dark")  # north

    top = parts.WALL_COLLIDER_H
    k.collider((-HALF - 0.2, -HALF - 0.2, 0.0), (HALF + 0.2, -HALF + 0.2, top), base="palisade")
    k.collider((-HALF - 0.2, -HALF - 0.2, 0.0), (-HALF + 0.2, HALF + 0.2, top), base="palisade")
    k.collider((HALF - 0.2, -HALF - 0.2, 0.0), (HALF + 0.2, HALF + 0.2, top), base="palisade")
    # North: the gate and both gaps stay open (no collider in a gap, so players and zombies walk through)
    for lo, hi in ((-HALF - 0.2, -parts.GATE_CLEAR - 0.05), (parts.GATE_CLEAR + 0.05, HALF + 0.2)):
        for a, b in solid_spans(lo, hi):
            k.collider((a, HALF - 0.2, 0.0), (b, HALF + 0.2, top), base="palisade")

    fallen_logs(k, random.Random(52))


def build(model):
    settlement.build(model, palisade_fn=breached_palisade)


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, top_preview=True, view=kit.FRONT_VIEW) else 1


if __name__ == "__main__":
    sys.exit(main())
