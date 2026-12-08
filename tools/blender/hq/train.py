"""Rotland passenger train (HQ rebuild from docs/reference/train.jpg): armoured diesel loco + carriage.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/train.py
Outputs: assets/models/train/train_loco.glb, train_car.glb, train_wreck.glb
Front is +Y, origin at the bottom centre = the track bed (rail top at z 0.35, as train_track.glb).
Wheels sit on the rails (x +-0.72). Deck / end-platform floor at z 1.30 (data/train.json car_seat_up_m).
"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "train")
SHOTS = os.path.join(kit.ROOT, "docs", "screenshots", "hq")
PI = math.pi
RAIL_TOP, GAUGE, WHEEL_R, DECK = 0.35, 0.72, 0.46, 1.30

C = {
    "red": "#93392b", "red_dark": "#6e2a22", "cream": "#d3c3a1", "cream_dirty": "#b8a685",
    "rust": "#7a4428", "rust_dark": "#553122", "steel": "#4a4644", "steel_dark": "#2f2c2b",
    "plate": "#5e5852", "plate_dark": "#48433f", "rivet": "#8a7a68", "glass": "#26303a",
    "frame": "#2a2624", "light": "#f2e4b8", "sand": "#b49a6a", "sand_dark": "#9a8256",
    "wood": "#6a4e34", "chrome": "#9c9a94", "black": "#1a1918", "roof": "#5a4c44",
}


def tone_box(name, size, loc, color, rot=(0, 0, 0), bev=0.0, tone=0.08):
    return kit.box(name, size, loc=loc, rot=rot, color=color, bev=bev, tone=tone)


def rivet_row(x, y0, y1, z, n, side, color=None, r=0.028):
    out = []
    for i in range(n):
        y = y0 + (y1 - y0) * i / max(n - 1, 1)
        out.append(kit.cyl("rivet", r, 0.03, loc=(side * x, y, z), rot=(0, PI / 2, 0), color=color or C["rivet"],
                           segs=6, tone=0.0))
    return out


def armour_plate(side, x, y, z, w, h, rot=0.0, color=None):
    """Welded rusty plate on a side wall with rivets at the edges."""
    col = color or C["plate"]
    out = [tone_box("plate", (0.05, w, h), (side * (x + 0.025), y, z), col, rot=(rot, 0, 0), tone=0.12)]
    for dz in (-h / 2 + 0.07, h / 2 - 0.07):
        out += rivet_row(x + 0.05, y - w / 2 + 0.08, y + w / 2 - 0.08, z + dz, max(3, int(w / 0.25)), side)
    for dy in (-w / 2 + 0.07, w / 2 - 0.07):
        for k in range(1, max(2, int(h / 0.25))):
            out += rivet_row(x + 0.05, y + dy, y + dy, z - h / 2 + k * h / max(2, int(h / 0.25)), 1, side)
    return out


def railing(p0, p1, posts, height, color=None):
    col = color or C["steel"]
    out = []
    for i in range(posts):
        t = i / (posts - 1)
        p = [p0[k] + (p1[k] - p0[k]) * t for k in range(3)]
        out.append(kit.tube("post", tuple(p), (p[0], p[1], p[2] + height), 0.025, col, segs=6))
    for h in (height, height * 0.5):
        out.append(kit.tube("rail", (p0[0], p0[1], p0[2] + h), (p1[0], p1[1], p1[2] + h), 0.022, col, segs=6))
    return out


def ladder(x, y, z0, z1, side, w=0.4):
    out = []
    for d in (-w / 2, w / 2):
        out.append(kit.tube("lrail", (side * x, y + d, z0), (side * x, y + d, z1), 0.022, C["steel_dark"], segs=6))
    n = int((z1 - z0) / 0.28)
    for i in range(1, n + 1):
        z = z0 + i * (z1 - z0) / (n + 1)
        out.append(kit.tube("rung", (side * x, y - w / 2, z), (side * x, y + w / 2, z), 0.018, C["steel"], segs=5))
    return out


def wheelset(y, side):
    """One wheel on the rail + axle box, outside the gauge."""
    out = []
    x = side * GAUGE
    cz = RAIL_TOP + WHEEL_R
    out.append(kit.cyl_x("wheel", WHEEL_R, 0.13, (x, y, cz), C["steel_dark"], segs=20, bev=0.01))
    out.append(kit.cyl_x("flange", WHEEL_R + 0.03, 0.03, (x - side * 0.06, y, cz), C["steel"], segs=20))
    out.append(kit.cyl_x("hub", 0.13, 0.16, (x + side * 0.02, y, cz), C["steel"], segs=10))
    for k in range(6):
        a = 2 * PI * k / 6
        out.append(kit.box("spoke_hole", (0.02, 0.07, 0.07), loc=(x + side * 0.067, y + 0.28 * math.cos(a), cz + 0.28 * math.sin(a)),
                           color=C["black"], tone=0.0))
    out.append(tone_box("axlebox", (0.22, 0.30, 0.30), (side * (GAUGE + 0.32), y, cz), C["steel"], bev=0.02))
    out.append(kit.cyl_x("axlecap", 0.10, 0.05, (side * (GAUGE + 0.45), y, cz), C["chrome"], segs=8))
    return out


def bogie(yc, axles):
    out = []
    cz = RAIL_TOP + WHEEL_R
    span = (axles - 1) * 1.05
    ys = [yc - span / 2 + i * 1.05 for i in range(axles)]
    for side in (-1, 1):
        for y in ys:
            out += wheelset(y, side)
        # side frame: a deep plate with cut-outs, springs, brake shoes
        out.append(tone_box("sideframe", (0.12, span + 1.1, 0.42), (side * (GAUGE + 0.42), yc, cz + 0.05), C["steel_dark"],
                            bev=0.02, tone=0.06))
        out.append(tone_box("sideframe_top", (0.18, span + 0.6, 0.10), (side * (GAUGE + 0.42), yc, cz + 0.30), C["rust_dark"]))
        for y in ys[:-1]:
            ym = y + 0.525
            for k in range(5):
                out.append(kit.cyl("spring", 0.10, 0.045, loc=(side * (GAUGE + 0.42), ym, cz + 0.20 + k * 0.06),
                                   color=C["rust"], segs=10, tone=0.05))
        for y in ys:
            out.append(tone_box("brake", (0.08, 0.16, 0.30), (side * (GAUGE + 0.02), y + side * 0.0 + WHEEL_R * 0.95, cz),
                                C["rust_dark"]))
    out.append(tone_box("bolster", (2.2, 0.5, 0.22), (0, yc, cz + 0.30), C["steel_dark"], bev=0.02))
    return out


def buffers(y_end, sign):
    out = []
    z = 1.05
    for side in (-1, 1):
        out.append(kit.cyl("buffer_body", 0.14, 0.40, loc=(side * 0.85, y_end + sign * 0.20, z), rot=(PI / 2, 0, 0),
                           color=C["steel_dark"], segs=10))
        out.append(kit.cyl("buffer_head", 0.22, 0.06, loc=(side * 0.85, y_end + sign * 0.42, z), rot=(PI / 2, 0, 0),
                           color=C["steel"], segs=12, bev=0.01))
    out.append(tone_box("coupler", (0.30, 0.55, 0.22), (0, y_end + sign * 0.27, z - 0.05), C["steel_dark"], bev=0.02))
    out.append(tone_box("coupler_jaw", (0.40, 0.18, 0.30), (0, y_end + sign * 0.55, z - 0.05), C["rust_dark"], bev=0.02))
    out.append(tone_box("beam", (2.95, 0.22, 0.42), (0, y_end, z + 0.05), C["rust_dark"], tone=0.1))
    return out


def sandbag(x, y, z, rnd):
    w = rnd.uniform(0.46, 0.56)
    return kit.box("sandbag", (w, 0.30, 0.16), loc=(x, y, z), rot=(0, rnd.uniform(-0.06, 0.06), rnd.uniform(-0.25, 0.25)),
                   color=C["sand"] if rnd.random() > 0.35 else C["sand_dark"], bev=0.05, segs=2, tone=0.07)


def two_tone_wall(side, x, y0, y1, z0, z1, bands, name="wall"):
    """Side wall as stacked colour bands [(z_top, colour)], each a thin slab."""
    out = []
    zb = z0
    for zt, col in bands:
        out.append(tone_box(name, (0.08, y1 - y0, zt - zb), (side * x, (y0 + y1) / 2, (zb + zt) / 2), col, tone=0.1))
        zb = zt
    return out


def rust_patches(side, x, y0, y1, z0, z1, n, rnd):
    """Irregular rust / faded-paint patches on a side wall."""
    out = []
    for _ in range(n):
        w, h = rnd.uniform(0.3, 1.1), rnd.uniform(0.2, 0.7)
        col = rnd.choice([C["rust"], C["rust_dark"], C["red_dark"], C["cream_dirty"]])
        out.append(tone_box("rust_patch", (0.015, w, h), (side * (x + 0.045), rnd.uniform(y0 + w / 2, y1 - w / 2),
                                                          rnd.uniform(z0 + h / 2, z1 - h / 2)), col,
                            rot=(rnd.uniform(-0.3, 0.3), 0, 0), tone=0.15))
    return out


def window(side, x, y, z, w, h, armoured=False):
    out = [tone_box("win_frame", (0.06, w + 0.10, h + 0.10), (side * (x + 0.02), y, z), C["frame"], tone=0.03),
           tone_box("glass", (0.06, w, h), (side * (x + 0.04), y, z), C["glass"], tone=0.04)]
    if armoured:
        out.append(tone_box("win_bar", (0.04, 0.05, h), (side * (x + 0.08), y, z), C["steel_dark"], tone=0.0))
    return out


def grille(side, x, y, z, w, h, slats=7):
    out = [tone_box("grille_back", (0.05, w, h), (side * (x + 0.02), y, z), C["black"], tone=0.0)]
    for i in range(slats):
        zz = z - h / 2 + (i + 0.5) * h / slats
        out.append(tone_box("slat", (0.06, w, 0.035), (side * (x + 0.05), y, zz), C["steel"], rot=(0.5 * side, 0, 0), tone=0.05))
    out.append(tone_box("grille_frame", (0.07, w + 0.08, 0.05), (side * (x + 0.03), y, z + h / 2 + 0.02), C["rust_dark"]))
    out.append(tone_box("grille_frame", (0.07, w + 0.08, 0.05), (side * (x + 0.03), y, z - h / 2 - 0.02), C["rust_dark"]))
    return out


# ---------------------------------------------------------------- locomotive
def locomotive():
    P = []
    rnd = random.Random(5)
    L = 14.0
    # underframe and deck
    P.append(tone_box("deck", (3.05, L, 0.16), (0, 0, DECK - 0.08), C["rust_dark"], tone=0.1))
    P.append(tone_box("sill", (3.10, L - 0.4, 0.20), (0, 0, DECK - 0.24), C["steel_dark"], tone=0.06))
    for side in (-1, 1):
        P += rivet_row(1.55, -6.6, 6.6, DECK - 0.24, 30, side)
    P += bogie(4.3, 3)
    P += bogie(-4.3, 3)
    # fuel tank + air tanks between the bogies
    P.append(tone_box("fuel_tank", (2.3, 3.6, 0.62), (0, 0.0, 0.84), C["steel_dark"], bev=0.12, tone=0.06))
    for side in (-1, 1):
        P.append(tone_box("tank_strap", (2.36, 0.08, 0.66), (0, side * 1.2, 0.84), C["rust_dark"], tone=0.03))
        P.append(kit.cyl("air_tank", 0.17, 2.6, loc=(side * 1.30, 0.0, 0.95), rot=(PI / 2, 0, 0), color=C["steel"], segs=10))
    P += buffers(L / 2, 1)
    P += buffers(-L / 2, -1)
    # zombie plough with spikes at the front
    pv = [(-1.55, 7.25, 0.35), (1.55, 7.25, 0.35), (1.50, 7.25, 1.15), (-1.50, 7.25, 1.15),
          (-0.35, 8.30, 0.45), (0.35, 8.30, 0.45)]
    pf = [(0, 1, 5, 4), (1, 2, 5), (2, 3, 4, 5), (3, 0, 4), (3, 2, 1, 0)]
    P.append(kit.mesh_obj("plough", pv, pf, C["rust"], tone=0.12))
    for k, x in enumerate((-1.2, -0.6, 0.0, 0.6, 1.2)):
        z = 0.72 if k % 2 else 0.95
        P.append(kit.cyl("spike", 0.09, 0.85, loc=(x, 7.65 + (0.15 if k % 2 else 0.0), z), rot=(-PI / 2 + 0.15, 0, 0),
                         color=C["steel"], segs=6, r2=0.005, tone=0.05))
    for side in (-1, 1):
        P.append(tone_box("plough_brace", (0.12, 1.1, 0.12), (side * 1.25, 7.2, 1.05), C["rust_dark"], rot=(0.35, 0, 0)))

    # cab (front) y 3.4..6.6, short nose y 6.6..7.0
    cab_y0, cab_y1, cab_top = 3.4, 6.55, 3.75
    for side in (-1, 1):
        P += two_tone_wall(side, 1.40, cab_y0, cab_y1, DECK, cab_top,
                           [(2.05, C["red"]), (2.40, C["cream"]), (cab_top, C["red"])], "cab_wall")
        P += window(side, 1.44, 5.0, 2.95, 1.0, 0.65)
        P += window(side, 1.44, 3.95, 2.95, 0.55, 0.65)
        P.append(tone_box("cab_door", (0.05, 0.75, 1.6), (side * 1.45, 6.0, 2.15), C["red_dark"], tone=0.08))
        P.append(kit.cyl("handle", 0.02, 0.18, loc=(side * 1.49, 5.75, 2.1), color=C["chrome"], segs=6))
        P += armour_plate(side, 1.44, 4.45, 1.70, 1.4, 0.75)
    P.append(tone_box("cab_front", (2.88, 0.10, cab_top - DECK), (0, cab_y1, (DECK + cab_top) / 2), C["red"], tone=0.1))
    P.append(tone_box("cab_front_band", (2.90, 0.12, 0.35), (0, cab_y1 + 0.01, 2.22), C["cream"], tone=0.08))
    for side in (-1, 1):
        P += [tone_box("fwin_frame", (0.95, 0.06, 0.72), (side * 0.62, cab_y1 + 0.05, 3.0), C["frame"], tone=0.02),
              tone_box("fwin", (0.85, 0.06, 0.62), (side * 0.62, cab_y1 + 0.08, 3.0), C["glass"], tone=0.04)]
    P.append(tone_box("cab_back", (2.88, 0.10, cab_top - DECK), (0, cab_y0, (DECK + cab_top) / 2), C["red_dark"]))
    P.append(tone_box("cab_roof", (3.0, 3.35, 0.14), (0, (cab_y0 + cab_y1) / 2, cab_top + 0.05), C["roof"], bev=0.04))
    # short nose in front of the cab with twin headlights and a number board
    P.append(tone_box("nose", (2.5, 0.65, 1.0), (0, 6.92, DECK + 0.50), C["red"], bev=0.04, tone=0.1))
    P.append(tone_box("nose_band", (2.52, 0.67, 0.25), (0, 6.92, DECK + 0.62), C["cream"], tone=0.08))
    for side in (-1, 1):
        for z in (DECK + 0.82, 3.55):
            P.append(kit.cyl("headlight", 0.13, 0.08, loc=(side * 0.25, 7.27 if z < 2 else 6.64, z), rot=(PI / 2, 0, 0),
                             color=C["light"], segs=12, tone=0.0))
            P.append(kit.cyl("hl_ring", 0.17, 0.06, loc=(side * 0.25, 7.25 if z < 2 else 6.62, z), rot=(PI / 2, 0, 0),
                             color=C["steel_dark"], segs=12))
    P.append(tone_box("number_board", (0.9, 0.05, 0.22), (0, 6.64, 3.55), C["black"], tone=0.0))
    # horn + antenna on the cab roof
    P.append(kit.cyl("horn", 0.06, 0.4, loc=(0.6, 5.6, cab_top + 0.25), rot=(PI / 2, 0, 0), color=C["chrome"], segs=8, r2=0.12))
    P.append(kit.tube("antenna", (-0.8, 4.0, cab_top + 0.1), (-0.8, 4.0, cab_top + 1.2), 0.015, C["steel"], segs=5))

    # long hood y -6.6..3.4 (narrower, walkways each side)
    hood_y0, hood_y1, hood_top, hw = -6.6, 3.35, 3.35, 1.10
    for side in (-1, 1):
        P += two_tone_wall(side, hw, hood_y0, hood_y1, DECK, hood_top,
                           [(2.0, C["red"]), (2.30, C["cream"]), (hood_top, C["red"])], "hood_wall")
        P += grille(side, hw + 0.02, 1.9, 2.8, 1.3, 0.75)
        P += grille(side, hw + 0.02, -4.6, 2.8, 1.6, 0.75)
        P += armour_plate(side, hw + 0.02, -1.2, 2.55, 2.0, 1.25)
        P += armour_plate(side, hw + 0.02, 0.6, 1.65, 1.1, 0.6, color=C["plate_dark"])
        P += armour_plate(side, hw + 0.02, -3.3, 1.70, 1.2, 0.7, rot=0.04)
        # access doors with hinges
        for k in range(5):
            y = -5.8 + k * 2.2
            P.append(tone_box("door_seam", (0.03, 0.03, 0.9), (side * (hw + 0.03), y, 1.75), C["red_dark"], tone=0.0))
        # walkway railings and ladders
        P += railing((side * 1.45, -6.5, DECK), (side * 1.45, 3.3, DECK), 9, 1.0)
        P += ladder(1.56, 6.85, 0.45, DECK, side, w=0.45)
        P += ladder(1.56, -6.85, 0.45, DECK, side, w=0.45)
        P += rust_patches(side, hw, -6.3, 3.2, DECK + 0.1, hood_top - 0.1, 14, rnd)
        P += rust_patches(side, 1.40, cab_y0 + 0.1, cab_y1 - 0.1, DECK + 0.1, 2.2, 4, rnd)
        # rust streaks running down from the rivet rows
        for k in range(10):
            y = rnd.uniform(-6.2, 3.0)
            P.append(tone_box("streak", (0.02, rnd.uniform(0.08, 0.2), rnd.uniform(0.3, 0.8)),
                              (side * (hw + 0.045), y, rnd.uniform(1.6, 2.9)), C["rust"], tone=0.15))
    P.append(tone_box("hood_roof", (2.2, hood_y1 - hood_y0, 0.12), (0, (hood_y0 + hood_y1) / 2, hood_top + 0.04), C["roof"],
                      bev=0.04, tone=0.1))
    P.append(tone_box("hood_rear", (2.2, 0.1, hood_top - DECK), (0, hood_y0, (DECK + hood_top) / 2), C["red"]))
    P.append(tone_box("rear_grille", (1.6, 0.06, 1.0), (0, hood_y0 - 0.04, 2.6), C["black"], tone=0.0))
    for i in range(8):
        P.append(tone_box("rear_slat", (1.6, 0.07, 0.04), (0, hood_y0 - 0.07, 2.18 + i * 0.12), C["steel"], rot=(0.5, 0, 0)))
    # roof: exhaust stacks, fans, sandbag nest and a lookout tower
    for y in (1.2, 0.4):
        P.append(kit.cyl("stack", 0.13, 0.5, loc=(0.0, y, hood_top + 0.3), color=C["steel_dark"], segs=10))
        P.append(kit.cyl("stack_lip", 0.16, 0.06, loc=(0.0, y, hood_top + 0.55), color=C["black"], segs=10))
    for y in (-5.0, -3.9):
        P.append(kit.cyl("fan", 0.45, 0.10, loc=(0, y, hood_top + 0.12), color=C["steel"], segs=16))
        P.append(kit.cyl("fan_hub", 0.12, 0.12, loc=(0, y, hood_top + 0.16), color=C["black"], segs=8))
        for k in range(4):
            P.append(tone_box("fan_bar", (0.9, 0.04, 0.03), (0, y, hood_top + 0.18), C["steel_dark"], rot=(0, 0, k * PI / 4)))
    for row in range(2):
        for k in range(7):
            y = -2.6 + k * 0.52 + (0.26 if row else 0.0)
            for x in (-0.55, 0.0, 0.55):
                P.append(sandbag(x, y, hood_top + 0.18 + row * 0.15, rnd))
    # lookout: platform on posts with a little tin roof
    ly = 2.5
    P.append(tone_box("look_floor", (1.6, 1.6, 0.10), (0, ly, hood_top + 0.55), C["wood"], tone=0.08))
    for dx in (-0.72, 0.72):
        for dy in (-0.72, 0.72):
            P.append(kit.tube("look_post", (dx, ly + dy, hood_top + 0.1), (dx, ly + dy, hood_top + 1.85), 0.04, C["steel_dark"], segs=6))
    P += railing((-0.75, ly - 0.75, hood_top + 0.6), (0.75, ly - 0.75, hood_top + 0.6), 3, 0.7)
    P += railing((-0.75, ly + 0.75, hood_top + 0.6), (0.75, ly + 0.75, hood_top + 0.6), 3, 0.7)
    for side in (-1, 1):
        P += railing((side * 0.75, ly - 0.75, hood_top + 0.6), (side * 0.75, ly + 0.75, hood_top + 0.6), 3, 0.7)
    P.append(tone_box("look_roof", (2.0, 2.0, 0.06), (0, ly, hood_top + 1.9), C["rust"], rot=(0.08, 0, 0), tone=0.15))
    P.append(tone_box("look_shield", (1.5, 0.05, 0.55), (0, ly + 0.78, hood_top + 0.95), C["plate"], tone=0.1))
    return P


# ---------------------------------------------------------------- carriage
def carriage():
    P = []
    rnd = random.Random(9)
    L, body = 14.0, 6.05
    top = 3.55
    P.append(tone_box("deck", (3.0, L, 0.16), (0, 0, DECK - 0.08), C["rust_dark"], tone=0.1))
    P.append(tone_box("sill", (3.0, L - 2.2, 0.20), (0, 0, DECK - 0.24), C["steel_dark"], tone=0.06))
    P += bogie(4.6, 2)
    P += bogie(-4.6, 2)
    P += buffers(L / 2, 1)
    P += buffers(-L / 2, -1)
    # underfloor equipment boxes
    for y, w in ((1.8, 1.6), (-0.4, 1.2), (-2.4, 1.4)):
        P.append(tone_box("equip", (1.8, w, 0.55), (0.0, y, 0.92), C["steel_dark"], bev=0.04, tone=0.06))
    for side in (-1, 1):
        P += rivet_row(1.50, -6.8, 6.8, DECK - 0.24, 30, side)
        # walls: red / cream window band / red
        P += two_tone_wall(side, 1.42, -body, body, DECK, top,
                           [(2.05, C["red"]), (2.12, C["cream_dirty"]), (2.95, C["cream"]), (3.05, C["cream_dirty"]),
                            (top, C["red"])], "car_wall")
        # windows (some plated over), doors near the ends, vents, armour plates
        for k, y in enumerate((-3.9, -2.6, -1.3, 0.0, 1.3, 2.6, 3.9)):
            plated = (k in (1, 4) and side > 0) or (k in (2, 5) and side < 0)
            if plated:
                P += armour_plate(side, 1.46, y, 2.55, 1.05, 0.85)
            else:
                P += window(side, 1.46, y, 2.55, 0.8, 0.62)
        for y in (-5.25, 5.25):
            P.append(tone_box("door", (0.06, 0.85, 1.9), (side * 1.47, y, DECK + 0.98), C["cream"], tone=0.08))
            P += window(side, 1.48, y, 2.75, 0.45, 0.5)
            P.append(kit.cyl("door_handle", 0.02, 0.2, loc=(side * 1.52, y + 0.3, 2.1), color=C["chrome"], segs=6))
            P += ladder(1.50, y, 0.55, DECK, side, w=0.5)
        P += grille(side, 1.46, -1.95 if side > 0 else 1.95, 2.55, 0.9, 0.55)
        P += armour_plate(side, 1.46, 0.65 * side, 1.65, 2.4, 0.55, color=C["plate_dark"])
        P.append(tone_box("drip_rail", (0.06, 2 * body, 0.05), (side * 1.47, 0, top - 0.04), C["steel_dark"], tone=0.02))
        P += rust_patches(side, 1.42, -5.8, 5.8, DECK + 0.1, 2.0, 10, rnd)
        P += rust_patches(side, 1.42, -5.8, 5.8, 3.1, top - 0.05, 6, rnd)
        for k in range(12):
            y = rnd.uniform(-5.6, 5.6)
            P.append(tone_box("streak", (0.02, rnd.uniform(0.06, 0.18), rnd.uniform(0.3, 0.9)),
                              (side * 1.475, y, rnd.uniform(1.5, 3.2)), C["rust"], tone=0.15))
    # arched roof
    rings = []
    for y in (-body - 0.05, body + 0.05):
        ring = []
        for i in range(13):
            a = PI * i / 12
            ring.append((1.52 * math.cos(a), y, top + 0.45 * math.sin(a)))
        ring += [(-1.40, y, top - 0.05), (1.40, y, top - 0.05)]
        rings.append(ring)
    P.append(kit.loft("roof", rings, C["roof"], tone=0.1))
    for k in range(5):
        y = -4.4 + k * 2.2
        P.append(tone_box("roof_vent", (0.55, 0.7, 0.22), (0, y, top + 0.52), C["steel"], bev=0.04, tone=0.08))
        P.append(tone_box("roof_seam", (3.06, 0.05, 0.06), (0, y + 1.1, top + 0.2), C["rust_dark"], tone=0.02))
    # end walls with a gangway door + diaphragm, end platforms with railings and steps
    for sign in (-1, 1):
        y = sign * body
        P.append(tone_box("end_wall", (2.92, 0.10, top - DECK), (0, y, (DECK + top) / 2), C["red_dark"], tone=0.08))
        P.append(tone_box("gangway", (0.9, 0.12, 1.95), (0, y + sign * 0.03, DECK + 1.0), C["cream_dirty"], tone=0.06))
        P.append(tone_box("gang_win", (0.45, 0.13, 0.42), (0, y + sign * 0.04, 2.75), C["glass"], tone=0.03))
        P.append(tone_box("diaphragm", (1.3, 0.25, 2.3), (0, y + sign * 0.12, DECK + 1.15), C["black"], bev=0.03, tone=0.03))
        P += railing((-1.45, sign * 6.95, DECK), (1.45, sign * 6.95, DECK), 5, 1.0)
        for side in (-1, 1):
            P += railing((side * 1.45, sign * 6.1, DECK), (side * 1.45, sign * 6.95, DECK), 2, 1.0)
        P.append(tone_box("tail_lamp", (0.18, 0.06, 0.18), (1.2, y + sign * 0.07, 3.2), "#a81c18", tone=0.0))
        P.append(tone_box("tail_lamp", (0.18, 0.06, 0.18), (-1.2, y + sign * 0.07, 3.2), "#a81c18", tone=0.0))
    return P


def wreck():
    """A derailed, burnt-out carriage lying on its side, used to block the track."""
    parts = carriage()
    obj = kit.join(parts, "train_wreck")
    obj.rotation_euler = (0.0, 1.45, 0.12)
    kit.apply_transform(obj)
    zmin = min(v.co.z for v in obj.data.vertices)
    for v in obj.data.vertices:
        v.co.z -= zmin - 0.0
    # rust it: darken every material colour
    for m in obj.data.materials:
        r, g, b, a = m.diffuse_color
        m.diffuse_color = (r * 0.55 + 0.12, g * 0.45 + 0.06, b * 0.40 + 0.04, a)
        m["tone"] = 0.16
    return obj


def export(name, parts):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj])
    return obj, tris


def main():
    kit.reset()
    loco, t1 = export("train_loco", locomotive())
    kit.render(os.path.join(SHOTS, "train_loco.png"), [loco], view=(1.0, 0.55, 0.35), size=1100, lens=50, margin=1.15)
    kit.render(os.path.join(SHOTS, "train_loco_side.png"), [loco], view=(1.0, 0.0, 0.08), size=1100, lens=70, margin=1.1)
    kit.reset()
    car, t2 = export("train_car", carriage())
    kit.render(os.path.join(SHOTS, "train_car.png"), [car], view=(1.0, 0.55, 0.35), size=1100, lens=50, margin=1.15)
    kit.render(os.path.join(SHOTS, "train_car_side.png"), [car], view=(1.0, 0.0, 0.08), size=1100, lens=70, margin=1.1)
    kit.reset()
    w = wreck()
    t3 = kit.atlas(w)
    kit.export_glb(os.path.join(OUT, "train_wreck.glb"), [w])
    kit.render(os.path.join(SHOTS, "train_wreck.png"), [w], view=(1.0, 0.8, 0.6), size=900, lens=50, margin=1.15)
    print(f"HQ TRAIN loco {t1} car {t2} wreck {t3} tris")


if __name__ == "__main__":
    main()
