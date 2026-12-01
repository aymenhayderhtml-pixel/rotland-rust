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
    "gallop": dict(T=0.5, speed=_H["gallopSpeedMps"], duty=0.12, lift=0.20, lift_hind=0.30, edge=0.12, cos_k=0.5, wave=True, bounce=0.02, front_off=0.06,
                   offset={"BL": 0.0, "BR": 0.10, "FL": 0.30, "FR": 0.38}),
}
GALLOP_KNEE_HINT = {"F": (0.10, -0.38), "B": (-0.10, -0.50)}  # new: DECISIONS 2026-12-01 (R51-05 gallop: knee/hock offset from the joint)
GALLOP_BODY_AMP_M = 0.04  # new: DECISIONS 2026-12-01 (R51-05 gallop: body rises 4 cm in the air, dips 4 cm on the ground)
HIND_OFF = {"walk": 0.0, "trot": 0.0, "gallop": -0.12}  # hind sweep centre relative to the hip joint (m)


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
    edge = g.get("edge", 0.0)
    if edge > 0.0:  # plateau: rises fast after lift, holds a low height through the air, drops at landing
        ramp = _smooth01(min(1.0, s / edge)) * _smooth01(min(1.0, (1.0 - s) / edge))
        # higher at the back (the hoof is far behind its joint there), lower under the joint at mid-air
        if g.get("wave"):  # higher near the back swing and the forward landing, lowest under the joint
            return (y, lift * ramp * (1.0 + g.get("cos_k", 0.0) * math.cos(2.0 * math.pi * s)))
        return (y, lift * ramp * (1.0 + g.get("cos_k", 0.0) * math.cos(math.pi * s)))
    return (y, lift * math.sin(math.pi * s) ** g.get("shape", 1.0))


def _smooth01(u):
    return u * u * (3.0 - 2.0 * u)


def _reach_band(leg):
    """(min, max) joint-to-fetlock distance: 75 deg knee/hock at the minimum, 97% of the full leg at the maximum."""
    up, lo = f"upper_{leg}", f"lower_{leg}"
    l1 = horse_ik.dist(horse_ik.REST[up][1], horse_ik.REST[up][2])
    l2 = horse_ik.dist(horse_ik.REST[lo][1], horse_ik.REST[lo][2])
    dmin = math.sqrt(l1 * l1 + l2 * l2 - 2.0 * l1 * l2 * math.cos(math.radians(75.0)))
    return dmin, 0.97 * (l1 + l2)


def _soft_max(a, b, eps=0.05):
    return 0.5 * (a + b + math.sqrt((a - b) ** 2 + eps * eps))


def _soft_min(a, b, eps=0.05):
    return 0.5 * (a + b - math.sqrt((a - b) ** 2 + eps * eps))


PULL_RAMP_S = 0.35  # new: DECISIONS 2026-12-01 (R51-05 gallop: the reach pull ramps in over the first and last 35% of the air phase)


def _pull_in(leg, raw, joint, s):
    """Air hoof target pulled radially toward its joint when the leg could not reach it; the pull is
    zero at lift and touchdown (so the hoof speed stays continuous) and full mid-air."""
    y, z = raw
    fet = (y - 0.05, z + 0.14)  # the fetlock sits 5 cm behind and 14 cm above the hoof tip
    dist_fet = horse_ik.dist(joint, fet)
    if dist_fet < 1e-6:
        return raw
    dmin, dmax = _reach_band(leg)
    clamped = _soft_min(_soft_max(dist_fet, dmin), dmax)  # smooth clamp: no kink, so no speed jump
    k = clamped / dist_fet
    x = min(1.0, min(s, 1.0 - s) / PULL_RAMP_S)
    w = x * x * (3.0 - 2.0 * x)
    kk = 1.0 + w * (k - 1.0)
    return (joint[0] + (y - joint[0]) * kk, joint[1] + (z - joint[1]) * kk)


def _hoof(gait, leg, t):
    return _gallop_hoof(leg, t) if gait == "gallop" else _walk_trot_hoof(gait, leg, t)


def _shoulder_shift(gait, hooves):
    """Shoulder blades (6 cm) and hind upper bones (3 cm) glide down when their hoof is at the far end
    of its sweep. Walk and trot only: gallop swings its legs instead."""
    out = {}
    half = _half(gait)
    for leg in LEGS:
        x = (hooves[leg][0] - _centre(gait, leg)) / half
        drop = SHOULDER_DROP_M if leg[0] == "F" else HIND_DROP_M
        if gait == "gallop":  # glide down only while the hoof is at its far back end, eased in and out
            back = min(1.0, max(0.0, -x))
            out[f"upper_{leg}"] = (0.0, -drop * back * back * (3.0 - 2.0 * back))
        else:
            out[f"upper_{leg}"] = (0.0, -drop * min(1.0, abs(x)))
    return out


def gait_pose(gait, t):
    """Pose of walk, trot or gallop at time t: the four hoof targets, the body and the head."""
    g = GAIT[gait]
    ph = (t / g["T"]) % 1.0
    wave = math.cos(2.0 * math.pi * 2.0 * ph)  # two bounces and two head nods per cycle
    raw = {leg: _hoof(gait, leg, t) for leg in horse_ik.LEGS}
    hooves = raw
    body = {"spine": 1.0 * wave, "chest": -0.8 * wave, "neck": 2.0 * wave, "head": -2.0 * wave,
            "tail_1": 10.0 * math.sin(2.0 * math.pi * ph), "tail_2": 8.0 * math.sin(2.0 * math.pi * ph + 0.6),
            "ear_L": 6.0 * math.sin(2.0 * math.pi * ph), "ear_R": -6.0 * math.sin(2.0 * math.pi * ph)}
    pitch = 0.0
    pivot = (0.0, 0.0)
    if gait == "gallop":  # the whole body rocks 5 deg each way in time with the stride
        # cosine rock: zero at phases 0.25 and 0.75 so the body height curve sets the root height there
        pitch = 5.0 * math.cos(2.0 * math.pi * ph)
        pivot = (0.0, 0.0)  # about the body's centre: the root keeps its height, the planted legs are re-solved
        body["neck"] = -5.0 * math.cos(2.0 * math.pi * ph)  # neck stretches and pulls back with the rock
        body["head"] = 3.0 * math.cos(2.0 * math.pi * ph)
    shift = _shoulder_shift(gait, raw)
    want = g["bounce"] * (1.0 + wave) * 0.5
    if gait == "gallop":  # body height: lowest at phase 0.25 (between the landings), highest at 0.75 (in the air)
        want = GALLOP_BODY_AMP_M * math.cos(2.0 * math.pi * (ph - 0.75))
    hints = None
    if gait == "gallop":  # knee forward-down on the front legs, hock back-down on the hind legs
        hints = {leg: (GALLOP_KNEE_HINT[leg[0]]) for leg in horse_ik.LEGS}
    if gait == "gallop":
        # 1) the planted hooves alone set the body height; 2) air hooves are pulled in toward their joints
        planted = {leg: raw[leg] for leg in horse_ik.LEGS if raw[leg][1] == 0.0}
        r0 = horse_ik.fit_drop(body, pitch, want, pivot, planted, None, shift, hints)
        f0 = horse_ik.fk(r0["angles"], r0["loc"], shift)
        hooves = {}
        for leg in horse_ik.LEGS:
            if raw[leg][1] == 0.0:
                hooves[leg] = raw[leg]
            else:
                s_air = _gallop_air_s(leg, t)
                hooves[leg] = _pull_in(leg, raw[leg], f0[f"upper_{leg}"][0], s_air)
    r = horse_ik.fit_drop(body, pitch, want, pivot, hooves, None, shift, hints)
    return {"angles": r["angles"], "loc": r["loc"], "shift": shift}


def _gallop_air_s(leg, t):
    """Fraction of the air phase (0 at lift, 1 at touchdown) for a gallop leg in the air."""
    g = GAIT["gallop"]
    p = _phase("gallop", leg, t)
    return (p - g["duty"]) / (1.0 - g["duty"])
