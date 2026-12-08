"""Rotland motorbike (HQ rebuild): long, low scrap sport bike.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/motorbike.py
Outputs (assets/models/vehicles/): motorbike_<livery>.glb (body + collider + markers),
motorbike_wheel_front.glb / motorbike_wheel_rear.glb (origin at wheel centre, axle X),
motorbike_wreck.glb. Previews: docs/screenshots/hq/motorbike_*.png
Contract: docs/VEHICLE_CONTRACT.md (motorbike section) - same names and markers as R98.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "vehicles")
SHOTS = os.path.join(kit.ROOT, "docs", "screenshots", "hq")

FRONT_Y, REAR_Y = 0.72, -0.72
FRONT_R, REAR_R = 0.33, 0.34
FRONT_HW, REAR_HW = 0.078, 0.102

FIXED = {
    "frame": "#1b1b1d", "engine": "#3d3d40", "engine_dark": "#262628", "metal": "#6c6b69",
    "chrome": "#b4b2ac", "seat": "#3b2a22", "seat_seam": "#2a1d17", "belly": "#8a4b27",
    "can": "#9c2b21", "can_dark": "#6e1d17", "strap": "#4b3322", "buckle": "#9a9488",
    "glass": "#33414c", "light": "#f1e6bf", "tail_light": "#b3191a", "rubber": "#262220",
    "tyre": "#2b2724", "disc": "#36332f", "rivet": "#7d5a3a", "plate": "#5a544d",
    "plate_rust": "#7a4a2c", "vent": "#121213", "grip": "#1d1a18",
}

LIVERIES = [
    ("black_gold", {"body": "#1e1e21", "body2": "#202022", "accent": "#c9a043", "trim": "#a88a4a"}),
    ("rust_camo", {"body": "#7a4426", "body2": "#5a3a22", "accent": "#c9a043", "trim": "#6c6b69"}),
    ("hazard", {"body": "#d0a72e", "body2": "#2a2a2c", "accent": "#1e1e21", "trim": "#d0702a"}),
    ("zombie_hunter", {"body": "#4d5a33", "body2": "#3a4229", "accent": "#7a1c1a", "trim": "#8aa05a"}),
    ("white_race", {"body": "#d9d7d0", "body2": "#2a2a2c", "accent": "#2d5aa8", "trim": "#b3191a"}),
    ("blood_red", {"body": "#9e1f1c", "body2": "#2a2a2c", "accent": "#c9a043", "trim": "#1e1e21"}),
]
WRECK = {"body": "#6e4128", "body2": "#4a3828", "accent": "#7d6a48", "trim": "#5a544d"}

MARKERS = [
    ("seat_rider", (0.0, -0.24, 1.00)),
    ("grip_L", (-0.31, 0.37, 0.95)),
    ("grip_R", (0.31, 0.37, 0.95)),
    ("wheel_front", (0.0, FRONT_Y, FRONT_R)),
    ("wheel_rear", (0.0, REAR_Y, REAR_R)),
    ("headlight", (0.0, 0.97, 0.84)),
    ("exhaust", (0.235, -0.88, 0.57)),
    ("fuel_can", (0.0, -0.66, 1.12)),
    ("footpeg_L", (-0.22, -0.16, 0.36)),
    ("footpeg_R", (0.22, -0.16, 0.36)),
]

PI = math.pi


def lerp(a, b, t):
    return a + (b - a) * max(0.0, min(1.0, t))


# ---------------------------------------------------------------- panels (shape functions)
def nose_hw(y, z):
    return lerp(0.215, 0.055, (y - 0.40) / 0.64) - 0.04 * max(0.0, (z - 0.92) / 0.12)


def tank_hw(y, z):
    return lerp(0.195, 0.115, (z - 0.78) / 0.30)


def seat_hw(y, z):
    return lerp(0.155, 0.135, (-y - 0.05) / 0.45)


def tail_hw(y, z):
    return lerp(0.150, 0.045, (-y - 0.42) / 0.58)


def side_hw(y, z):
    return 0.165


def belly_hw(y, z):
    return lerp(0.105, 0.175, (z - 0.12) / 0.24)


def stripe(name, side, a, b, t, hw, color, lift=0.004):
    """Flat band lying on a tapered side panel from a to b (y, z), height t."""
    corners = [a, b, (b[0], b[1] + t), (a[0], a[1] + t)]
    outer = [(side * (hw(y, z) + lift), y, z) for y, z in corners]
    inner = [(side * (hw(y, z) - 0.004), y, z) for y, z in corners]
    v = outer + inner
    f = [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)]
    return kit.mesh_obj(name, v, f, color, tone=0.03)


def plate(name, side, y, z, w, h, rot, hw, c, rusty=False):
    x = hw(y, z) + 0.004
    return kit.plate_on_x(name, side, x, y, z, w, h, c["plate_rust"] if rusty else c["plate"],
                          c["rivet"], rot=rot)


def body_parts(liv, wreck=False):
    c = dict(FIXED)
    c.update(liv)
    if wreck:
        c.update({"chrome": "#7d6f60", "engine": "#4a3f36", "seat": "#2f241e", "can": "#6e2a1c",
                  "glass": "#3a3a36", "light": "#8a8270", "frame": "#3a2a20"})
    P = []

    # --- nose fairing (wraps down the sides behind the front wheel)
    nose = [(1.04, 0.845), (0.94, 0.765), (0.78, 0.74), (0.58, 0.68), (0.43, 0.60), (0.33, 0.48),
            (0.22, 0.44), (0.15, 0.56), (0.20, 0.76), (0.34, 0.92), (0.50, 0.99), (0.66, 1.00),
            (0.84, 0.955), (0.96, 0.895)]
    P.append(kit.prism("nose", nose, nose_hw, c["body"], bev=0.012))
    # nose underside lip + vents
    for i in range(3):
        y = 0.47 + i * 0.05
        for s in (-1, 1):
            P.append(kit.box("vent", (0.006, 0.020, 0.075), loc=(s * (nose_hw(y, 0.74) + 0.003), y, 0.74),
                             rot=(0.45, 0, 0), color=c["vent"], tone=0.0))
    # headlights: two angular lenses + a dark surround
    for s in (-1, 1):
        P.append(kit.box("lamp", (0.060, 0.03, 0.045), loc=(s * 0.042, 0.975, 0.812), rot=(-0.55, 0, s * 0.35),
                         color=c["light"], tone=0.0, bev=0.006))
    P.append(kit.box("lamp_frame", (0.15, 0.02, 0.06), loc=(0, 0.965, 0.805), rot=(-0.55, 0, 0),
                     color=c["vent"], tone=0.0, bev=0.005))
    # windscreen leaning back ~35 degrees
    screen = [(0.86, 0.945), (0.66, 1.15), (0.635, 1.135), (0.82, 0.930)]
    P.append(kit.prism("screen", screen, lambda y, z: lerp(0.115, 0.08, (z - 0.95) / 0.22), c["glass"],
                       tone=0.02))
    # dash between the bars
    P.append(kit.box("dash", (0.16, 0.06, 0.06), loc=(0, 0.58, 1.03), rot=(0.6, 0, 0), color=c["vent"],
                     bev=0.008))
    P.append(kit.cyl("gauge", 0.026, 0.01, loc=(0.03, 0.575, 1.063), rot=(0.6, 0, 0), color="#c8c0a0",
                     segs=10, tone=0.0))

    # --- tank hump
    tank = [(0.44, 0.92), (0.32, 1.04), (0.16, 1.085), (0.00, 1.065), (-0.09, 0.99), (-0.07, 0.80),
            (0.10, 0.76), (0.32, 0.80)]
    P.append(kit.prism("tank", tank, tank_hw, c["body"], bev=0.018, segs=2))
    P.append(kit.cyl("fuel_cap", 0.038, 0.02, loc=(0, 0.17, 1.088), color=c["trim"], segs=12, bev=0.004))
    P.append(kit.cyl("fuel_cap_ring", 0.05, 0.008, loc=(0, 0.17, 1.078), color=c["chrome"], segs=12))
    # --- seat (thick padded) with seams
    seat = [(-0.03, 0.97), (-0.10, 1.005), (-0.40, 1.00), (-0.50, 1.04), (-0.54, 0.96), (-0.45, 0.91),
            (-0.06, 0.91)]
    s_obj = kit.prism("seat", seat, seat_hw, c["seat"], bev=0.03, segs=3, tone=0.07)
    P.append(s_obj)
    for y in (-0.16, -0.27, -0.38):
        P.append(kit.box("seam", (0.29, 0.010, 0.012), loc=(0, y, 1.006), color=c["seat_seam"], tone=0.0))
    # --- side panel under the seat (fills down to the swingarm)
    side = [(0.20, 0.62), (0.14, 0.86), (-0.10, 0.92), (-0.46, 0.90), (-0.64, 0.84), (-0.52, 0.68),
            (-0.32, 0.58), (-0.10, 0.56)]
    P.append(kit.prism("side", side, side_hw, c["body2"], bev=0.012))
    # --- tail wedge rising to a point
    tail = [(-0.40, 0.88), (-0.52, 0.985), (-0.72, 1.03), (-1.00, 1.12), (-1.03, 1.075), (-0.86, 0.95),
            (-0.64, 0.82), (-0.45, 0.79)]
    P.append(kit.prism("tail", tail, tail_hw, c["body"], bev=0.012))
    P.append(kit.box("tail_light", (0.07, 0.03, 0.03), loc=(0, -1.02, 1.08), rot=(-0.5, 0, 0),
                     color=c["tail_light"], tone=0.0))
    # rear hugger + plate bracket

    # --- gold stripes: two parallel bands on the tank + fairing, one pair on the tail
    for s in (-1, 1):
        P.append(stripe("st_tank1", s, (0.34, 0.935), (-0.03, 0.865), 0.026, tank_hw, c["accent"]))
        P.append(stripe("st_tank2", s, (0.36, 0.885), (-0.01, 0.815), 0.018, tank_hw, c["accent"]))
        P.append(stripe("st_nose", s, (0.92, 0.905), (0.58, 0.815), 0.022, nose_hw, c["accent"]))
        P.append(stripe("st_tail1", s, (-0.62, 0.885), (-0.54, 0.945), 0.020, tail_hw, c["accent"]))
        P.append(stripe("st_tail2", s, (-0.68, 0.895), (-0.60, 0.955), 0.020, tail_hw, c["accent"]))

    # --- frame: twin spars, downtubes, subframe
    head = (0.0, 0.50, 0.93)
    for s in (-1, 1):
        P.append(kit.tube("spar", (s * 0.06, 0.50, 0.90), (s * 0.15, 0.05, 0.70), 0.032, c["frame"], segs=6))
        P.append(kit.tube("spar2", (s * 0.15, 0.05, 0.70), (s * 0.14, -0.17, 0.50), 0.034, c["frame"], segs=6))
        P.append(kit.tube("sub", (s * 0.12, -0.10, 0.70), (s * 0.08, -0.80, 0.92), 0.016, c["frame"], segs=6))
        P.append(kit.tube("down", (s * 0.05, 0.48, 0.84), (s * 0.10, 0.27, 0.30), 0.022, c["frame"], segs=6))
    P.append(kit.cyl("head", 0.04, 0.16, loc=head, rot=(-0.35, 0, 0), color=c["frame"], segs=10))

    # --- engine: crankcase, finned cylinder, round side cover, sprocket, chain
    case = [(0.24, 0.27), (0.27, 0.46), (0.15, 0.60), (-0.12, 0.62), (-0.20, 0.48), (-0.16, 0.26),
            (0.02, 0.21)]
    P.append(kit.prism("case", case, lambda y, z: 0.125, c["engine"], bev=0.012))
    P.append(kit.box("cyl_block", (0.20, 0.17, 0.20), loc=(0, 0.17, 0.66), rot=(-0.35, 0, 0),
                     color=c["engine_dark"], bev=0.01))
    for i in range(5):
        P.append(kit.box("fin", (0.25, 0.20, 0.012), loc=(0, 0.17 + i * 0.015, 0.59 + i * 0.035),
                         rot=(-0.35, 0, 0), color=c["engine"], tone=0.03))
    P.append(kit.cyl_x("cover_R", 0.105, 0.035, (0.142, 0.03, 0.40), c["metal"], segs=16, bev=0.008))
    P.append(kit.cyl_x("cover_R2", 0.06, 0.02, (0.165, 0.03, 0.40), c["chrome"], segs=12))
    for i in range(8):
        a = 2 * PI * i / 8
        P.append(kit.cyl_x("bolt", 0.010, 0.014, (0.164, 0.03 + 0.085 * math.cos(a), 0.40 + 0.085 * math.sin(a)),
                           c["trim"], segs=6, tone=0.0))
    P.append(kit.cyl_x("cover_L", 0.08, 0.03, (-0.142, -0.08, 0.40), c["metal"], segs=14, bev=0.006))
    P.append(kit.cyl_x("sprocket_f", 0.05, 0.012, (-0.150, -0.12, 0.40), c["engine_dark"], segs=12))
    P.append(kit.cyl_x("sprocket_r", 0.11, 0.012, (-0.150, REAR_Y, REAR_R), c["engine_dark"], segs=18))
    for z0, z1 in ((0.45, 0.45), (0.35, 0.23)):
        P.append(kit.tube("chain", (-0.150, -0.12, z0), (-0.150, REAR_Y, z1 + (0.0 if z0 == 0.45 else 0.0)),
                          0.009, "#2c2a28", segs=5))
    # radiator behind the nose
    P.append(kit.box("radiator", (0.30, 0.05, 0.24), loc=(0, 0.33, 0.58), rot=(-0.3, 0, 0), color=c["engine_dark"]))
    # belly pan (rusty) with rivets
    belly = [(0.32, 0.32), (0.22, 0.14), (-0.08, 0.12), (-0.22, 0.20), (-0.20, 0.30), (0.20, 0.36)]
    P.append(kit.prism("belly", belly, belly_hw, c["belly"], bev=0.01, tone=0.12))
    for i in range(5):
        y = 0.20 - i * 0.08
        for s in (-1, 1):
            P.append(kit.cyl_x("belly_rivet", 0.008, 0.008, (s * (belly_hw(y, 0.22) + 0.004), y, 0.22),
                               c["rivet"], segs=6, tone=0.0))

    # --- swingarm + rear shock
    for s in (-1, 1):
        P.append(kit.tube("swing", (s * 0.12, -0.16, 0.48), (s * 0.12, REAR_Y, REAR_R), 0.030, c["frame"], segs=6))
        P.append(kit.cyl_x("axle_nut", 0.025, 0.03, (s * 0.135, REAR_Y, REAR_R), c["chrome"], segs=6))
    P.append(kit.tube("swing_brace", (-0.12, -0.40, 0.42), (0.12, -0.40, 0.42), 0.02, c["frame"], segs=6))
    P.append(kit.tube("shock", (0, -0.30, 0.45), (0, -0.20, 0.78), 0.018, c["chrome"], segs=8))
    for i in range(6):
        t = 0.15 + i * 0.13
        P.append(kit.cyl("spring", 0.036, 0.012, loc=(0, -0.30 + 0.10 * t, 0.45 + 0.33 * t), rot=(-0.29, 0, 0),
                         color=c["trim"], segs=10, tone=0.0))
    # rear hugger over the wheel
    P.append(arc_fender("hugger", REAR_Y, REAR_R + 0.05, 0.10, 0.35 * PI, 0.62 * PI, c["body2"]))

    # --- front fork, clamps, fender, brake caliper
    axle = (FRONT_Y, FRONT_R)
    top = (0.475, 1.00)
    for s in (-1, 1):
        mid = (lerp(axle[0], top[0], 0.45), lerp(axle[1], top[1], 0.45))
        P.append(kit.tube("slider", (s * 0.105, axle[0], axle[1]), (s * 0.105, mid[0], mid[1]), 0.034,
                          c["engine_dark"], segs=10))
        P.append(kit.tube("stanchion", (s * 0.105, mid[0], mid[1]), (s * 0.105, top[0], top[1]), 0.024,
                          c["chrome"], segs=10))
        P.append(kit.cyl_x("fork_cap", 0.03, 0.03, (s * 0.12, FRONT_Y, FRONT_R), c["chrome"], segs=6))
        P.append(kit.box("caliper", (0.03, 0.08, 0.10), loc=(s * 0.095, FRONT_Y - 0.12, FRONT_R + 0.16),
                         rot=(-0.6, 0, 0), color=c["trim"], bev=0.006))
    for z, y in ((0.95, 0.49), (0.80, 0.545)):
        P.append(kit.box("clamp", (0.27, 0.07, 0.035), loc=(0, y, z), rot=(-0.35, 0, 0), color=c["frame"],
                         bev=0.008))
    P.append(arc_fender("fender", FRONT_Y, FRONT_R + 0.045, 0.085, 0.30 * PI, 0.75 * PI, c["body"], front=True))

    # --- clip-on bars, grips, levers, mirrors-free
    for s in (-1, 1):
        P.append(kit.tube("bar", (s * 0.10, 0.48, 0.985), (s * 0.27, 0.40, 0.955), 0.016, c["frame"], segs=8))
        P.append(kit.tube("grip", (s * 0.24, 0.415, 0.960), (s * 0.335, 0.365, 0.948), 0.022, c["grip"], segs=8))
        P.append(kit.tube("lever", (s * 0.20, 0.43, 0.965), (s * 0.32, 0.43, 0.94), 0.007, c["chrome"], segs=5))
        P.append(kit.box("master", (0.04, 0.03, 0.03), loc=(s * 0.19, 0.44, 0.995), color=c["engine_dark"],
                         bev=0.005))

    # --- exhaust: header + big angled silver can with clamps and a heat shield
    P.append(kit.pipe("header", [(0.10, 0.27, 0.45), (0.15, 0.28, 0.26), (0.17, 0.12, 0.18),
                                 (0.19, -0.12, 0.24), (0.21, -0.24, 0.31)], 0.030, c["chrome"], segs=8))
    a, b = (0.212, -0.22, 0.31), (0.235, -0.88, 0.57)
    P.append(kit.tube("can", a, b, 0.072, c["chrome"], segs=8, r1=0.066, tone=0.07))
    P.append(kit.tube("can_end", b, (0.237, -0.91, 0.582), 0.056, c["engine_dark"], segs=8))
    P.append(kit.tube("can_hole", (0.237, -0.905, 0.58), (0.238, -0.915, 0.584), 0.034, c["vent"], segs=8))
    for t in (0.18, 0.72):
        p = tuple(a[i] + (b[i] - a[i]) * t for i in range(3))
        q = tuple(a[i] + (b[i] - a[i]) * (t + 0.04) for i in range(3))
        P.append(kit.tube("clamp", p, q, 0.078, c["engine_dark"], segs=8))
    P.append(kit.tube("can_bracket", (0.23, -0.70, 0.55), (0.12, -0.72, 0.86), 0.012, c["frame"], segs=5))
    P.append(kit.box("heat_shield", (0.02, 0.24, 0.07), loc=(0.29, -0.52, 0.48), rot=(0.37, 0, 0),
                     color=c["plate_rust"], tone=0.1))
    for dy in (-0.09, 0.09):
        P.append(kit.cyl_x("hs_rivet", 0.008, 0.01, (0.302, -0.52 + dy, 0.48 + dy * 0.39), c["rivet"], segs=6))

    # --- footpegs, kickstand
    for s in (-1, 1):
        P.append(kit.tube("peg", (s * 0.16, -0.16, 0.36), (s * 0.26, -0.16, 0.36), 0.014, c["rubber"], segs=6))
        P.append(kit.box("peg_plate", (0.012, 0.10, 0.10), loc=(s * 0.16, -0.18, 0.40), rot=(0.4, 0, 0),
                         color=c["metal"], bev=0.004))
    P.append(kit.tube("kickstand", (-0.15, -0.06, 0.30), (-0.27, -0.03, 0.03), 0.014, c["frame"], segs=6))

    # --- fuel can strapped on the tail
    P.append(kit.box("can_body", (0.24, 0.20, 0.15), loc=(0, -0.66, 1.105), rot=(0.12, 0, 0), color=c["can"],
                     bev=0.012, tone=0.06))
    for s in (-1, 1):
        P.append(kit.box("can_x", (0.006, 0.20, 0.018), loc=(s * 0.123, -0.66, 1.105), rot=(0.12 + 0.55, 0, 0),
                         color=c["can_dark"], tone=0.0))
        P.append(kit.box("can_x", (0.006, 0.20, 0.018), loc=(s * 0.123, -0.66, 1.105), rot=(0.12 - 0.55, 0, 0),
                         color=c["can_dark"], tone=0.0))
    for dx in (-0.06, 0.0, 0.06):
        P.append(kit.box("can_handle", (0.016, 0.10, 0.016), loc=(dx, -0.68, 1.205), rot=(0.12, 0, 0),
                         color=c["can_dark"], tone=0.0))
    P.append(kit.cyl("can_cap", 0.022, 0.03, loc=(0.0, -0.58, 1.19), rot=(0.4, 0, 0), color=c["can_dark"], segs=8))
    for y in (-0.62, -0.71):
        P.append(kit.box("strap", (0.27, 0.032, 0.006), loc=(0, y, 1.185 + (y + 0.66) * 0.12), rot=(0.12, 0, 0),
                         color=c["strap"], tone=0.04))
        for s in (-1, 1):
            P.append(kit.box("strap_side", (0.006, 0.032, 0.17), loc=(s * 0.135, y, 1.10), color=c["strap"], tone=0.04))
        P.append(kit.box("buckle", (0.035, 0.04, 0.012), loc=(0.09, y, 1.19 + (y + 0.66) * 0.12), color=c["buckle"],
                         tone=0.0))

    # --- bolted scrap plates (6-8, at angles) + edge rivets
    for s in (-1, 1):
        P += plate("pl_nose", s, 0.56, 0.86, 0.11, 0.09, 0.25 * s, nose_hw, c)
        P += plate("pl_side", s, -0.20, 0.72, 0.13, 0.10, -0.15, side_hw, c, rusty=(s > 0))
        P += plate("pl_tail", s, -0.80, 0.97, 0.10, 0.07, 0.4, tail_hw, c, rusty=(s < 0))
    P += plate("pl_tank", 1, 0.20, 0.835, 0.09, 0.06, -0.1, tank_hw, c)
    P += plate("pl_nose2", -1, 0.36, 0.66, 0.08, 0.10, 0.1, nose_hw, c, rusty=True)
    for i in range(6):
        y = 0.30 - i * 0.12
        for s in (-1, 1):
            P.append(kit.cyl_x("edge_rivet", 0.007, 0.008, (s * (side_hw(y, 0.6) + 0.004), y, 0.60 + i * 0.012),
                               c["trim"], segs=6, tone=0.0))
    return P


def arc_fender(name, y0, r, hw, a0, a1, color, front=False, segs=10):
    """Curved fender shell over a wheel; angles measured from +Y (front) towards +Z."""
    inner, outer = [], []
    for i in range(segs + 1):
        a = a0 + (a1 - a0) * i / segs
        y, z = math.cos(a), math.sin(a)
        if not front:
            y = -y
        inner.append((y0 + y * r, (REAR_R if not front else FRONT_R) + z * r))
        outer.append((y0 + y * (r + 0.018), (REAR_R if not front else FRONT_R) + z * (r + 0.018)))
    prof = outer + list(reversed(inner))
    return kit.prism(name, prof, lambda y, z: hw, color, bev=0.004)


# ---------------------------------------------------------------- wheel
def wheel(r, hw, wreck=False):
    """Chunky tyre with blocky tread, riveted disc covers and a hub. Origin at centre, axle X."""
    tyre_c = "#2b2724" if not wreck else "#33302c"
    disc_c = FIXED["disc"] if not wreck else "#5a3a26"
    rivet_c = FIXED["rivet"]
    P = []
    rin = r * 0.66
    prof = [(-hw * 0.70, rin), (-hw, rin + 0.035), (-hw, r - 0.055), (-hw * 0.78, r - 0.018), (-hw * 0.35, r - 0.004),
            (hw * 0.35, r - 0.004), (hw * 0.78, r - 0.018), (hw, r - 0.055), (hw, rin + 0.035), (hw * 0.70, rin)]
    n = 36
    rings = []
    for i in range(n):
        a = 2 * PI * i / n
        rings.append([(x, rho * math.cos(a), rho * math.sin(a)) for x, rho in prof])
    m = len(prof)
    v = [p for ring in rings for p in ring]
    f = []
    for i in range(n):
        i2 = (i + 1) % n
        for k in range(m):
            k2 = (k + 1) % m
            f.append((i * m + k, i * m + k2, i2 * m + k2, i2 * m + k))
    P.append(kit.mesh_obj("tyre", v, f, tyre_c, tone=0.06))
    # tread blocks: staggered chunky lugs + shoulder blocks
    lugs = 16
    for i in range(lugs):
        a = 2 * PI * (i + 0.5) / lugs
        for side in (-1, 1):
            off = 0.5 * PI / lugs if side > 0 else 0.0
            aa = a + off
            cy, cz = math.cos(aa), math.sin(aa)
            P.append(kit.box("lug", (hw * 0.85, 0.09, 0.013), loc=(side * hw * 0.40, (r + 0.0) * cy, (r + 0.001) * cz),
                             rot=(aa + PI / 2, 0, 0), color=tyre_c, tone=0.05, bev=0.004))
    # disc covers (slightly domed), rivet ring, hub
    for side in (-1, 1):
        P.append(kit.cyl_x("disc", rin + 0.012, 0.02, (side * hw * 0.62, 0, 0), disc_c, segs=24, bev=0.004))
        P.append(kit.cyl_x("disc_dome", rin * 0.75, 0.02, (side * hw * 0.80, 0, 0), disc_c, segs=20, r2=rin * 0.55))
        P.append(kit.cyl_x("rim_lip", rin + 0.016, 0.012, (side * hw * 0.50, 0, 0), "#4a4642", segs=24))
        for i in range(14):
            a = 2 * PI * i / 14
            P.append(kit.cyl_x("rivet", 0.011, 0.016, (side * hw * 0.74, rin * 0.86 * math.cos(a), rin * 0.86 * math.sin(a)),
                               rivet_c, segs=6, tone=0.0))
        P.append(kit.cyl_x("hub", 0.055, 0.03, (side * hw * 0.96, 0, 0), "#5a5753", segs=10))
        for i in range(5):
            a = 2 * PI * i / 5
            P.append(kit.cyl_x("hub_bolt", 0.009, 0.012, (side * hw * 1.07, 0.035 * math.cos(a), 0.035 * math.sin(a)),
                               FIXED["chrome"], segs=6, tone=0.0))
    return P


# ---------------------------------------------------------------- build / export
def collider():
    return kit.box("collision-convcolonly", (0.44, 1.94, 0.92), loc=(0, -0.02, 0.60), color="#ffffff")


def export_wheel(name, r, hw):
    kit.reset()
    obj = kit.join(wheel(r, hw), name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, f"motorbike_{name}.glb"))
    return tris


def assembled(liv, wreck=False):
    parts = body_parts(liv, wreck)
    body = kit.join(parts, "body")
    fw = kit.join(wheel(FRONT_R, FRONT_HW, wreck), "wf")
    fw.location = (0, FRONT_Y, FRONT_R)
    rw = kit.join(wheel(REAR_R, REAR_HW, wreck), "wr")
    rw.location = (0, REAR_Y, REAR_R)
    return body, fw, rw


def export_variant(key, liv, wheel_tris):
    kit.reset()
    body, fw, rw = assembled(liv)
    tris = kit.atlas(body)
    kit.atlas(fw)
    kit.atlas(rw)
    col = collider()
    marks = [kit.empty(n, p) for n, p in MARKERS]
    kit.export_glb(os.path.join(OUT, f"motorbike_{key}.glb"), [body, col] + marks)
    col.hide_render = True
    kit.render(os.path.join(SHOTS, f"motorbike_{key}.png"), [body, fw, rw], view=(1.0, 0.9, 0.38))
    kit.render(os.path.join(SHOTS, f"motorbike_{key}_side.png"), [body, fw, rw], view=(1.0, 0.0, 0.05), lens=70)
    if key == "black_gold":
        kit.render(os.path.join(SHOTS, "motorbike_black_gold_rear.png"), [body, fw, rw], view=(0.9, -1.0, 0.45))
        kit.render(os.path.join(SHOTS, "motorbike_black_gold_left.png"), [body, fw, rw], view=(-1.0, 0.25, 0.2))
    print(f"HQ BIKE {key}: body {tris} + wheels {wheel_tris} tris")


def export_wreck():
    kit.reset()
    body, fw, rw = assembled(WRECK, wreck=True)
    fw.scale = (1.0, 1.0, 0.55)
    fw.location = (0, FRONT_Y, FRONT_R * 0.55)
    obj = kit.join([body, fw, rw], "wreck")
    obj.rotation_euler = (0.0, -1.22, 0.06)
    kit.apply_transform(obj)
    zmin = min(v.co.z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= zmin
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, "motorbike_wreck.glb"), [obj])
    kit.render(os.path.join(SHOTS, "motorbike_wreck.png"), [obj], view=(1.1, -1.0, 0.75))
    print(f"HQ BIKE wreck: {tris} tris")


def main():
    only = os.environ.get("BIKE_ONLY")
    wf = export_wheel("wheel_front", FRONT_R, FRONT_HW)
    wr = export_wheel("wheel_rear", REAR_R, REAR_HW)
    for key, liv in LIVERIES:
        if only and key != only:
            continue
        export_variant(key, liv, (wf, wr))
    if not only:
        export_wreck()


if __name__ == "__main__":
    main()
