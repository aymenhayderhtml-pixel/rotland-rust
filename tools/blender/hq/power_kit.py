"""Rotland HQ power kit (V10-W2): generator, solar panel, battery bank, floodlight, power pole.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/power_kit.py
Outputs: assets/models/camp/{generator_small,solar_panel,battery_bank,floodlight,power_pole}.glb
Previews: assets/models/_previews/power_<name>_*.png

Coordinates: metres, +Y forward, +Z up, origin bottom-centre. Colliders are unjoined boxes
named "<model>-col_<n>" (the baker reads names containing "-col").
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "camp")
SHOTS = kit.PREVIEW_DIR
PI = math.pi

C = {
    "steel": "#5c6064", "steel_dark": "#34373b", "steel_light": "#8a8e92", "rust": "#7a4428",
    "green": "#4e5b45", "green_dark": "#39422f", "yellow": "#b8943a", "red": "#8a3b2e",
    "copper": "#8a5a34", "glass": "#9fb7b2", "bulb": "#f2d27a", "rubber": "#26262a",
    "wood": "#6b4a2e", "wood_dark": "#4a3320", "wood_light": "#8a6440",
    "solar": "#2c3a52", "solar_light": "#41577a", "concrete": "#7a7770",
    "black": "#1c1c1e", "white": "#c9c6bc", "orange": "#a5642e",
}


def bolt(name, pos, axis="y", r=0.016, depth=0.025, color=None):
    """Hex nut / bolt head sticking out along `axis`."""
    rot = {"x": (0, PI / 2, 0), "y": (PI / 2, 0, 0), "z": (0, 0, 0)}[axis]
    return kit.cyl(name, r, depth, loc=pos, rot=rot, color=color or C["steel_light"], segs=6, tone=0.02)


def rivet_row(name, xs, y, z, axis="y", r=0.012, color=None):
    return [bolt(name, (x, y, z), axis, r=r, color=color) for x in xs]


def grille(name, x0, x1, y, z, rows, w=0.035, gap=0.06, color=None, thick=0.02):
    """Radiator / vent slats between x0 and x1."""
    out = []
    for k in range(rows):
        zz = z - (rows - 1) * gap / 2 + k * gap
        out.append(kit.box(name, (x1 - x0, w, thick), loc=((x0 + x1) / 2, y, zz),
                           color=color or C["steel_dark"], tone=0.06))
    return out


def cable(name, points, r=0.018, color=None, segs=8):
    return kit.pipe(name, points, r, color or C["black"], segs=segs, tone=0.02)


# ------------------------------------------------------------------ generator
def generator():
    rnd = random.Random(101)
    P = []
    # Skid frame
    for s in (-1, 1):
        P.append(kit.box("skid", (0.1, 1.5, 0.1), loc=(s * 0.48, 0, 0.05), color=C["steel_dark"], bev=0.012))
    for y in (-0.62, 0.0, 0.62):
        P.append(kit.box("cross", (1.04, 0.1, 0.08), loc=(0, y, 0.06), color=C["steel"], bev=0.01))
    for s in (-1, 1):
        for y in (-0.6, 0.6):
            P.append(bolt("skidbolt", (s * 0.48, y, 0.11), "z", r=0.018))

    # Engine block and cylinder head with cooling fins
    P.append(kit.box("block", (0.6, 0.52, 0.46), loc=(-0.18, 0.02, 0.38), color=C["green_dark"], bev=0.02, segs=2))
    P.append(kit.box("head", (0.42, 0.4, 0.16), loc=(-0.18, 0.02, 0.68), color=C["steel_dark"], bev=0.015))
    for k in range(9):
        P.append(kit.box("fins", (0.46, 0.44, 0.012), loc=(-0.18, 0.02, 0.62 + k * 0.024),
                         color=C["steel"], tone=0.08))
    P.append(kit.cyl("valve", 0.05, 0.1, loc=(-0.18, 0.02, 0.82), color=C["copper"], segs=12))
    P.append(kit.cyl("valve2", 0.035, 0.08, loc=(-0.18, 0.02, 0.9), color=C["steel_light"], segs=10))

    # Fuel tank on top of the frame
    P.append(kit.cyl("tank", 0.19, 0.66, loc=(0.3, 0.02, 0.95), rot=(PI / 2, 0, 0),
                     color=C["red"], segs=20, tone=0.05))
    for y in (-0.33, 0.33):
        P.append(kit.cyl("tankcap", 0.2, 0.03, loc=(0.3, y, 0.95), rot=(PI / 2, 0, 0),
                         color=C["steel_dark"], segs=20))
    P.append(kit.cyl("filler", 0.045, 0.06, loc=(0.3, 0.1, 1.16), color=C["yellow"], segs=12))
    P.append(kit.cyl("filler2", 0.055, 0.025, loc=(0.3, 0.1, 1.2), color=C["steel_light"], segs=12))
    for y in (-0.2, 0.0, 0.2):
        P.append(kit.box("tankstrap", (0.42, 0.045, 0.03), loc=(0.3, y, 1.14), color=C["steel_dark"], bev=0.006))

    # Radiator at the front (+Y) with fan shroud and slats
    P.append(kit.box("rad", (0.5, 0.08, 0.44), loc=(-0.1, 0.35, 0.42), color=C["steel_dark"], bev=0.012))
    P.append(kit.cyl("fan", 0.15, 0.05, loc=(-0.1, 0.42, 0.42), rot=(PI / 2, 0, 0), color=C["black"], segs=16))
    for k in range(5):
        a = k * PI / 5
        P.append(kit.box("blade", (0.24, 0.02, 0.05), loc=(-0.1, 0.45, 0.42), rot=(0, a, 0),
                         color=C["steel"], tone=0.05))
    P += grille("rslat", -0.32, 0.12, 0.405, 0.42, 8, w=0.02, gap=0.05, color=C["steel_light"])

    # Exhaust + muffler
    P.append(kit.tube("pipe", (-0.42, 0.12, 0.6), (-0.55, 0.12, 1.3), 0.032, C["rust"], segs=10))
    P.append(kit.cyl("muffler", 0.085, 0.34, loc=(-0.58, 0.12, 1.42), rot=(0.12, 0, 0), color=C["steel_dark"], segs=14))
    P.append(kit.cyl("muffler_top", 0.045, 0.08, loc=(-0.6, 0.14, 1.62), color=C["black"], segs=10))
    for z in (1.34, 1.5):
        P.append(kit.cyl("mband", 0.095, 0.025, loc=(-0.58, 0.12, z), rot=(0.12, 0, 0), color=C["steel_light"], segs=14))
    P.append(kit.box("heat", (0.22, 0.03, 0.3), loc=(-0.4, 0.16, 1.0), rot=(0, 0.15, 0),
                     color=C["steel"], bev=0.006))

    # Control panel (+Y face) with two gauges, switch, breaker and sockets
    P.append(kit.box("panel", (0.46, 0.04, 0.3), loc=(0.3, 0.36, 0.46), color=C["steel"], bev=0.008))
    for x in (0.18, 0.34):
        P.append(kit.cyl("gauge", 0.055, 0.03, loc=(x, 0.39, 0.5), rot=(PI / 2, 0, 0),
                         color=C["white"], segs=16))
        P.append(kit.cyl("gring", 0.062, 0.02, loc=(x, 0.385, 0.5), rot=(PI / 2, 0, 0),
                         color=C["steel_dark"], segs=16))
        P.append(kit.box("needle", (0.005, 0.005, 0.04), loc=(x, 0.408, 0.515), rot=(0, 0.5, 0),
                         color=C["red"], tone=0.0))
    P.append(kit.box("breaker", (0.06, 0.03, 0.09), loc=(0.18, 0.39, 0.4), color=C["black"], bev=0.005))
    P.append(kit.box("breaker_sw", (0.03, 0.03, 0.04), loc=(0.18, 0.41, 0.42), color=C["red"], tone=0.0))
    for x in (0.3, 0.4):
        P.append(kit.cyl("socket", 0.035, 0.03, loc=(x, 0.39, 0.38), rot=(PI / 2, 0, 0),
                         color=C["black"], segs=12))
        for dx in (-0.012, 0.012):
            P.append(kit.box("hole", (0.008, 0.01, 0.014), loc=(x + dx, 0.405, 0.38), color=C["steel_dark"], tone=0.0))
    P += rivet_row("privit", (0.1, 0.5), 0.385, 0.32, r=0.01)
    P += rivet_row("privit2", (0.1, 0.5), 0.385, 0.6, r=0.01)

    # Handle + wheels
    P.append(kit.tube("handle", (-0.42, -0.66, 0.55), (-0.42, -0.66, 0.95), 0.022, C["steel_dark"], segs=10))
    P.append(kit.tube("handle2", (-0.42, -0.66, 0.95), (0.3, -0.66, 0.95), 0.022, C["steel_dark"], segs=10))
    P.append(kit.tube("handle3", (0.3, -0.66, 0.95), (0.3, -0.66, 0.6), 0.022, C["steel_dark"], segs=10))
    P.append(kit.cyl("grip", 0.03, 0.4, loc=(-0.06, -0.66, 0.95), rot=(0, PI / 2, 0),
                     color=C["rubber"], segs=10))
    for s in (-1, 1):
        P.append(kit.cyl("wheel", 0.17, 0.08, loc=(s * 0.55, -0.48, 0.17), rot=(0, PI / 2, 0),
                         color=C["rubber"], segs=20))
        P.append(kit.cyl("rim", 0.1, 0.085, loc=(s * 0.55, -0.48, 0.17), rot=(0, PI / 2, 0),
                         color=C["steel_light"], segs=16))
        P.append(kit.cyl("hub", 0.04, 0.1, loc=(s * 0.55, -0.48, 0.17), rot=(0, PI / 2, 0),
                         color=C["steel_dark"], segs=10))
        for k in range(5):
            a = k * 2 * PI / 5
            P.append(kit.box("spoke", (0.02, 0.14, 0.03), loc=(s * 0.56, -0.48, 0.17),
                             rot=(a, 0, 0), color=C["steel"], tone=0.04))

    # Cable coil hanging on the side
    coil = [(0.06 * math.cos(a), -0.25, 0.6 + 0.06 * math.sin(a)) for a in
            [k * 2 * PI / 12 for k in range(13)]]
    P.append(cable("coil", coil, r=0.012, color=C["black"], segs=6))
    P.append(kit.cyl("plug", 0.025, 0.07, loc=(0.0, -0.25, 0.52), color=C["yellow"], segs=8))

    # Panel screws and small wear dents
    for k in range(6):
        P.append(kit.box("dent", (rnd.uniform(0.02, 0.05), 0.006, rnd.uniform(0.01, 0.03)),
                         loc=(rnd.uniform(-0.4, 0.2), 0.35, rnd.uniform(0.2, 0.6)), color=C["rust"], tone=0.0))
    # Extra detail: frame bolts, air filter, oil cap, breather, treadplate, cable clips
    for s in (-1, 1):
        for y in (-0.66, -0.33, 0.0, 0.33, 0.66):
            P.append(bolt("frame_bolt", (s * 0.48, y, 0.115), "z", r=0.018))
    P.append(kit.cyl("air_filter", 0.1, 0.22, loc=(-0.36, -0.22, 0.62), rot=(0, PI / 2, 0),
                     color=C["steel_dark"], segs=16))
    P.append(kit.cyl("air_top", 0.06, 0.05, loc=(-0.36, -0.22, 0.74), color=C["black"], segs=12))
    P.append(kit.cyl("oil_cap", 0.04, 0.04, loc=(0.02, -0.2, 0.73), color=C["yellow"], segs=10))
    P.append(kit.cyl("breather", 0.05, 0.12, loc=(-0.05, -0.15, 0.78), color=C["steel_light"], segs=10))
    for k in range(5):
        P.append(kit.cyl("breather_ring", 0.055, 0.012, loc=(-0.05, -0.15, 0.73 + k * 0.02),
                         color=C["steel_dark"], segs=10))
    for i in range(7):
        for j in range(4):
            P.append(kit.box("tread", (0.06, 0.05, 0.01), loc=(-0.34 + i * 0.07, -0.12 + j * 0.07, 0.74),
                             color=C["steel"], tone=0.1))
    for k in range(8):
        P.append(kit.box("clip", (0.03, 0.02, 0.02), loc=(0.08 - k * 0.05, 0.32, 0.62),
                         color=C["steel_dark"], tone=0.0))
    for k in range(10):
        a = k * 2 * PI / 10
        P.append(kit.box("tank_rivet", (0.02, 0.02, 0.02),
                         loc=(0.3 + 0.17 * math.cos(a), 0.02, 0.95 + 0.17 * math.sin(a)),
                         color=C["steel_light"], tone=0.0))
    col = kit.box("generator_small-col_0", (1.2, 1.5, 1.1), loc=(0, 0, 0.55), color="#ffffff", tone=0.0)
    return P, [col], []


# ------------------------------------------------------------------ solar panel
def solar():
    P = []
    tilt = -0.55  # panel leans back toward -Y
    # Four feet and legs
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(kit.box("foot", (0.16, 0.16, 0.1), loc=(sx * 0.55, sy * 0.35, 0.05),
                             color=C["concrete"], bev=0.01, tone=0.08))
            P.append(bolt("footbolt", (sx * 0.55, sy * 0.35, 0.11), "z", r=0.014))
    for sx in (-1, 1):
        P.append(kit.tube("leg", (sx * 0.55, -0.3, 0.1), (sx * 0.55, -0.05, 1.25), 0.03, C["steel"], segs=8))
        P.append(kit.tube("leg2", (sx * 0.55, 0.35, 0.1), (sx * 0.55, 0.1, 1.45), 0.03, C["steel"], segs=8))
        P.append(kit.tube("brace", (sx * 0.55, 0.3, 0.14), (sx * 0.55, -0.02, 1.0), 0.02, C["steel_dark"], segs=8))
    # Frame
    P.append(kit.box("rail_l", (0.06, 1.1, 0.08), loc=(-0.85, 0.02, 1.33), rot=(tilt, 0, 0),
                     color=C["steel_light"], bev=0.008))
    P.append(kit.box("rail_r", (0.06, 1.1, 0.08), loc=(0.85, 0.02, 1.33), rot=(tilt, 0, 0),
                     color=C["steel_light"], bev=0.008))
    for y in (-0.5, 0.5):
        P.append(kit.box("rail_end", (1.76, 0.06, 0.08), loc=(0, y * math.cos(tilt), 1.33 + y * math.sin(tilt)),
                         color=C["steel"], bev=0.008))
    # Panel slab and cell grid
    P.append(kit.box("panel", (1.7, 1.0, 0.05), loc=(0, 0.02, 1.33), rot=(tilt, 0, 0),
                     color=C["solar"], bev=0.012))
    for r in range(4):
        for c in range(7):
            x = -0.72 + c * 0.24
            y = -0.36 + r * 0.24
            P.append(kit.box("cell", (0.215, 0.215, 0.012), loc=(x, 0.02 + y * math.cos(tilt), 1.355 + y * math.sin(tilt)),
                             rot=(tilt, 0, 0), color=C["solar_light"], bev=0.004, tone=0.12))
    for c in range(8):
        x = -0.84 + c * 0.24
        P.append(kit.box("bus", (0.012, 1.0, 0.008), loc=(x, 0.02, 1.362), rot=(tilt, 0, 0),
                         color=C["steel_light"], tone=0.0))
    for y in (-0.52, 0.52):
        for x in (-0.86, 0.86):
            P.append(bolt("frame_bolt", (x, y * math.cos(tilt), 1.33 + y * math.sin(tilt)), "z", r=0.012))
    # Junction box and cable to the ground
    P.append(kit.box("jbox", (0.2, 0.14, 0.08), loc=(0.4, -0.02, 1.25), color=C["steel_dark"], bev=0.008))
    P.append(kit.box("jbox_lid", (0.17, 0.11, 0.02), loc=(0.4, -0.02, 1.3), color=C["steel"], bev=0.004))
    P.append(cable("scable", [(0.4, -0.02, 1.2), (0.45, 0.05, 0.9), (0.5, 0.12, 0.5), (0.55, 0.2, 0.12)],
                   r=0.014, segs=6))
    P.append(kit.cyl("connector", 0.03, 0.06, loc=(0.55, 0.2, 0.12), color=C["yellow"], segs=8))
    # Small inverter box on a leg
    P.append(kit.box("inverter", (0.18, 0.1, 0.24), loc=(-0.55, 0.22, 0.5), color=C["green_dark"], bev=0.008))
    for k in range(4):
        P.append(kit.box("ivslot", (0.14, 0.006, 0.012), loc=(-0.55, 0.272, 0.46 + k * 0.03), color=C["steel_dark"], tone=0.0))
    P.append(kit.cyl("ivled", 0.012, 0.01, loc=(-0.6, 0.274, 0.6), rot=(PI / 2, 0, 0), color=C["green"], segs=8))
    # Extra detail: underside cross braces, frame bolts, cable clips and a small meter
    for x in (-0.5, 0.0, 0.5):
        P.append(kit.box("under_brace", (0.05, 0.9, 0.04), loc=(x, 0.02, 1.29), rot=(tilt, 0, 0),
                         color=C["steel_dark"], bev=0.004))
    for y in (-0.4, -0.15, 0.15, 0.4):
        for x in (-0.88, 0.88):
            P.append(bolt("side_bolt", (x, y * math.cos(tilt), 1.33 + y * math.sin(tilt)), "x", r=0.01))
    for k in range(8):
        P.append(kit.box("cable_clip", (0.03, 0.02, 0.02), loc=(0.47, 0.05 + k * 0.02, 0.95 - k * 0.1),
                         color=C["steel_dark"], tone=0.0))
    P.append(kit.cyl("meter", 0.05, 0.03, loc=(-0.5, 0.28, 0.62), rot=(PI / 2, 0, 0),
                     color=C["white"], segs=12))
    P.append(kit.box("meter_needle", (0.004, 0.004, 0.035), loc=(-0.5, 0.298, 0.63), rot=(0, 0.6, 0),
                     color=C["red"], tone=0.0))
    for x in (-0.8, 0.0, 0.8):
        for y in (-0.45, 0.45):
            P.append(bolt("panel_bolt", (x, y * math.cos(tilt), 1.37 + y * math.sin(tilt)), "z", r=0.012))
    for k in range(4):
        P.append(kit.box("clip2", (0.02, 0.02, 0.02), loc=(-0.45, 0.18, 0.25 + k * 0.1),
                         color=C["steel_dark"], tone=0.0))
    for k in range(4):
        P.append(bolt("leg_bolt", (-0.55, -0.3 + k * 0.2, 0.6), "x", r=0.011))
    col = kit.box("solar_panel-col_0", (1.8, 1.1, 1.5), loc=(0, 0, 0.75), color="#ffffff", tone=0.0)
    return P, [col], []


# ------------------------------------------------------------------ battery bank
def battery():
    P = []
    # Cabinet
    P.append(kit.box("cab", (0.9, 0.55, 0.9), loc=(0, 0, 0.5), color=C["green_dark"], bev=0.02, segs=2))
    P.append(kit.box("cab_top", (0.94, 0.59, 0.05), loc=(0, 0, 0.96), color=C["steel_dark"], bev=0.008))
    P.append(kit.box("cab_base", (0.94, 0.59, 0.06), loc=(0, 0, 0.08), color=C["steel_dark"], bev=0.008))
    for s in (-1, 1):
        for sy in (-1, 1):
            P.append(kit.box("foot", (0.1, 0.1, 0.06), loc=(s * 0.38, sy * 0.22, 0.03),
                             color=C["steel"], bev=0.006))
    # Door with hinges, handle and lock
    P.append(kit.box("door", (0.76, 0.03, 0.72), loc=(0, 0.29, 0.53), color=C["green"], bev=0.01))
    for z in (0.24, 0.53, 0.82):
        P.append(kit.box("hinge", (0.05, 0.02, 0.08), loc=(0.4, 0.31, z), color=C["steel_light"], bev=0.004))
        P.append(bolt("hingebolt", (0.4, 0.33, z), "y", r=0.01))
    P.append(kit.box("handle", (0.03, 0.05, 0.16), loc=(-0.3, 0.33, 0.53), color=C["steel_light"], bev=0.006))
    P.append(kit.cyl("lock", 0.035, 0.03, loc=(-0.3, 0.34, 0.4), rot=(PI / 2, 0, 0), color=C["steel_dark"], segs=10))
    # Vents and warning plate
    for k in range(6):
        P.append(kit.box("vent", (0.3, 0.008, 0.014), loc=(0.1, 0.308, 0.3 + k * 0.03), color=C["black"], tone=0.0))
    P.append(kit.box("warn", (0.14, 0.008, 0.16), loc=(-0.18, 0.31, 0.72), color=C["yellow"], tone=0.05))
    P.append(kit.box("bolt_icon", (0.03, 0.006, 0.06), loc=(-0.18, 0.315, 0.73), rot=(0, 0, 0.5), color=C["black"], tone=0.0))
    P.append(kit.box("bolt_icon2", (0.03, 0.006, 0.06), loc=(-0.185, 0.315, 0.7), rot=(0, 0, -0.5), color=C["black"], tone=0.0))
    # Cell tops: 6 caps with terminals and connecting cables
    for r in range(2):
        for c in range(3):
            x = -0.26 + c * 0.26
            y = -0.12 + r * 0.24
            P.append(kit.cyl("cap", 0.06, 0.04, loc=(x, y, 1.0), color=C["black"], segs=12))
            P.append(kit.cyl("capring", 0.065, 0.015, loc=(x, y, 1.0), color=C["steel_light"], segs=12))
            for dx in (-0.035, 0.035):
                P.append(kit.cyl("term", 0.018, 0.05, loc=(x + dx, y, 1.03), color=C["copper"], segs=8))
    for c in range(2):
        x = -0.26 + c * 0.26
        P.append(cable("cellcable", [(x - 0.035, -0.12, 1.06), (x - 0.035, 0.0, 1.1), (x - 0.035, 0.12, 1.06)],
                       r=0.012, color=C["red"], segs=6))
        P.append(cable("cellcable2", [(x + 0.035, -0.12, 1.06), (x + 0.035, 0.0, 1.08), (x + 0.035, 0.12, 1.06)],
                       r=0.012, color=C["black"], segs=6))
    # Main cables out of the front
    P.append(cable("main_red", [(-0.3, 0.3, 0.9), (-0.34, 0.42, 0.7), (-0.34, 0.42, 0.2)], r=0.02, color=C["red"], segs=8))
    P.append(cable("main_black", [(-0.18, 0.3, 0.9), (-0.14, 0.42, 0.7), (-0.14, 0.42, 0.2)], r=0.02, color=C["black"], segs=8))
    for x in (-0.34, -0.14):
        P.append(kit.cyl("lug", 0.03, 0.05, loc=(x, 0.42, 0.2), color=C["copper"], segs=8))
    # Side handle
    P.append(kit.tube("sidehandle", (0.47, -0.1, 0.7), (0.52, -0.1, 0.7), 0.02, C["steel_dark"], segs=8))
    # Extra detail: door rivets, top bolts, corner brackets, more vents, cable clamps
    for r in range(4):
        for c in range(4):
            P.append(bolt("door_rivet", (-0.26 + c * 0.17, 0.315, 0.3 + r * 0.15), "y", r=0.011))
    for x in (-0.4, -0.14, 0.14, 0.4):
        for y in (-0.2, 0.2):
            P.append(bolt("top_bolt", (x, y, 0.99), "z", r=0.013))
    for s in (-1, 1):
        for sy in (-1, 1):
            P.append(kit.box("corner", (0.06, 0.06, 0.12), loc=(s * 0.43, sy * 0.25, 0.14),
                             color=C["steel_light"], bev=0.005))
    for k in range(6):
        P.append(kit.box("vent2", (0.3, 0.008, 0.012), loc=(0.1, -0.283, 0.32 + k * 0.03), color=C["black"], tone=0.0))
    for k in range(5):
        P.append(kit.box("clamp", (0.05, 0.02, 0.03), loc=(-0.3, 0.33, 0.85 - k * 0.12), color=C["steel_dark"], tone=0.0))
    P.append(kit.cyl("gauge", 0.05, 0.03, loc=(0.24, 0.31, 0.72), rot=(PI / 2, 0, 0), color=C["white"], segs=12))
    P.append(kit.box("gauge_needle", (0.004, 0.004, 0.035), loc=(0.24, 0.328, 0.73), rot=(0, -0.7, 0),
                     color=C["red"], tone=0.0))
    for r in range(4):
        P.append(bolt("door_bolt", (-0.26 + r * 0.17, 0.315, 0.2), "y", r=0.01))
        P.append(bolt("door_bolt2", (-0.26 + r * 0.17, 0.315, 0.86), "y", r=0.01))
    for k in range(4):
        P.append(bolt("side_bolt", (0.455, -0.18 + k * 0.12, 0.55), "x", r=0.011))
    col = kit.box("battery_bank-col_0", (0.96, 0.6, 1.05), loc=(0, 0, 0.52), color="#ffffff", tone=0.0)
    return P, [col], []


# ------------------------------------------------------------------ floodlight
def floodlight():
    P = []
    # Tripod base
    P.append(kit.box("base", (0.5, 0.5, 0.06), loc=(0, 0, 0.03), color=C["steel_dark"], bev=0.01))
    for k in range(3):
        a = k * 2 * PI / 3 + 0.5
        x, y = 0.3 * math.cos(a), 0.3 * math.sin(a)
        P.append(kit.tube("leg", (0, 0, 0.06), (x, y, 0.35), 0.025, C["steel"], segs=8))
        P.append(kit.box("footpad", (0.09, 0.09, 0.03), loc=(x, y, 0.02), color=C["steel_dark"], bev=0.006))
        P.append(bolt("legbolt", (x * 0.7, y * 0.7, 0.3), "z", r=0.012))
    # Mast in sections with collars
    P.append(kit.cyl("mast", 0.055, 4.0, loc=(0, 0, 2.1), color=C["steel"], segs=20, tone=0.05))
    P.append(kit.cyl("mast_low", 0.075, 0.5, loc=(0, 0, 0.4), color=C["steel_dark"], segs=20))
    for z in (0.8, 1.4, 2.0, 2.6, 3.2, 3.7):
        P.append(kit.cyl("collar", 0.07, 0.05, loc=(0, 0, z), color=C["steel_dark"], segs=16))
        P.append(bolt("collar_bolt", (0.07, 0, z), "x", r=0.012))
    # Crank and control box
    P.append(kit.box("cbox", (0.18, 0.12, 0.24), loc=(0.12, 0.05, 1.1), color=C["green_dark"], bev=0.008))
    P.append(kit.cyl("crank", 0.04, 0.04, loc=(0.22, 0.05, 1.1), rot=(0, PI / 2, 0), color=C["steel_light"], segs=10))
    P.append(kit.tube("crank_arm", (0.24, 0.05, 1.1), (0.3, 0.05, 1.16), 0.012, C["steel_dark"], segs=6))
    # Crossbar with two lamp heads
    P.append(kit.box("crossbar", (1.0, 0.08, 0.08), loc=(0, 0, 4.05), color=C["steel_dark"], bev=0.008))
    for s in (-1, 1):
        x = s * 0.42
        P.append(kit.box("lamp_body", (0.34, 0.24, 0.26), loc=(x, 0.04, 4.05), color=C["yellow"], bev=0.012, segs=2))
        P.append(kit.box("lamp_glass", (0.28, 0.02, 0.2), loc=(x, 0.17, 4.05), color=C["glass"], tone=0.0))
        P.append(kit.cyl("reflector", 0.1, 0.08, loc=(x, 0.1, 4.05), rot=(PI / 2, 0, 0),
                         color=C["white"], segs=14))
        P.append(kit.cyl("bulb", 0.045, 0.09, loc=(x, 0.14, 4.05), rot=(PI / 2, 0, 0),
                         color=C["bulb"], segs=12))
        for dz in (-0.09, 0.09):
            P.append(kit.box("visor", (0.36, 0.1, 0.02), loc=(x, 0.2, 4.05 + dz), rot=(0.2, 0, 0),
                             color=C["steel_dark"], bev=0.004))
        P.append(kit.box("lamp_mount", (0.06, 0.08, 0.12), loc=(x, 0.0, 3.92), color=C["steel"], bev=0.006))
        P.append(bolt("lamp_bolt", (x, 0.06, 4.18), "z", r=0.012))
        for dx in (-0.12, 0.12):
            P.append(bolt("glass_bolt", (x + dx, 0.19, 4.05), "y", r=0.008))
        # Cable from the head down the mast
        P.append(cable(f"lcable{s}", [(x, -0.05, 3.98), (x * 0.5, -0.12, 3.4), (x * 0.2, -0.1, 2.4), (0.05, -0.06, 1.2)],
                       r=0.012, segs=6))
    # Small ladder steps on the mast
    for z in (1.6, 2.2, 2.8, 3.4):
        P.append(kit.box("step", (0.04, 0.24, 0.025), loc=(-0.07, 0, z), color=C["steel_dark"], tone=0.06))
    # Extra detail: more rungs, cable clips, lamp fins and glass frame, base bolts, counterweight
    for z in (0.9, 1.2, 1.5, 1.8, 2.1, 2.4, 3.0, 3.3, 3.6):
        P.append(kit.box("rung", (0.03, 0.2, 0.02), loc=(0.07, 0, z), color=C["steel"], tone=0.05))
    for z in (0.7, 1.0, 1.3, 1.6, 1.9, 2.2, 2.5, 2.8, 3.1, 3.4, 3.7):
        P.append(kit.box("mclip", (0.04, 0.03, 0.02), loc=(-0.055, -0.04, z), color=C["steel_dark"], tone=0.0))
    for s in (-1, 1):
        x = s * 0.42
        for k in range(6):
            P.append(kit.box("lamp_fin", (0.3, 0.01, 0.02), loc=(x, -0.06, 3.95 + k * 0.035),
                             color=C["steel_dark"], tone=0.06))
        for dz in (-0.09, 0.09):
            P.append(kit.box("glass_bar", (0.3, 0.015, 0.015), loc=(x, 0.185, 4.05 + dz),
                             color=C["steel_light"], tone=0.04))
        P.append(kit.cyl("bulb_socket", 0.035, 0.06, loc=(x, 0.09, 4.05), rot=(PI / 2, 0, 0),
                         color=C["steel_dark"], segs=10))
    for k in range(6):
        a = k * PI / 3
        P.append(bolt("base_bolt", (0.18 * math.cos(a), 0.18 * math.sin(a), 0.07), "z", r=0.014))
    for k in range(3):
        P.append(bolt("base_bolt2", (0.1 * k - 0.1, 0.21, 0.07), "z", r=0.012))
    P.append(kit.cyl("counterweight", 0.08, 0.12, loc=(0, -0.1, 3.9), color=C["steel_dark"], segs=12))
    for z in (0.5, 1.1, 1.7, 2.3, 2.9, 3.5):
        P.append(bolt("mast_bolt", (0.075, 0, z), "x", r=0.011))
    for s in (-1, 1):
        P.append(kit.box("lamp_cap", (0.34, 0.02, 0.04), loc=(s * 0.42, 0.02, 4.19),
                         color=C["steel_light"], tone=0.05))
        for dz in (-0.06, 0.06):
            P.append(bolt("head_bolt", (s * 0.42, -0.1, 4.05 + dz), "y", r=0.011))
    col = kit.box("floodlight-col_0", (1.0, 0.5, 4.2), loc=(0, 0, 2.1), color="#ffffff", tone=0.0)
    return P, [col], []


# ------------------------------------------------------------------ power pole
def power_pole():
    rnd = random.Random(303)
    P = []
    # Concrete footing
    P.append(kit.cyl("footing", 0.28, 0.3, loc=(0, 0, 0.15), color=C["concrete"], segs=12, tone=0.1))
    P.append(kit.cyl("footcap", 0.32, 0.06, loc=(0, 0, 0.03), color=C["concrete"], segs=12))
    # Wooden pole, 5 m, slightly tapered
    P.append(kit.cyl("pole", 0.13, 5.0, loc=(0, 0, 2.55), color=C["wood"], segs=24, r2=0.09, tone=0.08))
    for k in range(24):  # bark knots
        P.append(kit.box("knot", (0.03, 0.03, rnd.uniform(0.02, 0.06)),
                         loc=(rnd.uniform(-0.12, 0.12), rnd.uniform(-0.12, 0.12), rnd.uniform(0.4, 4.8)),
                         color=C["wood_dark"], tone=0.1))
    for z in (1.1, 2.3, 3.5):  # iron bands with bolts
        P.append(kit.cyl("band", 0.14, 0.05, loc=(0, 0, z), color=C["steel_dark"], segs=20))
        for k in range(4):
            a = k * PI / 2
            P.append(bolt("band_bolt", (0.14 * math.cos(a), 0.14 * math.sin(a), z), "x", r=0.012))
    # Crossarm with brace
    P.append(kit.box("arm", (2.0, 0.1, 0.12), loc=(0, 0, 4.7), color=C["wood_dark"], bev=0.01, tone=0.08))
    P.append(kit.box("arm_brace", (0.07, 0.07, 1.0), loc=(0, 0, 4.25), rot=(0, 0.7, 0), color=C["wood_dark"]))
    for s in (-1, 1):
        P.append(kit.tube("brace", (0, 0, 3.9), (s * 0.7, 0, 4.65), 0.022, C["wood_dark"], segs=8))
    # Four insulators on pegs
    for s in (-1, 1):
        for sy in (-1, 1):
            x = s * 0.82
            y = sy * 0.03
            P.append(kit.cyl("peg", 0.025, 0.18, loc=(x, y, 4.78), color=C["steel_dark"], segs=8))
            for k in range(3):
                P.append(kit.cyl("insulator", 0.07 - k * 0.008, 0.05, loc=(x, y, 4.85 + k * 0.05),
                                 color=C["glass"], segs=12))
            P.append(kit.cyl("ins_cap", 0.03, 0.04, loc=(x, y, 5.03), color=C["steel_light"], segs=8))
    # Sagging wires to both sides
    for sy in (-1, 1):
        a = 3.0
        pts = [(x, sy * 0.03, 5.0 - 0.5 * (1 - math.cosh(x / a) / math.cosh(1.0))) for x in
               [-3.0 + 6.0 * k / 24 for k in range(25)]]
        P.append(cable("wire", pts, r=0.012, color=C["black"], segs=6))
        for x in (-0.82, 0.82):
            P.append(kit.cyl("wirehook", 0.02, 0.06, loc=(x, sy * 0.03, 5.0), color=C["steel_light"], segs=8))
    # Transformer can on the pole
    P.append(kit.cyl("transformer", 0.16, 0.42, loc=(0.22, 0.16, 3.2), color=C["steel_dark"], segs=16, tone=0.08))
    P.append(kit.cyl("trans_top", 0.12, 0.05, loc=(0.22, 0.16, 3.44), color=C["steel"], segs=12))
    for k in range(10):
        P.append(kit.box("trans_fin", (0.02, 0.3, 0.02), loc=(0.22, 0.32, 3.05 + k * 0.03), color=C["steel"], tone=0.08))
    P.append(cable("trans_cable", [(0.22, 0.16, 3.0), (0.16, 0.2, 2.4), (0.1, 0.2, 1.8), (0.08, 0.14, 1.2)],
                   r=0.014, segs=6))
    # Danger sign
    P.append(kit.box("sign", (0.22, 0.02, 0.28), loc=(0, 0.13, 2.7), color=C["yellow"], tone=0.05))
    P.append(kit.box("sign_bolt", (0.05, 0.012, 0.12), loc=(0.0, 0.145, 2.7), rot=(0, 0.5, 0), color=C["black"], tone=0.0))
    P.append(kit.box("sign_bolt2", (0.05, 0.012, 0.12), loc=(-0.01, 0.145, 2.65), rot=(0, -0.5, 0), color=C["black"], tone=0.0))
    # Climbing spikes
    for z in (1.8, 2.6, 3.4):
        P.append(kit.box("spike", (0.14, 0.03, 0.03), loc=(-0.16, 0, z), color=C["steel_dark"]))
    # Extra detail: a lower crossarm with two more insulators, two lower wires, meter box,
    # more knots, band bolts and transformer fins
    P.append(kit.box("arm2", (1.4, 0.09, 0.1), loc=(0, 0, 3.9), color=C["wood_dark"], bev=0.008, tone=0.08))
    for s in (-1, 1):
        P.append(kit.cyl("peg2", 0.022, 0.15, loc=(s * 0.55, 0, 3.97), color=C["steel_dark"], segs=8))
        for k in range(2):
            P.append(kit.cyl("ins2", 0.055 - k * 0.008, 0.045, loc=(s * 0.55, 0, 4.04 + k * 0.045),
                             color=C["glass"], segs=12))
        a = 3.0
        pts = [(x, 0, 4.2 - 0.4 * (1 - math.cosh(x / a) / math.cosh(1.0))) for x in
               [-3.0 + 6.0 * k / 24 for k in range(25)]]
        P.append(cable("wire2", pts, r=0.01, color=C["black"], segs=6))
    P.append(kit.box("meter", (0.22, 0.1, 0.3), loc=(0.12, -0.16, 2.9), color=C["steel_dark"], bev=0.008))
    P.append(kit.box("meter_face", (0.16, 0.02, 0.2), loc=(0.12, -0.22, 2.9), color=C["white"], tone=0.08))
    P.append(kit.cyl("meter_dial", 0.06, 0.02, loc=(0.12, -0.235, 2.93), rot=(PI / 2, 0, 0),
                     color=C["glass"], segs=12))
    P.append(kit.box("meter_needle", (0.004, 0.004, 0.04), loc=(0.12, -0.245, 2.94), rot=(0, 0.8, 0),
                     color=C["red"], tone=0.0))
    for k in range(18):
        P.append(kit.box("knot2", (0.025, 0.025, rnd.uniform(0.02, 0.05)),
                         loc=(rnd.uniform(-0.11, 0.11), rnd.uniform(-0.11, 0.11), rnd.uniform(0.5, 4.4)),
                         color=C["wood_dark"], tone=0.1))
    for z in (1.1, 2.3, 3.5):
        for k in range(4):
            a2 = k * PI / 2 + PI / 4
            P.append(bolt("band_bolt2", (0.145 * math.cos(a2), 0.145 * math.sin(a2), z + 0.03), "x", r=0.01))
    for k in range(10):
        P.append(kit.box("trans_fin2", (0.02, 0.28, 0.02), loc=(0.22, 0.33, 3.05 + k * 0.03),
                         color=C["steel"], tone=0.08))
    for z in (1.5, 2.1, 2.7, 4.1, 4.6):
        P.append(kit.box("climber", (0.12, 0.02, 0.025), loc=(0.15, 0, z), color=C["steel_dark"]))
    col = kit.box("power_pole-col_0", (0.35, 0.35, 5.1), loc=(0, 0, 2.55), color="#ffffff", tone=0.0)
    return P, [col], []


# ------------------------------------------------------------------ run
def run(name, builder, views):
    kit.reset()
    parts, cols, marks = builder()
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj] + cols + marks)
    if os.environ.get("POWER_SHOTS", "1") != "0":
        for suffix, view, kw in views:
            kit.render(os.path.join(SHOTS, f"power_{name}_{suffix}.png"), [obj], view=view, **kw)
    flag = "ok" if 3000 <= tris <= 15000 else "OUT OF BUDGET"
    print(f"POWER {name}: {tris} tris, {len(cols)} colliders ({flag})")
    return tris


def main():
    run("generator_small", generator, [
        ("q34", (1, -0.8, 0.55), dict(size=900, lens=50, margin=1.0)),
        ("front", (0.15, 1, 0.3), dict(size=800, lens=55, margin=1.0)),
    ])
    run("solar_panel", solar, [
        ("q34", (0.9, -1, 0.5), dict(size=900, lens=50, margin=1.0)),
        ("front", (0, 1, 0.25), dict(size=800, lens=55, margin=1.0)),
    ])
    run("battery_bank", battery, [
        ("q34", (1, -0.8, 0.5), dict(size=900, lens=50, margin=1.0)),
        ("top", (0.6, -0.7, 1.2), dict(size=800, lens=50, target=((0, 0, 0.9), 0.8))),
    ])
    run("floodlight", floodlight, [
        ("q34", (1, -0.9, 0.4), dict(size=1000, lens=45, margin=1.0)),
        ("head", (0.6, -0.7, 0.9), dict(size=800, lens=60, target=((0, 0.1, 4.05), 0.8))),
    ])
    run("power_pole", power_pole, [
        ("q34", (1, -0.8, 0.2), dict(size=1000, lens=40, margin=1.0)),
        ("top", (0.5, -0.4, 1.3), dict(size=800, lens=55, target=((0, 0, 4.7), 1.2))),
    ])


if __name__ == "__main__":
    main()
