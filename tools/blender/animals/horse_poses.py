"""Horse clips (R51-05): planar side-view solver, two-bone IK for legs and neck, gait timing.

Frame: side view (y, z), y forward (+Y in Blender), z up. Pitches are rotations about +X:
a positive angle turns a downward limb forward and lifts the nose. Bones, lengths and rolls
come from horse_rig.py. Planted hooves stay at z = 0 and sweep back at the gait speed from
data/horse.json. Where the legs cannot reach, the whole body drops (fit_drop), never the hooves.
Clip lengths: docs/ANIMAL_CONTRACT.md (horse table). Keys are per frame at FPS.
"""
import json
import math
import os

import horse_rig

FPS = 60
_DATA = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "data", "horse.json")
with open(_DATA, encoding="utf-8") as _f:
    _H = json.load(_f)

LENGTH = {"idle": 2.0, "graze": 3.0, "walk": 1.0, "trot": 0.7, "gallop": 0.5,
          "rear": 0.9, "hurt": 0.5, "die": 1.2}
LOOP = {"idle", "graze", "walk", "trot", "gallop"}
LEGS = ("FL", "FR", "BL", "BR")
HIND_PIVOT = (-0.75, 0.0)  # hind hoof tip on the ground (y, z): the rear pivots here


def _p(v):
    return (v[1], v[2])


# Rest bones in the side view: name -> (parent, rest head, rest tail). Parents come first.
REST = {}
for _name, _parent, _head, _tail in horse_rig.BODY_BONES:
    REST[_name] = (_parent, _p(_head), _p(_tail))
for _leg in horse_rig.LEG_NAMES:
    _s = horse_rig.LEG_SPECS[_leg]
    REST[f"upper_{_leg}"] = (_s["parent"], _p(_s["top"]), _p(_s["knee"]))
    REST[f"lower_{_leg}"] = (f"upper_{_leg}", _p(_s["knee"]), _p(_s["fetlock"]))
    REST[f"paw_{_leg}"] = (f"lower_{_leg}", _p(_s["fetlock"]), _p(_s["hoof"]))
ORDER = list(REST)


def _rot(v, deg):
    a = math.radians(deg)
    c, s = math.cos(a), math.sin(a)
    return (v[0] * c - v[1] * s, v[0] * s + v[1] * c)


def _add(a, b):
    return (a[0] + b[0], a[1] + b[1])


def _sub(a, b):
    return (a[0] - b[0], a[1] - b[1])


def _ang(v):
    return math.degrees(math.atan2(v[1], v[0]))


def _wrap(d):
    return (d + 180.0) % 360.0 - 180.0


def _dist(a, b):
    return math.hypot(b[0] - a[0], b[1] - a[1])


def _cross(o, a, b):
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def fk(angles, loc=(0.0, 0.0)):
    """Bone points: name -> (head, tail, absolute angle in degrees). `angles`: bone -> pitch."""
    out = {}
    for name in ORDER:
        parent, h, t = REST[name]
        th = angles.get(name, 0.0)
        if parent is None:
            head, a = loc, th
        else:
            _ph, pt, pa = out[parent]
            head = _add(pt, _rot(_sub(h, REST[parent][2]), pa))
            a = pa + th
        out[name] = (head, _add(head, _rot(_sub(t, h), a)), a)
    return out


def _two_link(base, target, l1, l2, like):
    """Middle joint of a two-bone chain from base to target, on the side of the rest joint `like`."""
    d = _dist(base, target)
    if d > l1 + l2 - 1e-9 or d < abs(l1 - l2) + 1e-9:
        return None
    a = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d)
    h = math.sqrt(max(0.0, l1 * l1 - a * a))
    ux, uy = (target[0] - base[0]) / d, (target[1] - base[1]) / d
    px, py = base[0] + a * ux, base[1] + a * uy
    best = None
    for side in (1.0, -1.0):
        k = (px - side * h * uy, py + side * h * ux)
        if best is None or _cross(base, target, k) * like > 0:
            best = k
    return best


def leg_angles(f, leg, hoof):
    """Pitches that put the hoof tip at `hoof` (y, z), the hoof kept at its rest direction.

    `f` is fk() of the posed body (without leg angles). Returns {bone: angle} or None if out of reach.
    """
    up, lo, pw = f"upper_{leg}", f"lower_{leg}", f"paw_{leg}"
    paw_rest = _sub(REST[pw][2], REST[pw][1])
    fet = _sub(hoof, paw_rest)
    top = f[up][0]
    l1 = _dist(REST[up][1], REST[up][2])
    l2 = _dist(REST[lo][1], REST[lo][2])
    like = _cross(REST[up][1], REST[lo][1], REST[lo][2])
    knee = _two_link(top, fet, l1, l2, like)
    if knee is None:
        return None
    a_up = _ang(_sub(knee, top)) - _ang(_sub(REST[up][2], REST[up][1]))
    a_lo = _ang(_sub(fet, knee)) - _ang(_sub(REST[lo][2], REST[lo][1]))
    # f has no leg pitches, so f[up][2] is the chest (or hips) absolute pitch the leg hangs from.
    return {up: _wrap(a_up - f[up][2]), lo: _wrap(a_lo - a_up), pw: _wrap(-a_lo)}


def _neck_angles(f, muzzle):
    """Neck and head pitches that put the muzzle tip at `muzzle`, or None if out of reach."""
    base = f["neck"][0]
    l1 = _dist(REST["neck"][1], REST["neck"][2])
    l2 = _dist(REST["head"][1], REST["head"][2])
    like = _cross(REST["neck"][1], REST["head"][1], REST["head"][2])
    knee = _two_link(base, muzzle, l1, l2, like)
    if knee is None:
        return None
    a_n = _ang(_sub(knee, base)) - _ang(_sub(REST["neck"][2], REST["neck"][1]))
    a_h = _ang(_sub(muzzle, knee)) - _ang(_sub(REST["head"][2], REST["head"][1]))
    return {"neck": _wrap(a_n - f["chest"][2]), "head": _wrap(a_h - a_n)}


def root_loc(pitch, drop, pivot=(0.0, 0.0)):
    """Root translation that turns the body about `pivot` and lowers it by `drop` metres."""
    rp = _rot(pivot, pitch)
    return (pivot[0] - rp[0], pivot[1] - rp[1] + drop)


def solve(body, pitch, drop, pivot, hooves, muzzle=None):
    """Full pose for one frame, or None when a hoof (or the muzzle) is out of reach.

    body: bone -> pitch for spine, chest, neck, head, jaw, ears, tail. hooves: leg -> hoof tip (y, z).
    """
    loc = root_loc(pitch, drop, pivot)
    angles = dict(body)
    angles["root"] = pitch
    f = fk(angles, loc)
    for leg, target in hooves.items():
        res = leg_angles(f, leg, target)
        if res is None:
            return None
        angles.update(res)
    if muzzle is not None:
        res = _neck_angles(f, muzzle)
        if res is None:
            return None
        angles.update(res)
    return {"angles": angles, "loc": loc}


def fit_drop(body, pitch, want, pivot, hooves, muzzle=None):
    """The body drop closest to `want` (going down in 2 mm steps) at which every hoof reaches."""
    d = want
    for _ in range(600):
        r = solve(body, pitch, d, pivot, hooves, muzzle)
        if r is not None:
            return r
        d -= 0.002
    raise RuntimeError(f"no reachable pose from drop {want:.3f} (pitch {pitch:.1f})")


# ---- gaits ----------------------------------------------------------------------------------

GAIT = {
    # walk: four beats, hind left, front left, hind right, front right; half the cycle on the ground
    "walk": dict(T=1.0, speed=_H["walkSpeedMps"], duty=0.5, lift=0.10, bounce=0.012,
                 offset={"BL": 0.0, "FL": 0.25, "BR": 0.5, "FR": 0.75}),
    # trot: diagonal pairs FL+BR and FR+BL, a short moment in the air between the pairs
    "trot": dict(T=0.7, speed=_H["trotSpeedMps"], duty=0.32, lift=0.14, bounce=0.02,
                 offset={"FL": 0.0, "BR": 0.0, "FR": 0.5, "BL": 0.5}),
    # gallop: four separate beats, then a moment in the air with the legs gathered
    "gallop": dict(T=0.5, speed=_H["gallopSpeedMps"], duty=0.12, lift=0.30, bounce=0.05,
                   offset={"BL": 0.0, "BR": 0.10, "FL": 0.30, "FR": 0.38}),
}


def _centre(leg):
    """Middle of the hoof sweep (y): 6 cm ahead of the shoulder for the front legs, under the hip for the hind."""
    if leg.startswith("F"):
        return REST[f"upper_{leg}"][1][0] + 0.06
    return REST[f"upper_{leg}"][1][0]


def _hoof(gait, leg, t):
    """(y, z) of one hoof: stance sweeps straight back at the gait speed, swing arcs forward."""
    g = GAIT[gait]
    phase = (t / g["T"] - g["offset"][leg]) % 1.0
    half = 0.5 * g["speed"] * g["duty"] * g["T"]
    c = _centre(leg)
    if phase < g["duty"]:
        s = phase / g["duty"]
        return (c + half - 2.0 * half * s, 0.0)
    w = (phase - g["duty"]) / (1.0 - g["duty"])
    ease = 0.5 - 0.5 * math.cos(math.pi * w)
    return (c - half + 2.0 * half * ease, g["lift"] * math.sin(math.pi * w))


def _gait(name, t):
    g = GAIT[name]
    ph = (t / g["T"]) % 1.0
    wave = math.cos(2.0 * math.pi * 2.0 * ph)  # two bounces and two head nods per cycle
    body = {
        "spine": 1.0 * wave, "chest": -0.8 * wave,
        "neck": 2.0 * wave, "head": -2.0 * wave,
        "tail_1": 10.0 * math.sin(2.0 * math.pi * ph), "tail_2": 8.0 * math.sin(2.0 * math.pi * ph + 0.6),
        "ear_L": 6.0 * math.sin(2.0 * math.pi * ph), "ear_R": -6.0 * math.sin(2.0 * math.pi * ph),
    }
    hooves = {leg: _hoof(name, leg, t) for leg in LEGS}
    want = g["bounce"] * (1.0 + wave) * 0.5
    return fit_drop(body, 0.0, want, (0.0, 0.0), hooves)


# ---- other clips ------------------------------------------------------------------------------

def _loop_phase(clip, t):
    return (t / LENGTH[clip]) % 1.0


def _idle(t):
    ph = _loop_phase("idle", t)
    breath = math.sin(2.0 * math.pi * ph)
    body = {"spine": 0.8 * breath, "chest": 0.8 * breath, "neck": 0.5 * breath,
            "tail_1": 6.0 * math.sin(2.0 * math.pi * ph), "tail_2": 5.0 * math.sin(2.0 * math.pi * ph + 0.5),
            "ear_L": 25.0 * max(0.0, math.sin(2.0 * math.pi * 3 * ph)) ** 8,
            "ear_R": -4.0 * math.sin(2.0 * math.pi * ph)}
    return {"angles": body, "loc": (0.0, 0.0)}


def _graze(t):
    ph = _loop_phase("graze", t)
    ease = 0.5 - 0.5 * math.cos(math.pi * min(t / 0.7, 1.0))
    chew = math.sin(2.0 * math.pi * 3.0 * ph)
    body = {"spine": 0.0, "chest": 0.0, "jaw": 6.0 * max(0.0, chew),
            "tail_1": 6.0 * math.sin(2.0 * math.pi * ph), "tail_2": 4.0 * math.sin(2.0 * math.pi * 2 * ph)}
    hooves = {"BL": (-0.75, 0.0), "BR": (-0.75, 0.0), "FL": (0.72, 0.0), "FR": (0.72, 0.0)}
    muzzle = (1.02, 0.05 + 0.01 * max(0.0, chew))
    return fit_drop(body, 0.0, -0.40 * ease, (0.0, 0.0), hooves, muzzle)


def _rear(t):
    u = min(t / LENGTH["rear"], 1.0)
    rise = max(0.0, min(1.0, u / 0.45)) if u < 0.5 else max(0.0, (1.0 - u) / 0.4)
    pitch = 60.0 * (0.5 - 0.5 * math.cos(math.pi * min(rise, 1.0)))
    body = {"neck": -18.0 * rise, "head": 14.0 * rise}
    hooves = {"BL": HIND_PIVOT, "BR": HIND_PIVOT}
    return fit_drop(body, pitch, 0.0, HIND_PIVOT, hooves)


def _hurt(t):
    u = min(t / LENGTH["hurt"], 1.0)
    env = math.sin(math.pi * u)
    body = {"neck": -7.0 * env, "head": 22.0 * env, "spine": -1.5 * env, "chest": -1.0 * env,
            "ear_L": -20.0 * env, "ear_R": -20.0 * env, "tail_1": 14.0 * env}
    return {"angles": body, "loc": (0.0, 0.0)}


def _die(t):
    u = min(t / LENGTH["die"], 1.0)
    roll = 90.0 * (0.5 - 0.5 * math.cos(math.pi * min(u / 0.8, 1.0)))
    return {"angles": {"neck": -8.0 * roll / 90.0}, "loc": (0.0, 0.0), "roll": roll}


_PLANAR = {
    "idle": _idle, "graze": _graze, "rear": _rear, "hurt": _hurt, "die": _die,
    "walk": lambda t: _gait("walk", t), "trot": lambda t: _gait("trot", t),
    "gallop": lambda t: _gait("gallop", t),
}


def sample_times(clip):
    """Key times in seconds: one per frame at FPS, the last one is the clip length."""
    count = round(LENGTH[clip] * FPS)
    return [i / FPS for i in range(count + 1)]


def pose_at(clip, t):
    """Pose of one clip at time t: {"x": {bone: deg about world X}, "y": {bone: deg about world Y},
    "loc": (y, z) root shift in the side view}. Loop clips wrap, so t = length equals t = 0."""
    t = (t % LENGTH[clip]) if clip in LOOP else min(t, LENGTH[clip])
    r = _PLANAR[clip](t)
    x = {b: a for b, a in r["angles"].items() if b != "root"}
    x["root"] = r["angles"].get("root", 0.0)
    out = {"x": x, "y": {"root": r.get("roll", 0.0)}, "loc": r["loc"]}
    return out
