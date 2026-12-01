"""Walk, trot and gallop for the horse clips (R51-05).

Each hoof is planted at z = 0 during stance and sweeps straight back at the gait speed
(data/horse.json). Walk and trot move the shoulder blades (upper_FL/FR) down by up to 6 cm
when a front hoof is at the far end of its sweep, so the body dips less. Gallop swings each
hoof on a cubic arc that matches the stance speed at lift and touchdown, so the hoof never pops.
"""
import json
import math
import os

import horse_ik

LEGS = horse_ik.LEGS

_DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "data", "horse.json")
with open(_DATA, encoding="utf-8") as _f:
    _H = json.load(_f)

SHOULDER_DROP_M = 0.06  # new: DECISIONS 2026-12-01 (R51-05: a shoulder blade glides at most 6 cm)
HIND_DROP_M = 0.027  # new: DECISIONS 2026-12-01 (R51-05: a hind upper bone glides at most 3 cm; 2.7 cm for margin)

GAIT = {
    # walk: four beats, hind left, front left, hind right, front right; half the cycle on the ground
    "walk": dict(T=1.0, speed=_H["walkSpeedMps"], duty=0.5, lift=0.10, bounce=0.0, front_off=0.08,
                 offset={"BL": 0.0, "FL": 0.25, "BR": 0.5, "FR": 0.75}),
    # trot: diagonal pairs FL+BR and FR+BL, a short moment in the air between the pairs
    "trot": dict(T=0.7, speed=_H["trotSpeedMps"], duty=0.30, lift=0.14, bounce=0.0, front_off=0.08,
                 offset={"FL": 0.0, "BR": 0.0, "FR": 0.5, "BL": 0.5}),
    # gallop: four separate beats, then a moment in the air with the legs gathered
    "gallop": dict(T=0.5, speed=_H["gallopSpeedMps"], duty=0.12, lift=0.25, lift_hind=0.40, bounce=0.02, front_off=0.0,
                   offset={"BL": 0.0, "BR": 0.10, "FL": 0.30, "FR": 0.38}),
}
GALLOP_KNEE_HINT = {"F": (0.10, -0.38), "B": (-0.10, -0.50)}  # new: DECISIONS 2026-12-01 (R51-05 gallop: knee/hock offset from the joint)
HIND_OFF = {"walk": 0.0, "trot": 0.0, "gallop": -0.20}  # hind sweep centre relative to the hip joint (m)


def _top_y(leg):
    return horse_ik.REST[f"upper_{leg}"][1][0]


def _centre(gait, leg):
    """Absolute y of the middle of the sweep."""
    if leg.startswith("F"):
        return _top_y(leg) + GAIT[gait]["front_off"]
    return _top_y(leg) + HIND_OFF[gait]


def _half(gait):
    g = GAIT[gait]
    return 0.5 * g["speed"] * g["duty"] * g["T"]


def _phase(gait, leg, t):
    g = GAIT[gait]
    return (t / g["T"] - g["offset"][leg]) % 1.0


def _walk_trot_hoof(gait, leg, t):
    """(y, z): stance sweeps straight back at the gait speed; swing arcs forward."""
    g = GAIT[gait]
    p = _phase(gait, leg, t)
    half, c = _half(gait), _centre(gait, leg)
    if p < g["duty"]:
        return (c + half - 2.0 * half * (p / g["duty"]), 0.0)
    w = (p - g["duty"]) / (1.0 - g["duty"])
    ease = 0.5 - 0.5 * math.cos(math.pi * w)
    return (c - half + 2.0 * half * ease, g["lift"] * math.sin(math.pi * w))


def _gallop_hoof(leg, t):
    """(y, z): stance as walk/trot; the air is a cubic arc with the stance speed at both ends."""
    g = GAIT["gallop"]
    p = _phase("gallop", leg, t)
    half, c = _half("gallop"), _centre("gallop", leg)
    if p < g["duty"]:
        return (c + half - 2.0 * half * (p / g["duty"]), 0.0)
    s = (p - g["duty"]) / (1.0 - g["duty"])
    p0, p1 = c - half, c + half
    v_air = g["speed"] * g["T"] * (1.0 - g["duty"])  # stance speed times air time, in arc units
    h00, h01 = 2 * s**3 - 3 * s**2 + 1, -2 * s**3 + 3 * s**2
    y = p0 * h00 + p1 * h01 - v_air * (2 * s**3 - 3 * s**2 + s)
    lift = g["lift"] if leg[0] == "F" else g["lift_hind"]
    return (y, lift * math.sin(math.pi * s) ** g.get("shape", 1.0))


def _hoof(gait, leg, t):
    return _gallop_hoof(leg, t) if gait == "gallop" else _walk_trot_hoof(gait, leg, t)


def _shoulder_shift(gait, hooves):
    """Shoulder blades (6 cm) and hind upper bones (3 cm) glide down when their hoof is at the far end
    of its sweep. Walk and trot only: gallop swings its legs instead."""
    out = {}
    if gait == "gallop":
        return out
    half = _half(gait)
    for leg in LEGS:
        x = (hooves[leg][0] - _centre(gait, leg)) / half
        drop = SHOULDER_DROP_M if leg[0] == "F" else HIND_DROP_M
        out[f"upper_{leg}"] = (0.0, -drop * min(1.0, abs(x)))
    return out


def gait_pose(gait, t):
    """Pose of walk, trot or gallop at time t: the four hoof targets, the body and the head."""
    g = GAIT[gait]
    ph = (t / g["T"]) % 1.0
    wave = math.cos(2.0 * math.pi * 2.0 * ph)  # two bounces and two head nods per cycle
    hooves = {leg: _hoof(gait, leg, t) for leg in horse_ik.LEGS}
    body = {"spine": 1.0 * wave, "chest": -0.8 * wave, "neck": 2.0 * wave, "head": -2.0 * wave,
            "tail_1": 10.0 * math.sin(2.0 * math.pi * ph), "tail_2": 8.0 * math.sin(2.0 * math.pi * ph + 0.6),
            "ear_L": 6.0 * math.sin(2.0 * math.pi * ph), "ear_R": -6.0 * math.sin(2.0 * math.pi * ph)}
    pitch = 0.0
    pivot = (0.0, 0.0)
    if gait == "gallop":  # the whole body rocks 5 deg each way in time with the stride
        pitch = 5.0 * math.sin(2.0 * math.pi * ph)
        pivot = horse_ik.HIND_PIVOT
        body["neck"] = -5.0 * math.sin(2.0 * math.pi * ph)  # neck stretches and pulls back with the rock
        body["head"] = 3.0 * math.sin(2.0 * math.pi * ph)
    shift = _shoulder_shift(gait, hooves)
    want = g["bounce"] * (1.0 + wave) * 0.5
    hints = None
    if gait == "gallop":  # knee forward-down on the front legs, hock back-down on the hind legs
        hints = {leg: (GALLOP_KNEE_HINT[leg[0]]) for leg in horse_ik.LEGS}
    r = horse_ik.fit_drop(body, pitch, want, pivot, hooves, None, shift, hints)
    return {"angles": r["angles"], "loc": r["loc"], "shift": shift}
