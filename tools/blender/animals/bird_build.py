"""Lofted birds (ANIMALS-2): chicken and crow, same faceted loft method as the horse.

body(p, legs=True) returns (body_bms, leg_bms): the body parts (to pitch/move as one) and the legs.
p keys (metres, +Y forward, +Z up, right side +X):
  body: [(y, z, half_w, top, bottom)] tail end -> breast (axial loft)
  neck, head, beak: [((y, z), r)] or [((y, z), rx, rt, rb)] centre-line lofts
  wing: [((x, y, z), thick, height)] right folded wing, shoulder -> tip (mirrored)
  tail: [[((x, y, z), r_side, r_up)]] feathers; legs: {"x", "hip_z", "y", "toe": length}
  colours: coat, wing, tail, beak, leg, eye; dots: [(radii, centre, colour, mirror)]
"""
import common  # noqa: E402
import horse_mesh_loft as loft


def _rows(stations):
    out = []
    for st in stations:
        p = st[0]
        p3 = p if len(p) == 3 else (0.0, p[0], p[1])
        r = st[1:]
        rx, rt, rb = (r[0], r[0], r[0]) if len(r) == 1 else (r[0], r[1], r[1] if len(r) == 2 else r[2])
        out.append((p3, rx, rt, rb))
    return out


def _l(stations, col, segs=8, axial=False):
    return loft._loft(_rows(stations), col, segs=segs, axial_y=axial)


def _mx(stations):
    return [(((-st[0][0],) + tuple(st[0][1:])),) + tuple(st[1:]) for st in stations]


def body(p, legs=True):
    c = p["colours"]
    out = [loft._loft([((0.0, y, z), w, t, b) for y, z, w, t, b in p["body"]], c["coat"], segs=10, axial_y=True),
           _l(p["neck"], c["coat"]), _l(p["head"], c["coat"]), _l(p["beak"], c["beak"], segs=6)]
    out += [_l(p["wing"], c["wing"], segs=6), _l(_mx(p["wing"]), c["wing"], segs=6)]
    out += [_l(f, c["tail"], segs=5) for f in p["tail"]]
    for radii, centre, col, mirror in p.get("dots", []):
        cs = [centre, (-centre[0],) + tuple(centre[1:])] if mirror else [centre]
        out += [common.make_icosphere(subdiv=1, radius=radii, loc=cc, color=col) for cc in cs]
    leg_bms = []
    if legs:
        lg = p["legs"]
        for sx in (-1.0, 1.0):
            x, y, top = sx * lg["x"], lg["y"], lg["hip_z"]
            r = lg["r"]
            leg_bms.append(_l([((x, y, top), r), ((x, y + 0.004, top * 0.45), r * 0.8), ((x, y + 0.006, r), r * 0.85)],
                              c["leg"], segs=6))
            toe = lg["toe"]
            for dx, dy in ((-0.45, 1.0), (0.0, 1.1), (0.45, 1.0), (0.0, -0.5)):
                leg_bms.append(_l([((x, y + 0.006, r * 0.8), r * 0.7), ((x + sx * dx * toe * 0.5, y + dy * toe, r * 0.35), r * 0.35)],
                                  c["leg"], segs=5))
    return out, leg_bms


CHICKEN = {
    "colours": {"coat": "white", "wing": "bone_white", "tail": "white", "beak": "wheat_gold", "leg": "wheat_gold"},
    "body": [(-0.135, 0.27, 0.02, 0.02, 0.02), (-0.10, 0.25, 0.075, 0.06, 0.07), (-0.05, 0.23, 0.095, 0.08, 0.09),
             (0.02, 0.22, 0.10, 0.08, 0.10), (0.07, 0.24, 0.085, 0.07, 0.09), (0.10, 0.27, 0.055, 0.05, 0.06),
             (0.115, 0.29, 0.02, 0.02, 0.02)],
    "neck": [((0.05, 0.28), 0.05), ((0.085, 0.34), 0.036), ((0.10, 0.38), 0.03)],
    "head": [((0.09, 0.39), 0.02), ((0.105, 0.40), 0.03, 0.028, 0.026), ((0.13, 0.395), 0.022, 0.02, 0.02),
             ((0.142, 0.39), 0.01)],
    "beak": [((0.138, 0.39), 0.011, 0.009, 0.008), ((0.158, 0.384), 0.005, 0.004, 0.004), ((0.168, 0.38), 0.001)],
    "wing": [((0.085, 0.06, 0.265), 0.012, 0.045), ((0.098, -0.01, 0.255), 0.016, 0.055),
             ((0.092, -0.09, 0.265), 0.01, 0.032), ((0.078, -0.13, 0.28), 0.003, 0.008)],
    "tail": [[((sx * 0.015, -0.11, 0.28), 0.01, 0.035), ((sx * 0.03, -0.165, 0.35), 0.008, 0.04),
              ((sx * 0.035, -0.155, 0.42), 0.002, 0.01)] for sx in (-1.0, 0.0, 1.0)]
            + [[((sx * 0.02, -0.10, 0.27), 0.008, 0.025), ((sx * 0.05, -0.18, 0.31), 0.006, 0.03),
                ((sx * 0.06, -0.20, 0.36), 0.002, 0.008)] for sx in (-1.0, 1.0)],
    "dots": [((0.006, 0.012, 0.016), (0.0, 0.095, 0.428), "red_paint", False),
             ((0.006, 0.013, 0.02), (0.0, 0.112, 0.435), "red_paint", False),
             ((0.006, 0.011, 0.016), (0.0, 0.128, 0.428), "red_paint", False),
             ((0.006, 0.01, 0.016), (0.0, 0.137, 0.365), "red_paint", False),  # wattle
             ((0.006, 0.006, 0.006), (0.022, 0.118, 0.40), "gun_black", True),  # eyes
             ((0.035, 0.05, 0.05), (0.04, 0.0, 0.165), "white", True)],  # feathered thighs
    "legs": {"x": 0.04, "y": 0.0, "hip_z": 0.15, "r": 0.01, "toe": 0.055},
}

CROW = {  # body only, centred at the origin (crows.py pitches and places it)
    "colours": {"coat": "gun_black", "wing": "glass_dark", "tail": "tire_black", "beak": "tire_black", "leg": "pants_dark"},
    "body": [(-0.12, 0.0, 0.02, 0.015, 0.015), (-0.09, 0.0, 0.055, 0.05, 0.05), (-0.02, 0.0, 0.068, 0.068, 0.07),
             (0.05, 0.01, 0.065, 0.065, 0.068), (0.10, 0.03, 0.045, 0.045, 0.05), (0.125, 0.045, 0.02, 0.02, 0.02)],
    "neck": [((0.09, 0.03), 0.045), ((0.12, 0.05), 0.038)],
    "head": [((0.10, 0.055), 0.025), ((0.125, 0.06), 0.045, 0.045, 0.042), ((0.155, 0.06), 0.035, 0.032, 0.03),
             ((0.17, 0.056), 0.012)],
    "beak": [((0.16, 0.058), 0.017, 0.016, 0.014), ((0.19, 0.052), 0.009, 0.008, 0.007), ((0.215, 0.044), 0.002)],
    "wing": [((0.05, 0.07, 0.03), 0.012, 0.03), ((0.058, 0.0, 0.025), 0.014, 0.038),
             ((0.05, -0.10, 0.02), 0.01, 0.026), ((0.035, -0.20, 0.012), 0.003, 0.008)],
    "tail": [[((sx * 0.012, -0.11, 0.0), 0.022, 0.006), ((sx * 0.025, -0.20, -0.01), 0.026, 0.005),
              ((sx * 0.03, -0.25, -0.012), 0.006, 0.002)] for sx in (-1.0, 0.0, 1.0)],
    "dots": [((0.009, 0.009, 0.009), (0.034, 0.15, 0.072), "glass_dark", True)],
    "legs": {"x": 0.03, "y": 0.0, "hip_z": 0.12, "r": 0.007, "toe": 0.04},
}
