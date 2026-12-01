"""Side-view solver for the horse clips (R51-05): forward kinematics and two-bone IK.

Frame: side view (y, z), y forward (+Y in Blender), z up. Pitches are rotations about +X:
a positive angle turns a downward limb forward and lifts the nose. Bones, lengths and
rolls come from horse_rig.py (imported, not copied). Nothing here imports bpy.
"""
import math

import horse_rig

HIND_PIVOT = (-0.75, 0.0)  # hind hoof tip on the ground (y, z): the rear and graze pivot here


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
LEGS = ("FL", "FR", "BL", "BR")


def rot(v, deg):
    a = math.radians(deg)
    c, s = math.cos(a), math.sin(a)
    return (v[0] * c - v[1] * s, v[0] * s + v[1] * c)


def add(a, b):
    return (a[0] + b[0], a[1] + b[1])


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1])


def ang(v):
    return math.degrees(math.atan2(v[1], v[0]))


def wrap(d):
    return (d + 180.0) % 360.0 - 180.0


def dist(a, b):
    return math.hypot(b[0] - a[0], b[1] - a[1])


def cross(o, a, b):
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def fk(angles, loc=(0.0, 0.0), shift=None):
    """Bone points: name -> (head, tail, absolute angle in degrees).

    angles: bone -> pitch. loc: root position. shift: bone -> (dy, dz) moved in the world
    (used for the shoulder blades, which glide on the chest).
    """
    shift = shift or {}
    out = {}
    for name in ORDER:
        parent, h, t = REST[name]
        th = angles.get(name, 0.0)
        if parent is None:
            head, a = loc, th
        else:
            _ph, pt, pa = out[parent]
            head = add(add(pt, rot(sub(h, REST[parent][2]), pa)), shift.get(name, (0.0, 0.0)))
            a = pa + th
        out[name] = (head, add(head, rot(sub(t, h), a)), a)
    return out


def two_link(base, target, l1, l2, like, low=False):
    """Middle joint of a two-bone chain from base to target. Picks the side of the rest joint `like`;
    with low=True a clearly lower knee/hock wins instead (no frog-leg folds in the gallop)."""
    d = dist(base, target)
    if d > l1 + l2 - 1e-9 or d < abs(l1 - l2) + 1e-9:
        return None
    a = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d)
    h = math.sqrt(max(0.0, l1 * l1 - a * a))
    ux, uy = (target[0] - base[0]) / d, (target[1] - base[1]) / d
    px, py = base[0] + a * ux, base[1] + a * uy
    cands = [(px - side * h * uy, py + side * h * ux) for side in (1.0, -1.0)]
    same = [k for k in cands if cross(base, target, k) * like > 0]
    best = same[0] if same else cands[0]
    if low:
        other = [k for k in cands if k is not best][0]
        if best[1] - other[1] > 0.02:
            best = other
    return best


def leg_angles(f, leg, hoof, hint=None):
    """Pitches that put the hoof tip at `hoof` (y, z), the hoof kept at its rest direction.

    f: fk() of the posed body without the leg's own pitches. Returns {bone: pitch} or None.
    """
    up, lo, pw = f"upper_{leg}", f"lower_{leg}", f"paw_{leg}"
    fet = sub(hoof, sub(REST[pw][2], REST[pw][1]))
    top = f[up][0]
    l1 = dist(REST[up][1], REST[up][2])
    l2 = dist(REST[lo][1], REST[lo][2])
    knee = two_link(top, fet, l1, l2, cross(REST[up][1], REST[lo][2], REST[lo][1]))
    if knee is None:
        return None
    if hint is not None:  # the knee solution nearest the hint (the gallop sets knee-forward / hock-back)
        alt = two_link(top, fet, l1, l2, -cross(REST[up][1], REST[lo][2], REST[lo][1]))
        if alt is not None and dist(alt, hint) < dist(knee, hint):
            knee = alt
    a_up = ang(sub(knee, top)) - ang(sub(REST[up][2], REST[up][1]))
    a_lo = ang(sub(fet, knee)) - ang(sub(REST[lo][2], REST[lo][1]))
    return {up: wrap(a_up - f[up][2]), lo: wrap(a_lo - a_up), pw: wrap(-a_lo)}


def neck_angles(f, muzzle):
    """Neck and head pitches that put the muzzle tip at `muzzle`, or None if out of reach."""
    base = f["neck"][0]
    l1 = dist(REST["neck"][1], REST["neck"][2])
    l2 = dist(REST["head"][1], REST["head"][2])
    knee = two_link(base, muzzle, l1, l2, cross(REST["neck"][1], REST["head"][2], REST["head"][1]))
    if knee is None:
        return None
    a_n = ang(sub(knee, base)) - ang(sub(REST["neck"][2], REST["neck"][1]))
    a_h = ang(sub(muzzle, knee)) - ang(sub(REST["head"][2], REST["head"][1]))
    return {"neck": wrap(a_n - f["chest"][2]), "head": wrap(a_h - a_n)}


def root_loc(pitch, drop, pivot=(0.0, 0.0)):
    """Root position that turns the body about `pivot` and lowers it by `drop` metres."""
    rp = rot(pivot, pitch)
    return (pivot[0] - rp[0], pivot[1] - rp[1] + drop)


def solve(body, pitch, drop, pivot, hooves, muzzle=None, shift=None, hints=None, fwd=0.0):
    """Full pose for one frame, or None when a planted hoof (or the muzzle) is out of reach.

    body: bone -> pitch (spine, chest, neck, head, jaw, ears, tail, ...). hooves: leg -> hoof tip (y, z).
    """
    loc = root_loc(pitch, drop, pivot)
    loc = (loc[0] + fwd, loc[1])  # the whole body moves forward (rear: hips over the hind hooves)
    angles = dict(body)
    angles["root"] = pitch
    f = fk(angles, loc, shift)
    hints = hints or {}
    for leg, target in hooves.items():
        off = hints.get(leg)  # knee offset from the upper joint, metres (y, z)
        hint = None if off is None else add(f[f"upper_{leg}"][0], off)
        res = leg_angles(f, leg, target, hint)
        if res is None:
            return None
        angles.update(res)
    if muzzle is not None:
        res = neck_angles(f, muzzle)
        if res is None:
            return None
        angles.update(res)
    return {"angles": angles, "loc": loc}


def fit_drop(body, pitch, want, pivot, hooves, muzzle=None, shift=None, hints=None, fwd=0.0):
    """The body drop closest to `want` (going down in 2 mm steps) at which every hoof reaches."""
    d = want
    for _ in range(600):
        r = solve(body, pitch, d, pivot, hooves, muzzle, shift, hints, fwd)
        if r is not None:
            return r
        d -= 0.002
    raise RuntimeError(f"no reachable pose from drop {want:.3f} (pitch {pitch:.1f})")
