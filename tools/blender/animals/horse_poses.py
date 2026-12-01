"""Horse clips (R51-05): idle, graze, rear, hurt and die, and the table of all eight clips.

Walk, trot and gallop are in horse_gaits.py; the side-view solver is horse_ik.py.
pose_at() returns, for one clip and time: "x" (pitches about world X, deg), "y" (about world Y,
used for the die roll), "loc" (root y, z), "lateral" (root x), and "shift" (shoulder and
hind-upper glides, metres). Loop clips wrap, so t = length equals t = 0.
"""
import math

import horse_gaits
import horse_ik

FPS = 60
LENGTH = {"idle": 2.0, "graze": 3.0, "walk": 1.0, "trot": 0.7, "gallop": 0.5,
          "rear": 0.9, "hurt": 0.5, "die": 1.2}
LOOP = {"idle", "graze", "walk", "trot", "gallop"}

GRAZE_TILT_DEG = -6.0  # new: DECISIONS 2026-12-01 (R51-05 graze: body tilted 6 deg nose-down about the hind hooves)
GRAZE_FRONT_AHEAD_M = 0.42  # new: DECISIONS 2026-12-01 (R51-05 graze: forehoof 42 cm ahead so its knee reaches 140 deg; 28-35 cm gives 118-132)
GRAZE_FRONT_BEHIND_M = -0.33  # new: DECISIONS 2026-12-01 (R51-05 graze: hind-side forehoof 33 cm behind; knee 154 deg, 40 cm up)
GRAZE_MUZZLE_AHEAD_M = 0.06  # new: DECISIONS 2026-12-01 (R51-05 graze: muzzle 6 cm ahead of the neck joint)
GRAZE_MUZZLE_Z_M = 0.055  # new: DECISIONS 2026-12-01 (R51-05 graze: muzzle 5-6 cm above the grass)
REAR_TILT_DEG = 42.0  # new: DECISIONS 2026-12-01 (R51-05 rear: body tilted 42 deg at the top)
REAR_FORWARD_M = 0.75  # new: DECISIONS 2026-12-01 (R51-05 rear: body moves 75 cm forward at the top, hips over the hind hooves, straight hind legs)
DIE_CROUCH_M = 0.35  # new: DECISIONS 2026-12-01 (R51-05 die: body sinks 35 cm, knees and hocks buckle)
DIE_CROUCH_S = 0.45  # new: DECISIONS 2026-12-01 (R51-05 die: buckle first, then roll)
DIE_ROLL_DEG = 96.0  # new: DECISIONS 2026-12-01 (R51-05 die: roll past the side so head and belly reach the floor together)
DIE_BODY_HALF_M = 1.26  # new: DECISIONS 2026-12-01 (R51-05 die: hips height, moves the body sideways as it rolls)


def _smooth(u):
    u = min(max(u, 0.0), 1.0)
    return u * u * (3.0 - 2.0 * u)


def _idle(t):
    ph = (t / LENGTH["idle"]) % 1.0
    breath = math.sin(2.0 * math.pi * ph)
    body = {"spine": 0.8 * breath, "chest": 0.8 * breath, "neck": 0.5 * breath,
            "tail_1": 6.0 * math.sin(2.0 * math.pi * ph), "tail_2": 5.0 * math.sin(2.0 * math.pi * ph + 0.5),
            "ear_L": 25.0 * max(0.0, math.sin(2.0 * math.pi * 3 * ph)) ** 8,
            "ear_R": -4.0 * math.sin(2.0 * math.pi * ph)}
    return {"angles": body, "loc": (0.0, 0.0)}


def _hurt(t):
    env = math.sin(math.pi * min(t / LENGTH["hurt"], 1.0))
    body = {"neck": -7.0 * env, "head": 22.0 * env, "spine": -1.5 * env, "chest": -1.0 * env,
            "ear_L": -20.0 * env, "ear_R": -20.0 * env, "tail_1": 14.0 * env}
    return {"angles": body, "loc": (0.0, 0.0)}


def _graze(t):
    """Grazing: the whole body tilted nose-down about the hind hooves, forelegs staggered,
    neck and head reaching the grass; jaw chewing, head and ears moving, all periodic."""
    ph = (t / LENGTH["graze"]) % 1.0
    pivot = horse_ik.HIND_PIVOT
    base = horse_ik.fk({"root": GRAZE_TILT_DEG}, horse_ik.root_loc(GRAZE_TILT_DEG, 0.0, pivot))
    shoulder_y = base["upper_FL"][0][0]
    neck_y = base["neck"][0][0]
    chew = max(0.0, math.sin(2.0 * math.pi * 3.0 * ph))
    nod = math.sin(2.0 * math.pi * ph)
    body = {"jaw": 6.0 * chew, "head": 2.0 * nod, "neck": 1.0 * nod,
            "tail_1": 6.0 * math.sin(2.0 * math.pi * ph), "tail_2": 4.0 * math.sin(2.0 * math.pi * 2 * ph),
            "ear_L": 8.0 * math.sin(2.0 * math.pi * 2 * ph), "ear_R": -8.0 * math.sin(2.0 * math.pi * 2 * ph)}
    hooves = {"BL": pivot, "BR": pivot,
              "FL": (shoulder_y + GRAZE_FRONT_AHEAD_M, 0.0), "FR": (shoulder_y + GRAZE_FRONT_BEHIND_M, 0.0)}
    muzzle = (neck_y + GRAZE_MUZZLE_AHEAD_M, GRAZE_MUZZLE_Z_M + 0.005 * nod)
    r = horse_ik.fit_drop(body, GRAZE_TILT_DEG, 0.0, pivot, hooves, muzzle)
    return {"angles": r["angles"], "loc": r["loc"]}


def _rear(t):
    """Rear: rise fast, hold, come down smoothly. Hind hooves stay on the ground (pivot)."""
    rise = _smooth(t / 0.30) if t < 0.5 else 1.0 - _smooth((t - 0.5) / 0.40)
    pitch = REAR_TILT_DEG * rise
    body = {"upper_FL": 45.0 * rise, "lower_FL": -70.0 * rise,
            "upper_FR": 38.0 * rise, "lower_FR": -66.0 * rise,
            "head": -12.0 * rise, "neck": 4.0 * rise}
    hooves = {"BL": horse_ik.HIND_PIVOT, "BR": horse_ik.HIND_PIVOT}
    r = horse_ik.fit_drop(body, pitch, 0.0, horse_ik.HIND_PIVOT, hooves, None, None, None, REAR_FORWARD_M * rise)
    return {"angles": r["angles"], "loc": r["loc"]}


def _crouch(t):
    """Die, part 1: knees and hocks buckle while the hooves stay where they are."""
    s = _smooth(t / DIE_CROUCH_S)
    body = {"neck": -25.0 * s}
    hooves = {leg: horse_ik.REST[f"paw_{leg}"][2] for leg in horse_ik.LEGS}
    return horse_ik.fit_drop(body, 0.0, -DIE_CROUCH_M * s, (0.0, 0.0), hooves)


def _die(t):
    """Die: buckle first (crouch), then the body rolls onto its side with the legs still bent."""
    crouch = _crouch(min(t, DIE_CROUCH_S))
    roll = DIE_ROLL_DEG * _smooth((t - DIE_CROUCH_S) / (LENGTH["die"] - DIE_CROUCH_S))
    lateral = -DIE_BODY_HALF_M * math.sin(math.radians(roll))
    return {"angles": crouch["angles"], "loc": crouch["loc"], "roll": roll, "lateral": lateral}


_FN = {"idle": _idle, "graze": _graze, "rear": _rear, "hurt": _hurt, "die": _die}


def sample_times(clip):
    """Key times in seconds: one per frame at FPS, the last one is the clip length."""
    count = round(LENGTH[clip] * FPS)
    return [i / FPS for i in range(count + 1)]


def pose_at(clip, t):
    """Pose of one clip at time t (see the module note)."""
    t = (t % LENGTH[clip]) if clip in LOOP else min(t, LENGTH[clip])
    r = horse_gaits.gait_pose(clip, t) if clip in horse_gaits.GAIT else _FN[clip](t)
    angles = r["angles"]
    return {"x": dict(angles), "y": {"root": r.get("roll", 0.0)}, "loc": r["loc"],
            "lateral": r.get("lateral", 0.0), "shift": r.get("shift", {})}
