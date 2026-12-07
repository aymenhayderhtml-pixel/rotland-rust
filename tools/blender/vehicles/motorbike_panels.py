"""Painted bodywork for the Rotland motorbike: one continuous shell from the nose to
under the seat, a raised tank hump, a thick padded seat and a solid pointed tail.

The top line follows the reference (up over the tank, down at the seat, up to the tail
point). The nose wraps down the sides to just above the front wheel and runs back into
the tank and the under-seat cover, so there are no floating panels. The engine bay is
left open under the tank, with the belly pan below it.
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


def _ring(y, wb, zb, wm, zm, wt, zt, wtop, ztop):
    """Eight-point cross-section: bottom, mid, shoulder and top on each side."""
    return [
        (-wb, y, zb),
        (-wm, y, zm),
        (-wt, y, zt),
        (-wtop, y, ztop),
        (wtop, y, ztop),
        (wt, y, zt),
        (wm, y, zm),
        (wb, y, zb),
    ]


def _paint(colors):
    """Alternating body tone per face, so flat-shaded panels read faceted."""
    return [(colors["body"], colors.get("body2", colors["body"]))]


def _sections_loft(sections, colors):
    return geo.loft(sections, _paint(colors) * (len(sections) - 1))


# One continuous shell, nose to under-seat (front to back).
SHELL = [
    _ring(0.80, 0.015, 0.640, 0.035, 0.680, 0.035, 0.740, 0.015, 0.780),
    _ring(0.68, 0.060, 0.660, 0.100, 0.700, 0.100, 0.800, 0.045, 0.860),
    _ring(0.54, 0.095, 0.620, 0.140, 0.680, 0.140, 0.880, 0.070, 0.960),
    _ring(0.40, 0.115, 0.560, 0.160, 0.660, 0.155, 0.930, 0.080, 1.000),
    _ring(0.28, 0.120, 0.520, 0.170, 0.660, 0.160, 0.950, 0.085, 1.000),
    _ring(0.14, 0.130, 0.560, 0.190, 0.700, 0.180, 0.970, 0.100, 1.035),
    _ring(0.00, 0.120, 0.580, 0.180, 0.720, 0.170, 0.970, 0.100, 1.025),
    _ring(-0.10, 0.100, 0.520, 0.140, 0.700, 0.130, 0.940, 0.070, 0.975),
    _ring(-0.24, 0.095, 0.460, 0.125, 0.660, 0.115, 0.920, 0.060, 0.945),
    _ring(-0.38, 0.080, 0.440, 0.110, 0.640, 0.100, 0.930, 0.050, 0.955),
    _ring(-0.46, 0.060, 0.460, 0.090, 0.640, 0.085, 0.940, 0.040, 0.965),
]

# Solid tapered tail wedge, overlapping the shell at -0.38..-0.46.
TAIL = [
    _ring(-0.38, 0.075, 0.500, 0.105, 0.650, 0.095, 0.930, 0.048, 0.960),
    _ring(-0.52, 0.060, 0.630, 0.085, 0.700, 0.078, 0.940, 0.038, 0.978),
    _ring(-0.68, 0.035, 0.680, 0.055, 0.760, 0.050, 0.950, 0.020, 0.990),
    _ring(-0.82, 0.010, 0.720, 0.020, 0.800, 0.018, 0.955, 0.006, 0.980),
    _ring(-0.88, 0.003, 0.780, 0.006, 0.840, 0.006, 0.945, 0.002, 0.965),
]


def shell(colors):
    parts = [_sections_loft(SHELL, colors)]
    # Dark intake mouth under the headlight
    parts.append(geo.box((0.060, 0.018, 0.040), loc=(0.0, 0.805, 0.640), rot=(-0.25, 0.0, 0.0),
                         color="gun_black"))
    # Side winglets flush with the nose flanks
    for sx in (-1, 1):
        parts.append(geo.box((0.026, 0.10, 0.012), loc=(sx * 0.132, 0.46, 0.760),
                             rot=(0.0, sx * 0.25, 0.0), color=colors.get("body2", colors["body"])))
    return parts


def headlight(colors):
    return [
        geo.box((0.095, 0.016, 0.045), loc=(0.0, 0.806, 0.700), rot=(-0.20, 0.0, 0.0),
                color="white"),
        geo.box((0.110, 0.012, 0.014), loc=(0.0, 0.800, 0.735), rot=(-0.20, 0.0, 0.0),
                color="gun_black"),
        geo.box((0.022, 0.014, 0.024), loc=(-0.058, 0.792, 0.670), color="carrot_orange"),
        geo.box((0.022, 0.014, 0.024), loc=(0.058, 0.792, 0.670), color="carrot_orange"),
    ]


def seat(colors):
    """Thick padded seat sitting directly on the shell in the dip."""
    ring = lambda y, w, zb, zt: [  # noqa: E731
        (-w, y, zb), (-w, y, zt - 0.012), (-w * 0.55, y, zt),
        (w * 0.55, y, zt), (w, y, zt - 0.012), (w, y, zb),
    ]
    sections = [
        ring(-0.06, 0.090, 0.960, 1.000),
        ring(-0.18, 0.105, 0.935, 0.998),
        ring(-0.30, 0.100, 0.930, 0.992),
        ring(-0.40, 0.075, 0.945, 0.985),
    ]
    parts = [geo.loft(sections, "leather")]
    for y in (-0.12, -0.22, -0.32):
        parts.append(geo.box((0.19, 0.006, 0.005), loc=(0.0, y, 0.995), color="pants_dark"))
    return parts


def tail(colors):
    parts = [_sections_loft(TAIL, colors)]
    # Tail light and plate bracket at the point
    parts.append(geo.box((0.040, 0.016, 0.022), loc=(0.0, -0.885, 0.930), color="red_paint"))
    parts.append(geo.box((0.080, 0.010, 0.070), loc=(0.0, -0.880, 0.840),
                         rot=(0.25, 0.0, 0.0), color="white"))
    parts.append(geo.box((0.045, 0.012, 0.016), loc=(0.0, -0.875, 0.790), color="red_paint"))
    return parts


def belly_pan(colors):
    """Rusty orange-brown metal pan under the open engine bay."""
    sections = [
        [(-0.080, 0.26, 0.340), (0.080, 0.26, 0.340), (0.080, 0.26, 0.260), (-0.080, 0.26, 0.260)],
        [(-0.120, 0.10, 0.300), (0.120, 0.10, 0.300), (0.115, 0.10, 0.170), (-0.115, 0.10, 0.170)],
        [(-0.110, -0.12, 0.300), (0.110, -0.12, 0.300), (0.105, -0.12, 0.180), (-0.105, -0.12, 0.180)],
        [(-0.055, -0.30, 0.380), (0.055, -0.30, 0.380), (0.055, -0.30, 0.280), (-0.055, -0.30, 0.280)],
    ]
    parts = [geo.loft(sections, "rust")]
    parts.append(geo.box((0.10, 0.10, 0.008), loc=(0.02, 0.04, 0.185), color="rust_dark"))
    parts.append(geo.box((0.08, 0.08, 0.008), loc=(-0.03, -0.10, 0.195), color="rust_dark"))
    for y in (0.14, -0.02, -0.18):
        parts.append(geo.box((0.018, 0.018, 0.010), loc=(0.0, y, 0.182), color="gun_black"))
    return parts


def stripes(colors):
    """Two clean parallel gold stripes over the tank, one on the tail."""
    accent = colors["accent"]
    parts = []
    for x in (-0.040, 0.040):
        parts.append(geo.box((0.016, 0.17, 0.008), loc=(x, 0.15, 1.010),
                             rot=(-0.14, 0.0, 0.42), color=accent))
        parts.append(geo.box((0.016, 0.19, 0.008), loc=(x, -0.01, 1.032),
                             rot=(0.05, 0.0, 0.42), color=accent))
    parts.append(geo.box((0.014, 0.22, 0.008), loc=(0.0, -0.62, 0.992),
                         rot=(0.10, 0.0, 0.08), color=accent))
    return parts


def windscreen():
    """Tinted screen leaning back about 35 degrees from vertical."""
    bottom = [(-0.085, 0.54, 0.975), (0.085, 0.54, 0.975), (0.075, 0.44, 0.975), (-0.075, 0.44, 0.975)]
    top = [(-0.060, 0.42, 1.150), (0.060, 0.42, 1.150), (0.055, 0.36, 1.150), (-0.055, 0.36, 1.150)]
    return [geo.closed_loft(bottom, top, ["glass_tint"] * 4, "gun_black", "gun_black")]


def front_fender(colors):
    return [
        geo.box((0.150, 0.16, 0.026), loc=(0.0, 0.82, 0.640), rot=(0.10, 0.0, 0.0),
                color=colors["body"]),
        geo.box((0.150, 0.14, 0.026), loc=(0.0, 0.68, 0.585), rot=(0.50, 0.0, 0.0),
                color=colors["body"]),
        geo.box((0.120, 0.04, 0.020), loc=(0.0, 0.89, 0.680), rot=(-0.15, 0.0, 0.0),
                color=colors["accent"]),
        geo.box((0.220, 0.028, 0.026), loc=(0.0, 0.72, 0.600), color="metal"),
    ]


def rear_hugger(colors):
    return [
        geo.box((0.150, 0.24, 0.024), loc=(0.0, -0.70, 0.715), rot=(-0.18, 0.0, 0.0),
                color=colors["body"]),
        geo.box((0.100, 0.06, 0.016), loc=(0.0, -0.84, 0.670), rot=(-0.35, 0.0, 0.0),
                color=colors["accent"]),
    ]
