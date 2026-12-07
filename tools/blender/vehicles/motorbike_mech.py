"""Mechanical parts for the Rotland motorbike: frame, exposed engine, fork, bars, exhaust,
chain, fuel can, straps and scrap plates.

The bodywork is open at the bottom, so the engine, round side cover, cylinder and chain are
meant to be seen under the tank; a rusty belly pan sits beneath them.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import bmesh  # noqa: E402
import common  # noqa: E402
import motorbike_geo as geo  # noqa: E402
from motorbike_geo import box, beam, rivet  # noqa: E402


def _bolt(loc, radius=0.008, color="brass", rot=(0.0, 0.0, 0.0)):
    bm = common.make_frustum(radius, radius * 0.7, 0.0, 0.009, segments=6, color=color)
    common.transform(bm, loc=loc, rot=rot)
    return bm


def frame():
    parts = []
    # Steering head and two thick frame tubes running down to the swingarm pivot
    parts.append(beam((0.0, 0.44, 0.82), (0.0, 0.50, 0.92), 0.045, color="gun_black"))
    for sx in (-1, 1):
        parts.append(beam((sx * 0.055, 0.40, 0.84), (sx * 0.100, -0.24, 0.40), 0.028,
                          color="gun_black"))
        parts.append(beam((sx * 0.100, -0.24, 0.40), (sx * 0.100, -0.72, 0.36), 0.028,
                          color="gun_black"))
        # Subframe from the seat area back into the tail
        parts.append(beam((sx * 0.070, -0.36, 0.88), (sx * 0.025, -0.80, 0.93), 0.016,
                          color="gun_black"))
    parts.append(beam((-0.10, -0.24, 0.40), (0.10, -0.24, 0.40), 0.020, color="gun_black"))
    parts.append(beam((-0.10, -0.60, 0.38), (0.10, -0.60, 0.38), 0.016, color="gun_black"))
    # Rear shock with a coiled spring
    parts.append(beam((0.0, -0.34, 0.66), (0.0, -0.54, 0.40), 0.017, color="chrome"))
    for k in range(4):
        spring = common.make_frustum(0.036, 0.036, -0.010, 0.010, segments=8, color="red_paint")
        common.transform(spring, loc=(0.0, -0.52 + k * 0.045, 0.42 + k * 0.045),
                         rot=(0.60, 0.0, 0.0))
        parts.append(spring)
    return parts


def engine(colors):
    parts = []
    trim = colors["trim"]
    # Crankcase and sump (the sump sits behind the belly pan)
    parts.append(box((0.22, 0.30, 0.18), loc=(0.0, -0.02, 0.41), color="metal"))
    parts.append(box((0.16, 0.22, 0.08), loc=(0.0, -0.06, 0.33), color="gun_black"))
    # Big round clutch / engine side cover on the right, with bolts
    cover = common.make_frustum(0.098, 0.088, 0.0, 0.030, segments=12, color="rock_dark")
    common.transform(cover, loc=(0.120, -0.04, 0.41), rot=(0.0, math.pi / 2.0, 0.0))
    parts.append(cover)
    for k in range(6):
        a = 2.0 * math.pi * k / 6.0
        parts.append(_bolt((0.136, -0.04 + math.cos(a) * 0.070, 0.41 + math.sin(a) * 0.070),
                           radius=0.007, rot=(0.0, math.pi / 2.0, 0.0)))
    # Smaller sprocket cover on the chain side
    small = common.make_frustum(0.055, 0.050, 0.0, 0.024, segments=10, color="gun_black")
    common.transform(small, loc=(-0.110, -0.18, 0.38), rot=(0.0, -math.pi / 2.0, 0.0))
    parts.append(small)
    # Angled finned cylinder block peeking up toward the tank
    for k in range(6):
        parts.append(box((0.19 - k * 0.007, 0.13, 0.012),
                         loc=(0.0, 0.10 - k * 0.014, 0.46 + k * 0.030),
                         rot=(-0.55, 0.0, 0.0), color="metal"))
    parts.append(box((0.16, 0.09, 0.045), loc=(0.0, 0.19, 0.64), rot=(-0.55, 0.0, 0.0),
                     color="gun_black"))
    # Spark plug and oil filter
    parts.append(_bolt((0.05, 0.21, 0.66), radius=0.010, color=trim,
                       rot=(-0.55, 0.0, 0.0)))
    oil = common.make_frustum(0.034, 0.034, 0.0, 0.060, segments=8, color="chrome")
    common.transform(oil, loc=(0.0, 0.20, 0.34), rot=(math.pi / 2.0, 0.0, 0.0))
    parts.append(oil)
    # Gearbox / right-side case bolts
    for k in range(3):
        parts.append(_bolt((0.112, -0.12 + k * 0.06, 0.40), radius=0.007,
                           rot=(0.0, math.pi / 2.0, 0.0)))
    # Radiator at the front of the engine
    parts.append(box((0.20, 0.026, 0.16), loc=(0.0, 0.26, 0.52), rot=(-0.20, 0.0, 0.0),
                     color="rock_dark"))
    return parts


def chain(colors):
    """Exposed drive chain on the left, from the gearbox sprocket to the rear wheel."""
    parts = []
    front = common.make_frustum(0.038, 0.038, 0.0, 0.012, segments=8, color="metal")
    common.transform(front, loc=(-0.115, -0.18, 0.38), rot=(0.0, math.pi / 2.0, 0.0))
    parts.append(front)
    rear = common.make_frustum(0.100, 0.100, 0.0, 0.014, segments=12, color="metal")
    common.transform(rear, loc=(-0.115, -0.72, 0.36), rot=(0.0, math.pi / 2.0, 0.0))
    parts.append(rear)
    for k in range(16):
        t = k / 15.0
        y = -0.20 - t * 0.52
        z_upper = 0.38 if k % 2 == 0 else 0.370
        parts.append(box((0.016, 0.030, 0.010), loc=(-0.115, y, z_upper), color="gun_black"))
        parts.append(box((0.016, 0.030, 0.010), loc=(-0.115, y, 0.34 - (z_upper - 0.38) * 0.5),
                         color="metal"))
    # Chain guard
    parts.append(box((0.016, 0.26, 0.040), loc=(-0.130, -0.44, 0.415), rot=(0.10, 0.0, 0.0),
                     color=colors["body"]))
    return parts


def front_end(colors):
    parts = []
    trim = colors["trim"]
    # Straight, thick fork legs on a normal sport-bike rake (about 25 degrees)
    for sx in (-1, 1):
        parts.append(beam((sx * 0.100, 0.460, 0.920), (sx * 0.100, 0.611, 0.600), 0.028,
                          color="chrome"))
        parts.append(beam((sx * 0.100, 0.593, 0.640), (sx * 0.100, 0.720, 0.370), 0.036,
                          color="metal"))
        parts.append(_bolt((sx * 0.100, 0.460, 0.925), radius=0.012, color=trim))
    # Triple clamps across the legs
    parts.append(box((0.24, 0.055, 0.030), loc=(0.0, 0.470, 0.900), rot=(-0.44, 0.0, 0.0),
                     color="metal"))
    parts.append(box((0.22, 0.055, 0.030), loc=(0.0, 0.520, 0.790), rot=(-0.44, 0.0, 0.0),
                     color="metal"))
    parts.append(beam((-0.13, 0.72, 0.33), (0.13, 0.72, 0.33), 0.016, color="chrome"))

    # Low clip-on bars with levers, just behind the screen
    for sx in (-1, 1):
        parts.append(beam((sx * 0.10, 0.34, 0.920), (sx * 0.26, 0.36, 0.925), 0.013,
                          color="gun_black"))
        grip = common.make_frustum(0.020, 0.020, 0.0, 0.070, segments=8, color="leather")
        common.transform(grip, loc=(sx * 0.245, 0.358, 0.925), rot=(0.0, sx * math.pi / 2.0, 0.0))
        parts.append(grip)
        cap = common.make_frustum(0.017, 0.013, 0.0, 0.012, segments=6, color=trim)
        common.transform(cap, loc=(sx * 0.318, 0.358, 0.925), rot=(0.0, sx * math.pi / 2.0, 0.0))
        parts.append(cap)
        # Lever reaching forward, plus its pivot bolt
        parts.append(beam((sx * 0.27, 0.37, 0.922), (sx * 0.23, 0.45, 0.905), 0.006,
                          color="chrome"))
        parts.append(_bolt((sx * 0.275, 0.375, 0.922), radius=0.006, color="chrome",
                           rot=(0.0, 0.0, sx * math.pi / 2.0)))
        # Mirror on a short stalk by the screen
        parts.append(beam((sx * 0.125, 0.44, 0.975), (sx * 0.175, 0.40, 1.015), 0.006,
                          color="gun_black"))
        parts.append(box((0.080, 0.016, 0.045), loc=(sx * 0.185, 0.390, 1.022),
                         rot=(0.0, 0.0, sx * 0.20), color="gun_black"))
        parts.append(box((0.065, 0.008, 0.036), loc=(sx * 0.185, 0.378, 1.022),
                         rot=(0.0, 0.0, sx * 0.20), color="glass_tint"))
    # Instrument pod behind the screen
    parts.append(box((0.120, 0.050, 0.055), loc=(0.0, 0.38, 0.975), rot=(-0.40, 0.0, 0.0),
                     color="gun_black"))
    parts.append(box((0.090, 0.010, 0.036), loc=(0.0, 0.356, 0.992), rot=(-0.40, 0.0, 0.0),
                     color="white"))
    # Front brake caliper and hose
    parts.append(box((0.030, 0.060, 0.095), loc=(0.132, 0.690, 0.430), rot=(0.20, 0.0, 0.0),
                     color="metal"))
    parts.append(box((0.016, 0.040, 0.070), loc=(0.149, 0.690, 0.430), rot=(0.20, 0.0, 0.0),
                     color="red_paint"))
    parts.append(beam((0.10, 0.42, 0.95), (0.14, 0.68, 0.47), 0.005, color="gun_black",
                      segments=4))
    return parts


def exhaust(colors):
    """One big angled silver can from under the engine up toward the rear axle."""
    parts = []
    trim = colors["trim"]
    # Header from the cylinder down and back
    parts.append(beam((0.05, 0.16, 0.36), (0.11, 0.06, 0.28), 0.024, color="metal", segments=8))
    parts.append(beam((0.11, 0.06, 0.28), (0.15, -0.06, 0.28), 0.026, color="metal", segments=8))
    # The can: angled up toward the rear axle
    start = (0.180, 0.10, 0.240)
    end = (0.210, -0.680, 0.460)
    parts.append(beam(start, end, 0.072, color="chrome", segments=14))
    # Dark tip and inner baffle
    tip_dir = (end[0] - start[0], end[1] - start[1], end[2] - start[2])
    tip = (end[0] + tip_dir[0] * 0.04, end[1] + tip_dir[1] * 0.04, end[2] + tip_dir[2] * 0.04)
    parts.append(beam(end, tip, 0.055, color="gun_black", segments=12))
    # Clamp bands around the can
    for t in (0.30, 0.65):
        cx = start[0] + (end[0] - start[0]) * t
        cy = start[1] + (end[1] - start[1]) * t
        cz = start[2] + (end[2] - start[2]) * t
        ring = common.make_frustum(0.078, 0.078, -0.010, 0.010, segments=14, color="gun_black")
        common.transform(ring, loc=(cx, cy, cz), rot=(math.pi / 2.0, 0.0, 0.0))
        parts.append(ring)
        parts.append(_bolt((cx + 0.075, cy, cz), radius=0.007, color=trim,
                           rot=(0.0, math.pi / 2.0, 0.0)))
    # Hanger strap to the subframe
    parts.append(box((0.018, 0.040, 0.20), loc=(0.235, -0.55, 0.55), color="gun_black"))
    return parts


def fuel_can(colors):
    """Small red jerry can strapped on top of the tail."""
    parts = []
    trim = colors["trim"]
    # Can body, handle and cap
    parts.append(box((0.105, 0.085, 0.130), loc=(0.0, -0.62, 1.045), rot=(0.04, 0.0, 0.0),
                     color="red_paint"))
    parts.append(box((0.075, 0.016, 0.036), loc=(0.0, -0.668, 1.115), color="red_paint"))
    cap = common.make_frustum(0.018, 0.014, 0.0, 0.020, segments=6, color=trim)
    common.transform(cap, loc=(0.028, -0.625, 1.100))
    parts.append(cap)
    # Two leather straps wrapping the tail, with buckles
    for y in (-0.585, -0.655):
        parts.append(box((0.120, 0.020, 0.009), loc=(0.0, y, 1.118), color="leather"))
        for sx in (-1, 1):
            parts.append(box((0.009, 0.020, 0.170), loc=(sx * 0.058, y, 1.035), color="leather"))
            parts.append(box((0.011, 0.018, 0.010), loc=(sx * 0.058, y, 0.948), color="brass"))
    return parts


def scrap_plates(colors, wreck=False):
    """Six to eight rusty grey square plates with corner rivets, on the panels at angles."""
    plate_specs = [
        ((0.012, 0.100, 0.080), (0.190, 0.10, 0.700), (0.0, 0.0, 0.15)),
        ((0.012, 0.090, 0.070), (-0.186, 0.02, 0.680), (0.0, 0.0, -0.20)),
        ((0.012, 0.080, 0.070), (0.120, -0.30, 0.700), (0.0, 0.0, 0.25)),
        ((0.010, 0.080, 0.060), (0.148, 0.50, 0.740), (0.10, 0.0, 0.35)),
        ((0.010, 0.070, 0.060), (-0.073, -0.60, 0.830), (0.0, 0.15, 0.30)),
        ((0.100, 0.012, 0.060), (0.100, 0.02, 0.250), (0.0, 0.0, 0.15)),
        ((0.060, 0.060, 0.008), (0.0, -0.36, 0.956), (0.0, 0.0, 0.40)),
    ]
    if wreck:
        plate_specs = plate_specs[::2]
    parts = []
    for size, loc, rot in plate_specs:
        parts.extend(geo.plate(size, loc, rot, "metal", rivets=4,
                               rivet_color=colors["trim"], patch_color=colors["patch"]))
    return parts


def straps(colors):
    parts = []
    # Leather strap wrapping over the tank with a buckle on top
    for y, ztop, zside in ((0.05, 1.030, 0.70), (-0.16, 0.960, 0.72)):
        parts.append(box((0.34, 0.030, 0.010), loc=(0.0, y, ztop), color="leather"))
        for sx in (-1, 1):
            parts.append(box((0.010, 0.030, ztop - zside), loc=(sx * 0.170, y, (ztop + zside) / 2),
                             color="leather"))
    parts.append(box((0.030, 0.034, 0.012), loc=(0.0, 0.05, 1.036), color="brass"))
    # Cable along the right flank, touching the shell
    parts.append(beam((0.10, 0.36, 0.86), (0.17, 0.12, 0.66), 0.005, color="gun_black",
                      segments=4))
    return parts


def finish_details(colors, wreck=False):
    """Real hardware detail: seams, vents, engine fins, bolts, hoses, chain, brake parts."""
    parts = []
    trim = colors["trim"]
    # Panel seam lines on the fairing flanks and tail
    for sx in (-1, 1):
        parts.append(box((0.008, 0.010, 0.22), loc=(sx * 0.168, 0.28, 0.72), color="gun_black"))
        parts.append(box((0.008, 0.18, 0.008), loc=(sx * 0.176, 0.18, 0.86), color="gun_black"))
        parts.append(box((0.007, 0.16, 0.007), loc=(sx * 0.080, -0.50, 0.94), color="gun_black"))
        # Nose vents and tail vents
        for k in range(3):
            parts.append(box((0.010, 0.050, 0.010), loc=(sx * 0.098, 0.62 - k * 0.045, 0.72),
                             rot=(0.25, 0.0, 0.0), color="gun_black"))
            parts.append(box((0.008, 0.030, 0.008), loc=(sx * 0.070, -0.52 - k * 0.050, 0.965),
                             rot=(0.45, 0.0, 0.0), color="gun_black"))
    # Belly-pan edge rivets
    for k in range(7):
        y = 0.20 - k * 0.06
        for sx in (-1, 1):
            parts.append(_bolt((sx * 0.105, y, 0.29), radius=0.006, color=trim,
                               rot=(0.0, sx * math.pi / 2.0, 0.0)))
    # Engine fins, bolts and hoses
    for k in range(6):
        parts.append(box((0.20 - k * 0.007, 0.11, 0.010),
                         loc=(0.0, 0.06 - k * 0.012, 0.50 + k * 0.024),
                         rot=(-0.55, 0.0, 0.0), color="metal"))
    for k in range(6):
        a = 2.0 * math.pi * k / 6.0
        parts.append(_bolt((0.118, -0.02 + math.cos(a) * 0.055, 0.50 + math.sin(a) * 0.055),
                           radius=0.006, rot=(0.0, math.pi / 2.0, 0.0)))
    parts.append(beam((0.04, 0.14, 0.44), (0.10, -0.10, 0.38), 0.007, color="gun_black", segments=4))
    parts.append(beam((-0.04, 0.14, 0.44), (-0.10, -0.10, 0.38), 0.007, color="gun_black", segments=4))
    starter = common.make_frustum(0.030, 0.026, 0.0, 0.055, segments=8, color="chrome")
    common.transform(starter, loc=(0.0, -0.16, 0.34), rot=(math.pi / 2.0, 0.0, 0.0))
    parts.append(starter)
    # More chain links and sprocket teeth
    for k in range(14):
        parts.append(box((0.014, 0.018, 0.009), loc=(-0.115, -0.28 - k * 0.045, 0.375),
                         color="metal"))
        parts.append(box((0.014, 0.018, 0.009), loc=(-0.115, -0.30 - k * 0.045, 0.335),
                         color="gun_black"))
    for k in range(8):
        a = 2.0 * math.pi * (k + 0.25) / 16.0
        parts.append(box((0.012, 0.014, 0.016),
                         loc=(-0.115, -0.72 + math.cos(a) * 0.104, 0.36 + math.sin(a) * 0.104),
                         rot=(0.0, 0.0, a), color="metal"))
    # Exhaust clamp bolts and heat-shield fixings
    for k in range(3):
        parts.append(_bolt((0.29, -0.36 - k * 0.14, 0.32 + k * 0.035), radius=0.006,
                           color=trim, rot=(0.0, math.pi / 2.0, 0.0)))
    # Fork dust seals, axle bolts and brake line clips
    for sx in (-1, 1):
        seal = common.make_frustum(0.040, 0.040, -0.010, 0.010, segments=8, color="gun_black")
        common.transform(seal, loc=(sx * 0.100, 0.585, 0.665), rot=(0.44, 0.0, 0.0))
        parts.append(seal)
        parts.append(_bolt((sx * 0.150, 0.72, 0.33), radius=0.010, color="chrome",
                           rot=(0.0, sx * math.pi / 2.0, 0.0)))
        parts.append(box((0.010, 0.014, 0.024), loc=(sx * 0.166, 0.50, 0.72), color="gun_black"))
    # Seat stitching and piping
    for y in (-0.14, -0.22, -0.30, -0.38):
        parts.append(box((0.19, 0.006, 0.005), loc=(0.0, y, 0.958), color="pants_dark"))
    parts.append(box((0.21, 0.008, 0.006), loc=(0.0, -0.12, 0.952), color="canvas_khaki"))
    # Radiator hoses and cap
    parts.append(beam((0.08, 0.26, 0.44), (0.10, 0.12, 0.40), 0.010, color="gun_black"))
    parts.append(beam((-0.08, 0.26, 0.58), (-0.10, 0.16, 0.60), 0.010, color="gun_black"))
    parts.append(_bolt((0.0, 0.255, 0.60), radius=0.010, color="chrome"))
    # Rear brake caliper and pedal, gear lever
    parts.append(box((0.026, 0.050, 0.070), loc=(-0.120, -0.68, 0.46), color="metal"))
    parts.append(beam((0.16, -0.14, 0.34), (0.22, -0.02, 0.30), 0.007, color="chrome"))
    parts.append(beam((-0.16, -0.14, 0.34), (-0.21, -0.06, 0.31), 0.007, color="chrome"))
    # Grab rail under the tail
    for sx in (-1, 1):
        parts.append(beam((sx * 0.05, -0.44, 0.92), (sx * 0.03, -0.72, 0.945), 0.007,
                          color="metal"))
    # Fuel-can bracket bolts
    for y in (-0.585, -0.655):
        for sx in (-1, 1):
            parts.append(_bolt((sx * 0.058, y, 0.940), radius=0.005, color="brass"))
    # Brake and throttle lines, chain adjusters, plate frame, tank-cap bolts
    parts.append(beam((0.10, 0.38, 0.90), (0.10, 0.18, 0.52), 0.005, color="gun_black", segments=4))
    parts.append(beam((0.08, 0.36, 0.92), (0.02, 0.24, 0.70), 0.005, color="gun_black", segments=4))
    parts.append(beam((-0.08, 0.36, 0.92), (-0.04, 0.24, 0.70), 0.005, color="gun_black", segments=4))
    for sx in (-1, 1):
        parts.append(box((0.020, 0.040, 0.024), loc=(sx * 0.095, -0.745, 0.36), color="chrome"))
        parts.append(box((0.060, 0.008, 0.050), loc=(sx * 0.185, 0.378, 1.022),
                         rot=(0.0, 0.0, sx * 0.20), color="white"))
    parts.append(box((0.100, 0.010, 0.070), loc=(0.0, -0.892, 0.815), rot=(0.25, 0.0, 0.0),
                     color="gun_black"))
    for k in range(4):
        a = 2.0 * math.pi * k / 4.0
        parts.append(_bolt((math.cos(a) * 0.033, 0.10 + math.sin(a) * 0.033, 1.043),
                           radius=0.004, color="chrome"))
    for k in range(3):
        parts.append(_bolt((-0.06 + k * 0.06, -0.20, 0.30), radius=0.005, color="brass",
                           rot=(math.pi / 2.0, 0.0, 0.0)))
    return parts
