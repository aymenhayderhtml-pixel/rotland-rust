"""double_spear: our own ~2.5 m double-bladed spear, a rare collector's find.

A slim shaft wrapped in twisting metal bands, open filigree and a glowing blue
stone where each blade meets the shaft. A curved crescent blade at EACH end,
curving opposite ways (S-shape). Slightly worn and scratched so it fits a ruined
world. Two-handed, grip at the middle.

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

SHAFT_END = 0.86     # shaft stops just inside the filigree
BLADE_BASE = 0.80
BLADE_TIP_Y = 1.24
BLADE_CURVE = 0.26   # how far the crescent sweeps sideways (Z) at the tip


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
    """A thin metal band spiralling around the shaft between y0 and y1."""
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
    """A partial ring (an open C) around the shaft, used for the filigree."""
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
    steps = 24
    for i in range(steps + 1):
        t = i / steps
        y = BLADE_BASE + (BLADE_TIP_Y - BLADE_BASE) * t
        z = BLADE_CURVE * t * t
        w = 0.055 * (1.0 - t) ** 0.72 + 0.0015
        outer.append((sign * y, sign * (z + w)))
        inner.append((sign * y, sign * (z - w * 0.85)))
    return outer, inner


def blade(sign):
    """One crescent blade: steel body, a bright cutting edge and a few wear nicks."""
    outer, inner = _blade_points(sign)
    body = outer + list(reversed(inner))
    model_parts = [prism_yz(body, 0.012, "metal")]

    # Bright honed cutting edge along the inner curve, slightly proud of the body.
    edge_out = inner
    edge_in = []
    steps = len(inner) - 1
    for i, (y, z) in enumerate(inner):
        t = i / steps
        edge_in.append((y, z + sign * (0.010 * (1.0 - t) + 0.001)))
    model_parts.append(prism_yz(edge_out + list(reversed(edge_in)), 0.014, "rock_light"))

    # Worn nicks: dark slivers bitten out of the back edge.
    for k, (t, size) in enumerate(((0.14, 0.010), (0.30, 0.011), (0.46, 0.009),
                                  (0.60, 0.008), (0.74, 0.006))):
        i = int(t * steps)
        y, z = outer[i]
        nick = [(y - size, z - 0.004), (y + size, z - 0.004),
                (y + size * 0.4, z - 0.012 - size), (y - size * 0.5, z - 0.010 - size)]
        if sign < 0:
            nick = [(-yy, -zz) for yy, zz in nick]
        model_parts.append(prism_yz(nick, 0.0135, "rock_dark"))

    # Fine engraved fuller line down the middle of the blade.
    fuller = []
    for i in range(steps + 1):
        t = i / steps
        y = BLADE_BASE + (BLADE_TIP_Y - BLADE_BASE) * t
        z = BLADE_CURVE * t * t
        fuller.append((sign * y, sign * (z + 0.006)))
    for i in range(steps):
        y0, z0 = fuller[i]
        y1, z1 = fuller[i + 1]
        model_parts.append(prism_yz([(y0, z0 - 0.002), (y1, z1 - 0.002),
                                    (y1, z1 + 0.002), (y0, z0 + 0.002)], 0.0132, "rock_mid"))
    return model_parts


def _scroll(sign, side, reach=1.0, lift=1.0):
    """One open filigree scroll in the YZ plane, flanking the shaft at a blade base."""
    pts_out, pts_in = [], []
    steps = 16
    for i in range(steps + 1):
        t = i / steps
        y = BLADE_BASE - 0.075 * reach + 0.070 * reach * t
        z = side * (0.020 + 0.052 * lift * math.sin(t * math.pi * 0.85))
        curl = 0.016 * t
        pts_out.append((sign * y, sign * (z + 0.006 - curl * 0.4)))
        pts_in.append((sign * (y - 0.008), sign * (z - 0.008 + curl * 0.5)))
    outline = pts_out + list(reversed(pts_in))
    return prism_yz(outline, 0.007, "metal")


def filigree(sign):
    """Open metal cage between shaft and blade: socket, C-rings, scrolls and rivets."""
    parts = []
    base = sign * BLADE_BASE
    # Flared socket that swallows the shaft end.
    parts.append(loft_y([(base - sign * 0.085, 0.024), (base - sign * 0.030, 0.030),
                         (base + sign * 0.010, 0.026), (base + sign * 0.022, 0.018)], "metal"))
    # A dark recessed collar to break up the metal.
    parts.append(loft_y([(base - sign * 0.050, 0.0305), (base - sign * 0.040, 0.0305)], "rock_dark"))
    # Four open C-rings, gaps facing different sides, two widths.
    parts.append(arc_band(base - sign * 0.062, 0.031, 0.005, 0.4, 4.6, 0.0045, 20, "rock_light"))
    parts.append(arc_band(base - sign * 0.020, 0.030, 0.005, -0.6, 4.4, 0.0040, 20, "metal"))
    parts.append(arc_band(base - sign * 0.044, 0.034, 0.004, 1.8, 2.9, 0.0030, 14, "brass"))
    parts.append(arc_band(base - sign * 0.006, 0.028, 0.004, 3.6, 3.1, 0.0030, 14, "rock_dark"))
    # Scrolls: two big in the blade plane, two smaller inner curls.
    parts.append(_scroll(sign, 1.0))
    parts.append(_scroll(sign, -1.0))
    parts.append(_scroll(sign, 1.0, reach=0.55, lift=0.55))
    parts.append(_scroll(sign, -1.0, reach=0.55, lift=0.55))
    # Four side prongs (thin spikes fanning out) with rivet caps.
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        p = common.make_frustum(0.0, 0.009, 0.0, 0.060, segments=6, color="rock_light")
        common.transform(p, rot=(0.0, a, 0.0), loc=(0.014 * math.cos(a), base - sign * 0.030,
                                                    0.014 * math.sin(a)))
        parts.append(p)
    # Rivets around the socket.
    for k in range(8):
        a = k * math.pi / 4
        rivet = common.make_icosphere(subdiv=1, radius=(0.0055, 0.0055, 0.0055),
                                     loc=(0.031 * math.cos(a), base - sign * 0.040, 0.031 * math.sin(a)),
                                     color="brass")
        parts.append(rivet)
    return parts


def _wear(model):
    """Scratches and rust flecks so the spear looks carried through a ruined world."""
    marks = ((0.34, 0.012, 0.5), (0.40, -0.009, -0.4), (0.48, 0.015, 0.9),
             (0.56, -0.010, -0.7), (0.61, 0.013, 0.2), (0.67, 0.016, 0.2),
             (0.72, -0.013, -0.5), (0.77, 0.011, 0.8))
    for sign in (-1.0, 1.0):
        for k, (y, z, rot) in enumerate(marks):
            bm = common.make_box((0.0035, 0.075 - (k % 4) * 0.012, 0.0035),
                                 loc=(0.0, sign * y, sign * z), color="rock_dark")
            common.transform(bm, rot=(0.0, rot, 0.0))
            model.add(bm)
    # Rust flecks on the shaft and grip collars.
    for y, z in ((0.30, 0.017), (-0.44, -0.015), (0.62, -0.018), (-0.66, 0.014),
                 (0.18, -0.016), (-0.12, 0.017), (0.52, 0.016), (-0.55, -0.017)):
        model.add(common.make_icosphere(subdiv=0, radius=(0.006, 0.010, 0.006),
                                        loc=(0.0, y, z), color="rust"))


# ---------------------------------------------------------------- the model

def build(model):
    # Slim tapered shaft, dead straight through the middle.
    model.add(loft_y([
        (-SHAFT_END, 0.010), (-0.85, 0.014), (-0.70, 0.015), (-0.45, 0.0155),
        (-0.30, 0.016), (-0.10, 0.0175), (0.0, 0.018), (0.10, 0.0175),
        (0.30, 0.016), (0.45, 0.0155), (0.70, 0.015), (0.85, 0.014), (SHAFT_END, 0.010),
    ], "gun_black", segments=10))

    # Central leather grip with cord rings and metal collars.
    model.add(loft_y([(-0.20, 0.0205), (-0.18, 0.0225), (0.18, 0.0225), (0.20, 0.0205)],
                     "leather", segments=12))
    for k in range(12):
        y = -0.18 + k * 0.033
        model.add(loft_y([(y, 0.0235), (y + 0.010, 0.0235)], "gun_black", segments=12))
    for y in (-0.215, 0.215):
        model.add(loft_y([(y - 0.012, 0.021), (y + 0.012, 0.021)], "metal", segments=12))

    # Twisting metal bands on both halves of the shaft (crossed double helix).
    for a, b in ((0.24, 0.70), (-0.70, -0.24)):
        model.add(helix_band(a, b, 0.0175, 2.2, 0.0075, 0.0035, 40, "metal", phase=0.0, handed=1.0))
        model.add(helix_band(a, b, 0.0175, 2.2, 0.0060, 0.0030, 40, "rock_light",
                            phase=math.pi, handed=-1.0))
        model.add(helix_band(a + 0.05, b - 0.05, 0.0185, 1.1, 0.0035, 0.0025, 24, "brass",
                            phase=1.2, handed=1.0))
        # Two plain binding rings anchor the spiral section.
        for y in (a + 0.02, b - 0.02):
            model.add(loft_y([(y - 0.006, 0.019), (y + 0.006, 0.019)], "rock_dark", segments=10))

    # Each end: filigree, glowing stone, crescent blade.
    for sign in (-1.0, 1.0):
        for part in filigree(sign):
            model.add(part)
        # Glowing blue stone set where blade and shaft meet (bright blue: no emission in the pipeline).
        model.add(common.make_icosphere(subdiv=2, radius=(0.030, 0.042, 0.030),
                                        loc=(0.0, sign * BLADE_BASE, 0.0), color="water_blue"))
        model.add(common.make_icosphere(subdiv=1, radius=(0.013, 0.018, 0.013),
                                        loc=(0.0, sign * (BLADE_BASE + 0.012), sign * 0.012),
                                        color="ice_blue"))
        for part in blade(sign):
            model.add(part)

    _wear(model)

    # Off-hand grip on the shaft, forward of the main hand.
    model.add_empty("grip_L", (0.0, 0.30, 0.0))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, grip=GRIP) else 1


if __name__ == "__main__":
    sys.exit(main())
