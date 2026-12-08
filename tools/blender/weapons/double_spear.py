"""double_spear: our own ~2.5 m double-bladed spear, a rare collector's find.

A pale silver-grey shaft wrapped in gold spirals, open gold vine-work and a pale
blue gem in a gold diamond setting where each blade meets the shaft. A wide
crescent blade at EACH end, curving opposite ways (S-shape), with a small back
spur hook at its base. Polished silver-white steel with a lighter cutting bevel.
Two-handed, grip at the middle.

Build coordinates: +Y runs along the spear, +Z is up, +X is the blade thickness.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402
from parts import loft_y, prism_yz  # noqa: E402

NAME, CATEGORY, BUDGET = "double_spear", "weapons", 8000
GRIP = (0.0, 0.0, 0.0)  # middle of the shaft, where the hands meet

SHAFT_END = 0.88     # shaft stops just inside the gold cradle
BLADE_BASE = 0.80
BLADE_TIP_Y = 1.24
BLADE_CURVE = 0.28   # how far the crescent sweeps sideways (Z) at the tip
BLADE_WIDE = 0.075  # half width at the blade base: a wide crescent

STEEL = "rock_light"      # bright polished silver
STEEL_EDGE = "white"       # lighter honed bevel
STEEL_DARK = "metal"       # shadowed fuller / small wear
GOLD = "brass"
GOLD_LIGHT = "wheat_gold"
SHAFT = "rock_mid"        # pale silver-grey
GEM = "ice_blue"


# ---------------------------------------------------------------- small helpers

def _tube(bm_rings, color):
    """Joins a list of 4-vertex cross-sections into a closed ribbon and paints it."""
    bm = common.new_bm()
    rings = [[bm.verts.new(p) for p in ring] for ring in bm_rings]
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(4):
            j = (i + 1) % 4
            bm.faces.new([r0[i], r0[j], r1[j], r1[i]])
    common.paint(bm, color)
    return bm


def helix_band(y0, y1, radius, turns, width, thick, steps, color, phase=0.0, handed=1.0):
    """A thin band spiralling around the shaft between y0 and y1."""
    rings = []
    for i in range(steps + 1):
        t = i / steps
        y = y0 + (y1 - y0) * t
        a = phase + handed * 2.0 * math.pi * turns * t
        c, s = math.cos(a), math.sin(a)
        rings.append([
            (radius * c, y - width, radius * s),
            (radius * c, y + width, radius * s),
            ((radius + thick) * c, y + width, (radius + thick) * s),
            ((radius + thick) * c, y - width, (radius + thick) * s),
        ])
    return _tube(rings, color)


def arc_band(y, radius, thick, start, span, width, segs, color):
    """A partial ring (an open C) around the shaft, used for the gold work."""
    rings = []
    for i in range(segs + 1):
        a = start + span * i / segs
        c, s = math.cos(a), math.sin(a)
        rings.append([
            (radius * c, y - width, radius * s),
            (radius * c, y + width, radius * s),
            ((radius + thick) * c, y + width, (radius + thick) * s),
            ((radius + thick) * c, y - width, (radius + thick) * s),
        ])
    return _tube(rings, color)


def _blade_points(sign):
    """(outer, inner) crescents for one end. sign +1 curves up (+Z), -1 mirrors through the centre."""
    outer, inner = [], []
    steps = 26
    for i in range(steps + 1):
        t = i / steps
        y = BLADE_BASE + (BLADE_TIP_Y - BLADE_BASE) * t
        z = BLADE_CURVE * t * t
        w = BLADE_WIDE * (1.0 - t) ** 0.66 + 0.0015
        outer.append((sign * y, sign * (z + w)))
        inner.append((sign * y, sign * (z - w * 0.86)))
    return outer, inner


def blade(sign):
    """One wide crescent: silver body, lighter bevel, fuller, wear and a back spur."""
    outer, inner = _blade_points(sign)
    parts = [prism_yz(outer + list(reversed(inner)), 0.014, STEEL)]

    # Lighter honed cutting bevel along the inner curve, slightly proud of the body.
    steps = len(inner) - 1
    edge_in = []
    for i, (y, z) in enumerate(inner):
        t = i / steps
        edge_in.append((y, z + sign * (0.014 * (1.0 - t) + 0.001)))
    parts.append(prism_yz(inner + list(reversed(edge_in)), 0.016, STEEL_EDGE))

    # Raised centre spine, a touch darker, so the blade reads as polished steel.
    spine = []
    for i in range(steps + 1):
        t = i / steps
        y = BLADE_BASE + (BLADE_TIP_Y - BLADE_BASE) * t
        z = BLADE_CURVE * t * t
        spine.append((sign * y, sign * z))
    for i in range(steps):
        y0, z0 = spine[i]
        y1, z1 = spine[i + 1]
        parts.append(prism_yz([(y0, z0 - 0.003), (y1, z1 - 0.003),
                               (y1, z1 + 0.003), (y0, z0 + 0.003)], 0.0165, STEEL_DARK))

    # Small wear nicks (grey, never black: the blade stays bright). `outer` is already
    # mirrored for the lower blade, so the offsets are mirrored with `sign` too.
    for t, size in ((0.18, 0.008), (0.36, 0.007), (0.55, 0.006), (0.72, 0.005)):
        i = int(t * steps)
        y, z = outer[i]
        nick = [(y - sign * size, z - sign * 0.003),
                (y + sign * size, z - sign * 0.003),
                (y + sign * size * 0.4, z - sign * (0.009 + size)),
                (y - sign * size * 0.5, z - sign * (0.008 + size))]
        parts.append(prism_yz(nick, 0.0155, STEEL_DARK))

    # Back spur hook where the blade meets the gold cradle: a small curling horn.
    # `outer` is already mirrored, so the offsets follow `sign` too.
    y0, z0 = outer[0]
    hook = [(y0 - sign * 0.02, z0 - sign * 0.015), (y0 - sign * 0.055, z0 + sign * 0.005),
            (y0 - sign * 0.075, z0 + sign * 0.035), (y0 - sign * 0.058, z0 + sign * 0.045),
            (y0 - sign * 0.042, z0 + sign * 0.020), (y0 - sign * 0.010, z0 + sign * 0.002)]
    parts.append(prism_yz(hook, 0.012, STEEL_EDGE))
    return parts


def _tendril(sign, phase):
    """One curling gold tendril that cradles the blade base (a claw with gaps between the 4)."""
    rings = []
    steps = 16
    for i in range(steps + 1):
        t = i / steps
        y = sign * (BLADE_BASE - 0.11) + sign * 0.15 * t
        r = 0.016 + 0.040 * math.sin(t * math.pi * 0.92)
        a = phase + 2.4 * t
        c, s = math.cos(a), math.sin(a)
        w = 0.0045 * (1.0 - 0.55 * t)
        h = 0.0050 * (1.0 - 0.35 * t)
        rings.append([
            ((r - w) * c, y - h, (r - w) * s),
            ((r - w) * c, y + h, (r - w) * s),
            ((r + w) * c, y + h, (r + w) * s),
            ((r + w) * c, y - h, (r + w) * s),
        ])
    return _tube(rings, GOLD)


def _diamond_plate(center_y, offset_x):
    """Solid gold rhombus (a diamond setting plate) offset to one side of the gem."""
    pts = [(center_y + 0.058, 0.0), (center_y, 0.078), (center_y - 0.058, 0.0), (center_y, -0.078)]
    bm = prism_yz(pts, 0.006, GOLD)
    common.transform(bm, loc=(offset_x, 0.0, 0.0))
    return bm


def gem_setting(sign):
    """Gold socket, diamond bezel, prongs and the pale blue gem at the blade base."""
    base = sign * BLADE_BASE
    parts = [
        loft_y([(base - sign * 0.040, 0.028), (base - sign * 0.028, 0.038),
                (base + sign * 0.006, 0.034), (base + sign * 0.018, 0.022)], GOLD, segments=10),
        _diamond_plate(base, 0.021),
        _diamond_plate(base, -0.021),
        arc_band(base, 0.030, 0.004, 0.0, 2.0 * math.pi, 0.0035, 18, GOLD_LIGHT),
    ]
    # Four claw prongs folding over the gem from the diamond's points.
    for dy, dz, size in ((0.052, 0.0, (0.020, 0.008, 0.008)),
                         (-0.052, 0.0, (0.020, 0.008, 0.008)),
                         (0.0, 0.070, (0.020, 0.008, 0.008)),
                         (0.0, -0.070, (0.020, 0.008, 0.008))):
        parts.append(common.make_box(size, loc=(0.0, base + dy, dz), color=GOLD_LIGHT))
    # The gem itself, with a small bright highlight.
    parts.append(common.make_icosphere(subdiv=2, radius=(0.026, 0.038, 0.026),
                                       loc=(0.0, base, 0.0), color=GEM))
    parts.append(common.make_icosphere(subdiv=1, radius=(0.009, 0.014, 0.009),
                                       loc=(0.010, base + 0.010, 0.008), color="white"))
    return parts


def filigree(sign):
    """Open gold vine-work between shaft and blade."""
    parts = [_tendril(sign, k * math.pi / 2) for k in range(4)]
    for k in range(4):
        a = k * math.pi / 2 + 0.4
        tip = (0.052 * math.cos(a), sign * (BLADE_BASE + 0.045), 0.052 * math.sin(a))
        parts.append(common.make_icosphere(subdiv=0, radius=(0.007, 0.010, 0.007),
                                           loc=tip, color=GOLD_LIGHT))
    parts.extend(gem_setting(sign))
    return parts


def _wear(model):
    """Subtle scratches and a few worn spots: bright metal, no black."""
    marks = ((0.34, 0.013, 0.5), (0.40, -0.010, -0.4), (0.48, 0.016, 0.9),
             (0.56, -0.011, -0.7), (0.61, 0.014, 0.2), (0.67, 0.017, 0.2),
             (0.72, -0.014, -0.5), (0.77, 0.012, 0.8))
    for sign in (-1.0, 1.0):
        for k, (y, z, rot) in enumerate(marks):
            bm = common.make_box((0.0030, 0.070 - (k % 4) * 0.012, 0.0030),
                                 loc=(0.0, sign * y, sign * z), color=STEEL_DARK)
            common.transform(bm, rot=(0.0, rot, 0.0))
            model.add(bm)
    # Worn spots where the grip and collars rub.
    for y, z in ((0.26, 0.016), (-0.30, -0.015), (0.52, -0.016), (-0.56, 0.014)):
        model.add(common.make_icosphere(subdiv=0, radius=(0.005, 0.009, 0.005),
                                        loc=(0.0, y, z), color=STEEL_DARK))


# ---------------------------------------------------------------- the model

def build(model):
    # Pale silver-grey shaft, dead straight through the middle.
    model.add(loft_y([
        (-SHAFT_END, 0.010), (-0.85, 0.014), (-0.70, 0.015), (-0.45, 0.0155),
        (-0.30, 0.016), (-0.10, 0.0175), (0.0, 0.018), (0.10, 0.0175),
        (0.30, 0.016), (0.45, 0.0155), (0.70, 0.015), (0.85, 0.014), (SHAFT_END, 0.010),
    ], SHAFT, segments=10))

    # Three thin gold bands spiralling the WHOLE shaft, end to end.
    for k in range(3):
        model.add(helix_band(-0.78, 0.78, 0.0185, 5.0, 0.0030, 0.0025, 64, GOLD,
                             phase=k * 2.0 * math.pi / 3.0, handed=1.0))
    # Small gold knots where the bands pass the middle.
    for y in (-0.52, -0.16, 0.20, 0.56):
        model.add(loft_y([(y - 0.006, 0.021), (y + 0.006, 0.021)], GOLD, segments=8))

    # Wrapped middle grip with gold end rings and a fine gold wire.
    model.add(loft_y([(-0.20, 0.0205), (-0.18, 0.0230), (0.18, 0.0230), (0.20, 0.0205)],
                     "leather", segments=12))
    for k in range(10):
        y = -0.17 + k * 0.038
        model.add(loft_y([(y, 0.0240), (y + 0.011, 0.0240)], "bark_light", segments=12))
    model.add(helix_band(-0.18, 0.18, 0.0245, 7.0, 0.0016, 0.0015, 30, GOLD_LIGHT, handed=-1.0))
    for y in (-0.215, 0.215):
        model.add(loft_y([(y - 0.014, 0.0215), (y - 0.004, 0.0230),
                          (y + 0.004, 0.0230), (y + 0.014, 0.0215)], GOLD, segments=12))

    # Each end: gold vine cradle, gem setting, wide crescent blade.
    for sign in (-1.0, 1.0):
        for part in filigree(sign):
            model.add(part)
        for part in blade(sign):
            model.add(part)

    _wear(model)

    # Off-hand grip on the shaft, forward of the main hand.
    model.add_empty("grip_L", (0.0, 0.28, 0.0))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, grip=GRIP) else 1


if __name__ == "__main__":
    sys.exit(main())
