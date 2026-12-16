"""Lofted quadruped builder (ANIMALS-2): turns a compact anatomy dict into a wild_species spec.

Same method as the horse (horse_mesh_loft._loft): every body part is a faceted loft through stations,
rigid on one bone. A station list carries a bone tag per station; consecutive stations with the same tag
become one loft on that bone (sharing the joint ring with the next group, so there are no gaps).
Legs are bent chains (shoulder/elbow/knee/fetlock, hip/stifle/hock/fetlock); their bones follow the
same bent line, with bone names per docs/ANIMAL_CONTRACT.md.

Anatomy dict keys (metres, Blender axes, +Y forward, +Z up; right side is +X):
  torso:  [(y, top_z, bottom_z, half_width, bone)] rump -> chest
  neck:   [((y, z), half_w, half_d)] withers -> skull, tagged neck
  head:   [((y, z), half_w, top, bottom, colour or None)] poll -> nose tip, tagged head
  jaw:    same form as head, tagged jaw (lower jaw / chin)
  ear:    [((x, y, z), half_w, half_d)] right ear base -> tip (mirrored for ear_L)
  tail:   [((y, z), half_w, half_d, bone)] root -> tip (bones tail_1 / tail_2)
  front/back: {"x": spread, "y": base y, "st": [(dy, z, half_w, half_d, bone, colour or None)]}
          bone is "upper" | "lower" | "paw"; dy is forward offset from the leg's base y
  joints: {"hips": (y, z), "spine": (y, z), "chest": (y, z), "withers": (y, z), "poll": (y, z),
           "nose": (y, z), "jaw": ((y, z), (y, z)), "ear_tip": (x, y, z)}
  extras: [(bone, kind, args...)] with kind "loft" (stations [(p3, rx, rt, rb)], colour, segs)
          or "ell" (radii, centre, colour); mirror=True copies to -X
  coat, belly (colour, z below which torso faces use it), segs
"""
import horse_mesh_loft as loft
import wild_mesh

LEGS = (("FL", "front", -1), ("FR", "front", 1), ("BL", "back", -1), ("BR", "back", 1))


def _colour_fn(colours, coat, belly=None):
    def fn(r_idx, s_i, ang, c):
        i = min(max(r_idx, 0), len(colours) - 1)
        if colours[i]:
            return colours[i]
        if belly and c.z < belly[1]:
            return belly[0]
        return coat
    return fn


def _groups(stations):
    """[(bone, [stations])], each group also gets the first station of the next group (closes the joint)."""
    out = []
    for st in stations:
        if out and out[-1][0] == st["bone"]:
            out[-1][1].append(st)
        else:
            if out:
                out[-1][1].append(st)
            out.append((st["bone"], [st]))
    return out


def _loft_parts(stations, coat, segs, axial=False, belly=None):
    """stations: dicts with p, rx, rt, rb, bone, col. Returns ("bm", bone, factory) parts."""
    parts = []
    groups = _groups(stations)
    for gi, (bone, sts) in enumerate(groups):
        rows = [(s["p"], s["rx"], s["rt"], s["rb"]) for s in sts]
        cols = [s.get("col") for s in sts]

        def make(rows=rows, cols=cols, first=gi == 0, last=gi == len(groups) - 1):
            return loft._loft(rows, coat, segs=segs, face_color=_colour_fn(cols, coat, belly),
                              cap_start=first, cap_end=last, axial_y=axial)
        parts.append(("bm", bone, make))
    return parts


def _st(p, rx, rt, rb, bone, col=None):
    return {"p": p, "rx": rx, "rt": rt, "rb": rb, "bone": bone, "col": col}


def _torso_at(a, y):
    """(half width, bottom z) of the torso at y, linear between stations."""
    t = a["torso"]
    for (y0, _, b0, w0, _), (y1, _, b1, w1, _) in zip(t, t[1:]):
        if y0 <= y <= y1:
            k = (y - y0) / max(y1 - y0, 1e-6)
            return w0 + (w1 - w0) * k, b0 + (b1 - b0) * k
    return t[-1][3], t[-1][2]


def _leg(a, leg, side):
    """Leg stations; where the leg is inside the body its side width is clamped so it does not
    stick out of the flank like a plate (it bulges at most 1.5 cm past the torso)."""
    d = a[side if side in a else "front"]
    x = d["x"] * (1 if leg.endswith("R") else -1)
    sts = []
    for dy, z, hw, hd, b, col in d["st"]:
        tw, tb = _torso_at(a, d["y"] + dy)
        if z > tb:
            hw = min(hw, max(hw * 0.55, tw - d["x"] + 0.015 * a.get("unit", 1.0)))
        sts.append(_st((x, d["y"] + dy, z), hw, hd, hd, f"{b}_{leg}", col))
    return sts


def _leg_bones(sts):
    """upper/lower/paw bones along the bent chain: each bone runs from its group's first station to the next."""
    heads = {}
    for s in sts:
        heads.setdefault(s["bone"], s["p"])
    names = list(heads)
    out = {}
    for i, n in enumerate(names):
        tail = heads[names[i + 1]] if i + 1 < len(names) else sts[-1]["p"]
        out[n] = (heads[n], tail)
    return out


def _mirror(p):
    return (-p[0],) + tuple(p[1:])


def _extras(a):
    parts = []
    for ex in a.get("extras", []):
        bone, kind, args = ex[0], ex[1], ex[2:]
        mirror = kind.endswith("_m")
        kind = kind.removesuffix("_m")
        variants = [(bone, args)]
        if mirror:
            mbone = bone.replace("_R", "_L") if bone.endswith("_R") else bone
            if kind == "loft":
                st, col, segs = args
                variants.append((mbone, ([(_mirror(p), rx, rt, rb) for p, rx, rt, rb in st], col, segs)))
            else:
                radii, c, col = args
                variants.append((mbone, (radii, _mirror(c), col)))
        for b, ar in variants:
            if kind == "loft":
                st, col, segs = ar
                parts.append(("bm", b, lambda st=st, col=col, segs=segs: loft._loft(st, col, segs=segs)))
            else:
                parts.append(("ell", b, ar[0], ar[1], ar[2]))
    return parts


def make_spec(a, style, budget):
    coat, segs = a["coat"], a.get("segs", 10)
    parts = []
    torso = [_st((0.0, y, (t + b) / 2), hw, (t - b) / 2, (t - b) / 2, bone) for y, t, b, hw, bone in a["torso"]]
    parts += _loft_parts(torso, coat, segs, axial=True, belly=a.get("belly"))
    neck = [_st((0.0, y, z), hw, hd, hd, "neck") for (y, z), hw, hd in a["neck"]]
    parts += _loft_parts(neck, coat, segs)
    head = [_st((0.0, y, z), hw, rt, rb, "head", col) for (y, z), hw, rt, rb, col in a["head"]]
    parts += _loft_parts(head, coat, segs)
    jaw = [_st((0.0, y, z), hw, rt, rb, "jaw", col) for (y, z), hw, rt, rb, col in a["jaw"]]
    parts += _loft_parts(jaw, coat, 8)
    for side, sign in (("ear_R", 1), ("ear_L", -1)):
        ear = [_st((p[0] * sign, p[1], p[2]), hw, hd, hd, side) for p, hw, hd in a["ear"]]
        parts += _loft_parts(ear, a.get("ear_col", coat), 6)
    tail = [_st((0.0, y, z), hw, hd, hd, bone, col) for (y, z), hw, hd, bone, col in a["tail"]]
    parts += _loft_parts(tail, a.get("tail_col", coat), 8)
    leg_bones = {}
    for leg, side, _ in LEGS:
        sts = _leg(a, leg, side)
        parts += _loft_parts(sts, coat, a.get("leg_segs", 8))
        leg_bones[leg] = ("chest" if side == "front" else "hips", _leg_bones(sts))
    parts += _extras(a)

    j = a["joints"]

    def p2(yz):
        return (0.0, yz[0], yz[1])
    ex, ey, ez = a["ear"][0][0]
    tx, ty, tz = a["ear"][-1][0]
    tails = [p2(t[0]) for t in a["tail"]]
    mid_tail = tails[len(tails) // 2]
    bones = {
        "root": (None, (0.0, 0.0, 0.0), (0.0, 0.0, 0.10)),
        "hips": ("root", p2(j["hips"]), p2(j["spine"])),
        "spine": ("hips", p2(j["spine"]), p2(j["chest"])),
        "chest": ("spine", p2(j["chest"]), p2(j["withers"])),
        "neck": ("chest", p2(j["withers"]), p2(j["poll"])),
        "head": ("neck", p2(j["poll"]), p2(j["nose"])),
        "jaw": ("head", p2(j["jaw"][0]), p2(j["jaw"][1])),
        "ear_L": ("head", (-ex, ey, ez), (-tx, ty, tz)),
        "ear_R": ("head", (ex, ey, ez), (tx, ty, tz)),
        "tail_1": ("hips", tails[0], mid_tail),
        "tail_2": ("tail_1", mid_tail, tails[-1]),
    }
    return {"style": style, "bones": bones, "leg_bones": leg_bones, "parts": parts, "lofted": True,
            "coat": coat, "budget": budget}


def triangle_count(mesh_obj):
    return wild_mesh.triangle_count(mesh_obj)


def scaled(a, s):
    """Copy of an anatomy dict with every length multiplied by s (strings and None stay)."""
    def walk(v):
        if isinstance(v, (int, float)) and not isinstance(v, bool):
            return v * s
        if isinstance(v, tuple):
            return tuple(walk(x) for x in v)
        if isinstance(v, list):
            return [walk(x) for x in v]
        if isinstance(v, dict):
            return {k: (v[k] if k in ("segs", "leg_segs") else walk(v[k])) for k in v}
        return v
    out = walk(a)
    out["unit"] = a.get("unit", 1.0) * s
    return out


def shift_head(a, dy, dz):
    """Moves the head (with jaw, ears, eyes, horns) by (dy, dz) and the neck's last station with it:
    a shorter or lower neck without retyping the head."""
    def mv(p):
        return (p[0], p[1] + dy, p[2] + dz) if len(p) == 3 else (p[0] + dy, p[1] + dz)
    a = dict(a)
    a["head"] = [(mv(p),) + tuple(r) for p, *r in a["head"]]
    a["jaw"] = [(mv(p),) + tuple(r) for p, *r in a["jaw"]]
    a["ear"] = [(mv(p),) + tuple(r) for p, *r in a["ear"]]
    n = list(a["neck"])
    n[-1] = (mv(n[-1][0]),) + tuple(n[-1][1:])
    if len(n) > 2:
        n[-2] = ((n[-2][0][0] + dy * 0.5, n[-2][0][1] + dz * 0.5),) + tuple(n[-2][1:])
    a["neck"] = n
    j = dict(a["joints"])
    j["poll"], j["nose"] = mv(j["poll"]), mv(j["nose"])
    j["jaw"] = (mv(j["jaw"][0]), mv(j["jaw"][1]))
    a["joints"] = j
    ex = []
    for e in a.get("extras", []):
        if e[0] in ("head", "jaw", "ear_R", "ear_L"):
            if e[1].startswith("ell"):
                e = (e[0], e[1], e[2], mv(e[3]), e[4])
            else:
                e = (e[0], e[1], [(mv(p),) + tuple(r) for p, *r in e[2]], e[3], e[4])
        ex.append(e)
    a["extras"] = ex
    return a


def lower(a, dz):
    """Lower stance: body, head and tail drop by dz, legs shrink to match (paws stay on the ground)."""
    def d2(p):
        return (p[0], p[1] - dz)

    def d3(p):
        return (p[0], p[1], p[2] - dz)
    a = dict(a)
    a["torso"] = [(y, t - dz, b - dz, w, bn) for y, t, b, w, bn in a["torso"]]
    for k in ("neck", "head", "jaw", "tail"):
        a[k] = [(d2(p),) + tuple(r) for p, *r in a[k]]
    a["ear"] = [(d3(p),) + tuple(r) for p, *r in a["ear"]]
    j = {k: ((d2(v[0]), d2(v[1])) if k == "jaw" else (d3(v) if len(v) == 3 else d2(v))) for k, v in a["joints"].items()}
    a["joints"] = j
    if a.get("belly"):
        a["belly"] = (a["belly"][0], a["belly"][1] - dz)
    for side in ("front", "back"):
        leg = dict(a[side])
        top = leg["st"][0][1]
        leg["st"] = [(dy, z * (1 - dz / top), hw, hd, b, c) for dy, z, hw, hd, b, c in leg["st"]]
        a[side] = leg
    ex = []
    for e in a.get("extras", []):
        if e[1].startswith("ell"):
            e = (e[0], e[1], e[2], d3(e[3]), e[4])
        else:
            e = (e[0], e[1], [(d3(p),) + tuple(r) for p, *r in e[2]], e[3], e[4])
        ex.append(e)
    a["extras"] = ex
    return a
