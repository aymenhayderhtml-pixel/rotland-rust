"""HQ workstations (V10-W3 B5): furnace, chem bench, reload bench, tanning rack, rain collector.

Run: blender -b --python tools/blender/hq/workstations_kit.py
Exports to assets/models/camp/<name>.glb with previews in assets/models/_previews.
Coordinates: metres, +Y forward, +Z up, origin bottom-centre.
"""
import math
import os
import sys

from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "camp")
SHOTS = kit.PREVIEW_DIR
PI = math.pi

C = {
    "iron": "#3b3936", "iron_light": "#5a554e", "rust": "#7a4428", "soot": "#1d1c1b",
    "steel": "#6d7074", "steel_dark": "#34363a", "rivet": "#a3a6aa",
    "wood": "#6b4a2e", "wood_light": "#8a6440", "wood_dark": "#4a3320",
    "leather": "#a8743f", "hide": "#c2a06a",
    "glass": "#9fc9c9", "liquid_a": "#6fae62", "liquid_b": "#b06a4a", "liquid_c": "#7a9ac2",
    "paper": "#d9cba8", "fire": "#e8892f", "ember": "#f2d27a", "coal": "#23211f",
    "brass": "#c9a227", "copper": "#b87333", "water": "#3b6a86",
}


def wood(name, size, loc, color=None, bev=0.012, segs=1, tone=0.09, rot=(0, 0, 0)):
    return kit.box(name, size, loc=loc, rot=rot, color=color or C["wood"], bev=bev, segs=segs, tone=tone)


def metal(name, size, loc, color=None, bev=0.008, segs=1, tone=0.06, rot=(0, 0, 0)):
    return kit.box(name, size, loc=loc, rot=rot, color=color or C["iron"], bev=bev, segs=segs, tone=tone)


def rivet(name, pos, axis="y", r=0.012, depth=0.01, color=None, segs=8):
    rot = {"x": (0, PI / 2, 0), "y": (PI / 2, 0, 0), "z": (0, 0, 0)}[axis]
    return kit.cyl(name, r, depth, loc=pos, rot=rot, color=color or C["rivet"], segs=segs, tone=0.0)


def bolt_ring(prefix, count, radius, z, center=(0, 0), axis="z", color=None):
    out = []
    for i in range(count):
        a = 2 * PI * i / count
        p = (center[0] + radius * math.cos(a), center[1] + radius * math.sin(a), z)
        out.append(rivet(f"{prefix}_{i}", p, axis=axis, color=color))
    return out


def collider(name, size, h):
    return kit.box(f"{name}-col_0", (size[0], size[1], h), loc=(0, 0, h / 2), color="#ffffff", tone=0.0)


# ------------------------------------------------------------------ furnace
def furnace():
    P = []
    # stone/iron plinth and body
    P.append(metal("plinth", (1.34, 1.16, 0.14), (0, 0, 0.07), C["steel_dark"], bev=0.02, segs=2))
    P.append(metal("body", (1.14, 0.98, 1.12), (0, 0, 0.70), C["iron"], bev=0.03, segs=2))
    P.append(metal("body_top", (1.26, 1.08, 0.09), (0, 0, 1.30), C["steel_dark"], bev=0.015, segs=2))
    for x in (-0.45, 0.45):
        P.append(metal("corner", (0.08, 1.0, 1.02), (x, 0, 0.72), C["rust"], bev=0.006))
    # front fire door
    P.append(metal("door_frame", (0.66, 0.05, 0.60), (0, 0.515, 0.66), C["steel_dark"], bev=0.01, segs=2))
    P.append(metal("door", (0.54, 0.05, 0.48), (0, 0.555, 0.66), C["iron_light"], bev=0.012, segs=2))
    P.append(metal("door_band", (0.56, 0.02, 0.07), (0, 0.585, 0.86), C["rust"], bev=0.004))
    P.append(metal("door_band2", (0.56, 0.02, 0.07), (0, 0.585, 0.46), C["rust"], bev=0.004))
    # glow behind the grate bars
    P.append(metal("fire_glow", (0.44, 0.01, 0.36), (0, 0.53, 0.66), C["fire"], bev=0.0))
    for i in range(6):
        P.append(metal("grate", (0.46, 0.02, 0.018), (0, 0.575, 0.52 + i * 0.055), C["soot"], bev=0.0))
    # hinges and latch
    for z in (0.48, 0.66, 0.84):
        P.append(rivet("hinge", (-0.30, 0.585, z), "y", r=0.025, depth=0.05, color=C["steel"]))
    P.append(kit.pipe("latch", [(-0.02, 0.60, 0.66), (0.10, 0.66, 0.66), (0.10, 0.66, 0.56)], 0.012, C["steel"], segs=8))
    # ash door at the bottom
    P.append(metal("ash_door", (0.40, 0.04, 0.22), (0, 0.515, 0.28), C["iron_light"], bev=0.008))
    for i in range(4):
        P.append(metal("ash_bar", (0.34, 0.015, 0.012), (0, 0.54, 0.22 + i * 0.04), C["soot"]))
    # chimney
    P.append(kit.cyl("chimney", 0.11, 0.85, loc=(0.28, -0.18, 1.72), color=C["soot"], segs=20, tone=0.05))
    P.append(kit.cyl("chimney_ring", 0.135, 0.06, loc=(0.28, -0.18, 1.42), color=C["rust"], segs=20))
    P.append(kit.cyl("chimney_ring2", 0.13, 0.05, loc=(0.28, -0.18, 1.95), color=C["rust"], segs=20))
    P.append(kit.cyl("chimney_cap", 0.19, 0.05, loc=(0.28, -0.18, 2.17), color=C["steel_dark"], segs=20))
    P.append(kit.cyl("chimney_cap2", 0.12, 0.10, loc=(0.28, -0.18, 2.12), color=C["soot"], segs=16, r2=0.16))
    # coal hopper on the back
    P.append(kit.box("hopper", (0.5, 0.34, 0.24), loc=(-0.28, -0.48, 1.42), color=C["rust"], bev=0.012))
    P.append(kit.box("hopper_rim", (0.56, 0.40, 0.04), loc=(-0.28, -0.48, 1.55), color=C["steel_dark"], bev=0.008))
    P.append(kit.box("hopper_coal", (0.42, 0.28, 0.03), loc=(-0.28, -0.48, 1.52), color=C["coal"]))
    # side pipe and water jacket
    P.append(kit.pipe("pipe", [(0.58, 0.30, 0.35), (0.70, 0.30, 0.35), (0.70, 0.30, 1.05), (0.58, 0.30, 1.05)], 0.028, C["copper"], segs=10))
    P.append(kit.cyl_x("valve", 0.05, 0.05, (0.70, 0.30, 0.72), C["brass"], segs=10))
    for i in range(7):
        P.append(rivet("side_rivet", (0.575, 0.42, 0.25 + i * 0.14), "x", r=0.014))
    # tools
    P.append(kit.tube("poker", (-0.55, 0.62, 0.05), (-0.62, 0.55, 1.05), 0.014, C["steel"], segs=8))
    P.append(kit.pipe("tongs", [(-0.70, 0.50, 0.02), (-0.67, 0.52, 0.28), (-0.72, 0.55, 0.55)], 0.012, C["steel_dark"], segs=8))
    # rivet rows on the body edges
    for i in range(8):
        for s in (-1, 1):
            P.append(rivet("body_rivet", (s * 0.48, 0.495, 0.22 + i * 0.13), "y"))
            P.append(rivet("back_rivet", (s * 0.48, -0.495, 0.22 + i * 0.13), "y"))
    P += bolt_ring("top_bolt", 12, 0.56, 1.35, axis="z")
    return P, [collider("furnace", (1.34, 1.16, 2.2), 2.2)], []


# ------------------------------------------------------------------ chem bench
def flask(name, base, h, color, liquid, scale=1.0):
    P = []
    x, y, z = base
    P.append(kit.cyl(name + "_bulb", 0.085 * scale, 0.11 * scale, loc=(x, y, z + 0.055 * scale), color=color, segs=20, r2=0.065 * scale, tone=0.0))
    P.append(kit.cyl(name + "_neck", 0.028 * scale, 0.13 * scale, loc=(x, y, z + 0.16 * scale), color=color, segs=14, tone=0.0))
    P.append(kit.cyl(name + "_lip", 0.036 * scale, 0.02 * scale, loc=(x, y, z + 0.23 * scale), color=color, segs=14, tone=0.0))
    P.append(kit.cyl(name + "_liquid", 0.072 * scale, 0.06 * scale, loc=(x, y, z + 0.04 * scale), color=liquid, segs=18, tone=0.02))
    return P


def chem_bench():
    P = []
    w, d = 1.8, 0.72
    P.append(wood("top", (w, d, 0.07), (0, 0, 0.88), C["wood_light"], bev=0.01, segs=2))
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(wood("leg", (0.08, 0.08, 0.85), (sx * (w / 2 - 0.08), sy * (d / 2 - 0.08), 0.425), C["wood_dark"]))
    P.append(wood("shelf", (w - 0.2, d - 0.14, 0.05), (0, 0, 0.32), C["wood"], bev=0.006))
    P.append(wood("brace", (w - 0.2, 0.05, 0.05), (0, -d / 2 + 0.08, 0.60), C["wood_dark"]))
    # back board and pegs
    P.append(wood("back", (w, 0.05, 0.62), (0, -d / 2 + 0.02, 1.24), C["wood"], bev=0.006))
    for i in range(6):
        P.append(rivet("back_peg", (-0.7 + i * 0.28, -d / 2 + 0.07, 1.30), "y", r=0.02, depth=0.05, color=C["steel"]))
    # work top clutter: flasks on a tray
    P.append(metal("tray", (0.62, 0.34, 0.03), (-0.48, 0.02, 0.93), C["steel"], bev=0.006))
    P += flask("flask_green", (-0.62, 0.02, 0.945), 1.0, C["glass"], C["liquid_a"])
    P += flask("flask_red", (-0.42, 0.02, 0.945), 0.85, C["glass"], C["liquid_b"], 0.85)
    P += flask("flask_blue", (-0.25, 0.03, 0.945), 0.7, C["glass"], C["liquid_c"], 0.7)
    # burner under a stand
    P.append(kit.cyl("burner_base", 0.09, 0.05, loc=(0.02, 0.02, 0.94), color=C["steel_dark"], segs=16))
    P.append(kit.cyl("burner_tube", 0.02, 0.12, loc=(0.02, 0.02, 1.02), color=C["brass"], segs=10))
    P.append(kit.cyl("burner_flame", 0.035, 0.09, loc=(0.02, 0.02, 1.12), color=C["fire"], segs=12, r2=0.005))
    P.append(kit.cyl("stand_base", 0.10, 0.03, loc=(0.02, 0.02, 0.925), color=C["iron"], segs=16))
    P.append(kit.cyl("stand_pole", 0.012, 0.55, loc=(0.10, 0.02, 1.21), color=C["steel"], segs=10))
    P.append(kit.cyl_x("stand_clamp", 0.03, 0.14, (0.06, 0.02, 1.32), C["steel_dark"], segs=10))
    P.append(kit.cyl("beaker", 0.06, 0.10, loc=(0.02, 0.02, 1.30), color=C["glass"], segs=16))
    # vial rack
    P.append(wood("rack", (0.36, 0.14, 0.06), (0.48, 0.12, 0.945), C["wood_dark"], bev=0.006))
    for i in range(5):
        P.append(kit.cyl("vial", 0.022, 0.12, loc=(0.34 + i * 0.07, 0.12, 1.03), color=C["glass"], segs=10))
        P.append(kit.cyl("vial_liquid", 0.018, 0.05, loc=(0.34 + i * 0.07, 0.12, 1.00), color=[C["liquid_a"], C["liquid_b"], C["liquid_c"]][i % 3], segs=8))
        P.append(kit.cyl("vial_cap", 0.026, 0.015, loc=(0.34 + i * 0.07, 0.12, 1.095), color=C["wood_dark"], segs=8))
    # sink at the right
    P.append(metal("sink", (0.45, 0.32, 0.08), (0.55, -0.16, 0.915), C["steel"], bev=0.01))
    P.append(metal("sink_bowl", (0.35, 0.22, 0.02), (0.55, -0.16, 0.90), C["steel_dark"]))
    P.append(kit.pipe("faucet", [(0.68, -0.28, 0.95), (0.68, -0.28, 1.10), (0.60, -0.20, 1.10)], 0.014, C["brass"], segs=8))
    P.append(kit.cyl_x("tap", 0.015, 0.06, (0.60, -0.20, 1.08), C["brass"], segs=8))
    # book and notes
    P.append(wood("book", (0.24, 0.17, 0.035), (-0.05, -0.20, 0.93), C["paper"], bev=0.004))
    P.append(wood("book2", (0.22, 0.16, 0.03), (-0.03, -0.20, 0.96), C["leather"], bev=0.004))
    P.append(wood("paper", (0.20, 0.14, 0.004), (0.28, -0.25, 0.918), C["paper"], bev=0.0))
    # wall pipe
    P += [kit.pipe("wall_pipe", [(-w / 2 + 0.1, -d / 2 + 0.04, 1.55), (w / 2 - 0.1, -d / 2 + 0.04, 1.55)], 0.02, C["copper"], segs=8)]
    P.append(kit.cyl("gauge", 0.055, 0.03, loc=(0.35, -d / 2 + 0.06, 1.55), rot=(PI / 2, 0, 0), color=C["brass"], segs=14))
    return P, [collider("chem_bench", (1.8, 0.72, 1.6), 1.6)], []


# ------------------------------------------------------------------ reload bench
def reload_bench():
    P = []
    w, d = 1.9, 0.75
    P.append(wood("top", (w, d, 0.08), (0, 0, 0.86), C["wood_light"], bev=0.01, segs=2))
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(wood("leg", (0.09, 0.09, 0.82), (sx * (w / 2 - 0.09), sy * (d / 2 - 0.09), 0.41), C["wood_dark"]))
    P.append(wood("shelf", (w - 0.24, d - 0.18, 0.05), (0, 0, 0.28), C["wood"], bev=0.006))
    P.append(wood("back", (w, 0.04, 0.7), (0, -d / 2 + 0.02, 1.2), C["wood"], bev=0.006))
    # tool board: wrench, screwdriver, hammer
    P.append(metal("tool_plate", (0.55, 0.02, 0.42), (0.45, -d / 2 + 0.06, 1.18), C["steel_dark"], bev=0.004))
    P.append(kit.pipe("wrench", [(0.28, -d / 2 + 0.075, 1.32), (0.55, -d / 2 + 0.075, 1.32)], 0.016, C["steel"], segs=8))
    P.append(kit.cyl("wrench_head", 0.045, 0.025, loc=(0.27, -d / 2 + 0.075, 1.32), rot=(PI / 2, 0, 0), color=C["steel"], segs=12))
    P.append(kit.tube("screwdriver", (0.62, -d / 2 + 0.075, 1.08), (0.62, -d / 2 + 0.075, 1.30), 0.012, C["brass"], segs=8))
    P.append(wood("hammer_handle", (0.02, 0.02, 0.22), (0.45, -d / 2 + 0.075, 1.16), C["wood_light"], bev=0.004))
    P.append(metal("hammer_head", (0.11, 0.04, 0.04), (0.45, -d / 2 + 0.075, 1.28), C["steel_dark"], bev=0.006))
    # reloading press: two posts, top bar, lever, die and ram
    P.append(metal("press_base", (0.34, 0.26, 0.06), (-0.55, 0.0, 0.92), C["steel_dark"], bev=0.01, segs=2))
    for sx in (-1, 1):
        P.append(metal("press_post", (0.06, 0.08, 0.55), (-0.55 + sx * 0.11, 0.04, 1.20), C["iron"], bev=0.008))
    P.append(metal("press_top", (0.30, 0.10, 0.07), (-0.55, 0.04, 1.49), C["steel_dark"], bev=0.01))
    P.append(kit.cyl("die", 0.045, 0.12, loc=(-0.55, 0.04, 1.38), color=C["steel"], segs=16))
    P.append(kit.cyl("ram", 0.03, 0.16, loc=(-0.55, 0.04, 1.27), color=C["steel"], segs=14))
    P.append(kit.cyl("shell_plate", 0.07, 0.02, loc=(-0.55, 0.04, 1.18), color=C["brass"], segs=16))
    P.append(kit.tube("lever", (-0.55, 0.10, 1.48), (-0.42, 0.34, 1.62), 0.018, C["steel_dark"], segs=8))
    P.append(kit.cyl("lever_knob", 0.035, 0.08, loc=(-0.42, 0.34, 1.62), rot=(0, PI / 2, 0), color=C["wood_dark"], segs=10))
    # powder measure
    P.append(kit.cyl("measure_body", 0.07, 0.22, loc=(0.05, -0.10, 1.05), color=C["brass"], segs=18))
    P.append(kit.cyl("measure_hoppers", 0.09, 0.10, loc=(0.05, -0.10, 1.21), color=C["glass"], segs=18, r2=0.05))
    P.append(kit.cyl_x("measure_handle", 0.015, 0.16, (0.15, -0.10, 1.0), C["steel"], segs=8))
    P.append(kit.cyl("measure_tube", 0.02, 0.12, loc=(0.05, -0.02, 0.99), color=C["steel"], segs=10))
    # scale
    P.append(metal("scale_base", (0.20, 0.12, 0.04), (0.45, 0.05, 0.93), C["steel_dark"], bev=0.006))
    P.append(kit.tube("scale_beam", (0.36, 0.05, 1.05), (0.58, 0.05, 1.02), 0.008, C["brass"], segs=6))
    P.append(kit.cyl("scale_pan", 0.07, 0.015, loc=(0.60, 0.05, 1.0), color=C["brass"], segs=14))
    P.append(kit.cyl("scale_pan2", 0.07, 0.015, loc=(0.34, 0.05, 1.08), color=C["brass"], segs=14))
    # ammo boxes
    for i, (x, col) in enumerate([(-0.10, C["wood_dark"]), (0.20, C["steel_dark"]), (0.48, C["wood_dark"])]):
        P.append(wood("ammo_box", (0.22, 0.16, 0.10), (x, 0.24, 0.95), col, bev=0.008))
        P.append(wood("ammo_lid", (0.24, 0.18, 0.03), (x, 0.24, 1.015), col, bev=0.006))
        P.append(metal("ammo_label", (0.12, 0.01, 0.05), (x, 0.325, 0.97), C["paper"], bev=0.0))
    # casings in a tray
    P.append(metal("tray", (0.5, 0.24, 0.025), (0.62, 0.25, 0.90), C["steel"], bev=0.006))
    for i in range(5):
        for j in range(3):
            P.append(kit.cyl("casing", 0.012, 0.05, loc=(0.44 + i * 0.09, 0.19 + j * 0.06, 0.935), color=C["brass"], segs=8))
    # vise on the left corner
    P.append(metal("vise_base", (0.18, 0.18, 0.06), (-0.88, 0.26, 0.93), C["steel_dark"], bev=0.008))
    P.append(metal("vise_jaw", (0.12, 0.08, 0.10), (-0.88, 0.30, 1.0), C["steel"], bev=0.006))
    P.append(metal("vise_jaw2", (0.12, 0.08, 0.10), (-0.88, 0.20, 1.0), C["steel"], bev=0.006))
    P.append(kit.cyl_x("vise_screw", 0.016, 0.22, (-0.88, 0.35, 1.0), C["steel_dark"], segs=8))
    P.append(kit.cyl_x("vise_handle", 0.01, 0.16, (-0.88, 0.46, 1.0), C["steel"], segs=6))
    # bullet mold and ingots
    P.append(metal("mold", (0.16, 0.08, 0.04), (-0.28, 0.24, 0.925), C["steel_dark"], bev=0.006))
    P.append(kit.pipe("mold_handle", [(-0.36, 0.24, 0.93), (-0.48, 0.24, 0.95)], 0.012, C["steel"], segs=6))
    P.append(metal("lead_ingot", (0.14, 0.06, 0.04), (0.20, -0.28, 0.92), C["steel"], bev=0.006))
    return P, [collider("reload_bench", (1.9, 0.75, 1.6), 1.6)], []


# ------------------------------------------------------------------ tanning rack
def tanning_rack():
    P = []
    w, d = 1.5, 0.55
    # A-frame legs and top beam
    for sx in (-1, 1):
        P.append(wood("leg_a", (0.08, 0.08, 1.55), (sx * 0.62, 0.10, 0.78), C["wood"], rot=(0.28, 0, 0), bev=0.008))
        P.append(wood("leg_b", (0.08, 0.08, 1.55), (sx * 0.62, -0.10, 0.78), C["wood"], rot=(-0.28, 0, 0), bev=0.008))
        P.append(wood("foot", (0.12, 0.75, 0.08), (sx * 0.62, 0, 0.04), C["wood_dark"], bev=0.008))
        P.append(wood("cross", (0.06, 0.06, 0.06), (sx * 0.62, 0, 0.60), C["wood_dark"]))
    P.append(wood("beam", (w + 0.2, 0.09, 0.09), (0, 0, 1.62), C["wood_light"], bev=0.01, segs=2))
    P.append(wood("beam2", (w, 0.07, 0.07), (0, 0, 1.18), C["wood"], bev=0.008))
    # stretched hide: a thin wavy sheet with corner ties
    hide = kit.box("hide_sheet", (1.05, 0.02, 0.72), loc=(0, 0, 1.36), color=C["hide"])
    kit.jitter_verts(hide, 0.018, seed=5)
    P.append(hide)
    for sx in (-1, 1):
        for z in (1.05, 1.66):
            P.append(kit.pipe("tie", [(sx * 0.52, 0, z - (0.05 if z > 1.5 else -0.05)), (sx * 0.60, 0.02, z)], 0.008, C["leather"], segs=6))
            P.append(kit.cyl("peg", 0.014, 0.05, loc=(sx * 0.60, 0.02, z), rot=(PI / 2, 0, 0), color=C["wood_dark"], segs=8))
    for i in range(9):
        P.append(kit.cyl("stitch", 0.008, 0.03, loc=(-0.45 + i * 0.11, 0.01, 1.02), rot=(PI / 2, 0, 0), color=C["wood_dark"], segs=6))
    # scraper knife on the beam
    P.append(metal("knife_blade", (0.03, 0.005, 0.22), (0.5, 0.05, 1.30), C["steel"], bev=0.0, rot=(0.2, 0, 0)))
    P.append(wood("knife_handle", (0.035, 0.035, 0.12), (0.5, 0.06, 1.14), C["wood_dark"], bev=0.006))
    # tanning bucket and liquid
    P.append(kit.cyl("bucket", 0.22, 0.38, loc=(-0.55, 0.28, 0.19), color=C["wood"], segs=20, tone=0.1))
    P.append(kit.cyl("bucket_inside", 0.19, 0.02, loc=(-0.55, 0.28, 0.34), color=C["liquid_b"], segs=20))
    for i in range(3):
        P.append(kit.cyl("bucket_band", 0.225, 0.03, loc=(-0.55, 0.28, 0.08 + i * 0.12), color=C["steel_dark"], segs=20))
    P.append(kit.pipe("bucket_handle", [(-0.70, 0.28, 0.36), (-0.55, 0.28, 0.46), (-0.40, 0.28, 0.36)], 0.01, C["steel_dark"], segs=6))
    # a second drying hide over the low bar
    hide2 = kit.box("hide_drying", (0.55, 0.02, 0.38), loc=(-0.30, 0.06, 1.00), color=C["leather"])
    kit.jitter_verts(hide2, 0.012, seed=9)
    P.append(hide2)
    P.append(kit.cyl("peg2", 0.012, 0.05, loc=(-0.30, 0.06, 1.20), rot=(PI / 2, 0, 0), color=C["wood_dark"], segs=8))
    return P, [collider("tanning_rack", (1.6, 0.8, 1.8), 1.8)], []


# ------------------------------------------------------------------ rain collector
def rain_collector():
    P = []
    # stand
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(wood("stand_leg", (0.07, 0.07, 0.30), (sx * 0.28, sy * 0.22, 0.15), C["wood_dark"]))
    # barrel: staves around a core
    P.append(kit.cyl("barrel", 0.34, 0.95, loc=(0, 0, 0.75), color=C["wood"], segs=24, tone=0.10))
    for i in range(14):
        a = 2 * PI * i / 14
        P.append(kit.box("stave", (0.03, 0.05, 0.92), loc=(0.335 * math.cos(a), 0.335 * math.sin(a), 0.75),
                         rot=(0, 0, a), color=C["wood_light"], bev=0.004))
    for z in (0.38, 0.75, 1.12):
        P.append(kit.cyl("band", 0.365, 0.05, loc=(0, 0, z), color=C["steel_dark"], segs=24, tone=0.05))
        P += bolt_ring(f"band_{int(z*100)}", 10, 0.372, z, axis="z")
    # funnel and mesh
    P.append(kit.cyl("funnel", 0.58, 0.28, loc=(0, 0, 1.35), color=C["steel_dark"], segs=24, r2=0.34, tone=0.06))
    P.append(kit.cyl("funnel_inside", 0.50, 0.02, loc=(0, 0, 1.46), color=C["water"], segs=24, r2=0.30))
    for i in range(7):
        P.append(kit.box("mesh_x", (1.10, 0.012, 0.012), loc=(0, -0.45 + i * 0.15, 1.48), color=C["steel"]))
        P.append(kit.box("mesh_y", (0.012, 1.02, 0.012), loc=(-0.45 + i * 0.15, 0, 1.48), color=C["steel"]))
    P.append(kit.cyl("mesh_ring", 0.56, 0.03, loc=(0, 0, 1.48), color=C["steel"], segs=24))
    # down pipe into the barrel
    P.append(kit.tube("down_pipe", (0, 0, 1.22), (0, 0, 1.10), 0.05, C["steel_dark"], segs=12))
    # tap at the front
    P.append(kit.pipe("tap_pipe", [(0, 0.33, 0.45), (0, 0.45, 0.45), (0, 0.45, 0.38)], 0.022, C["brass"], segs=10))
    P.append(kit.cyl_x("tap_handle", 0.012, 0.10, (0, 0.45, 0.50), C["brass"], segs=8))
    # overflow pipe on the side
    P.append(kit.pipe("overflow", [(0.35, -0.18, 1.10), (0.45, -0.18, 1.10), (0.45, -0.18, 0.80)], 0.018, C["copper"], segs=8))
    # lid leaning against the barrel
    P.append(kit.cyl("lid", 0.38, 0.04, loc=(-0.55, 0.12, 0.40), rot=(0.35, 0.15, 0), color=C["wood_light"], segs=20))
    P.append(kit.pipe("lid_handle", [(-0.70, 0.12, 0.52), (-0.55, 0.12, 0.58), (-0.40, 0.12, 0.52)], 0.012, C["steel_dark"], segs=6))
    # bucket
    P.append(kit.cyl("bucket", 0.16, 0.24, loc=(0.58, 0.18, 0.12), color=C["steel_dark"], segs=18, tone=0.08))
    P.append(kit.cyl("bucket_water", 0.14, 0.02, loc=(0.58, 0.18, 0.22), color=C["water"], segs=18))
    return P, [collider("rain_collector", (1.2, 1.2, 1.6), 1.6)], []


def run(name, builder, view=(1, -1, 0.5), size=700, dense=2):
    kit.reset()
    parts, cols, marks = builder()
    obj = kit.join(parts, name)
    # HQ density: a fine bevel over every hard edge lifts the mesh into the 5-20k budget
    kit.bevel(obj, 0.003, dense, 30.0)
    kit.apply_mods(obj)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj] + cols + marks)
    kit.render(os.path.join(SHOTS, name + ".png"), [obj], view=view, size=size, margin=1.0)
    print(f"WORKSTATION {name}: {tris} tris, {len(cols)} colliders")
    return tris


def main():
    run("furnace", furnace, view=(0.8, 1, 0.4), dense=1)
    run("chem_bench", chem_bench, view=(0.9, 1, 0.45))
    run("reload_bench", reload_bench, view=(0.9, 1, 0.45))
    run("tanning_rack", tanning_rack, view=(0.9, 1, 0.3))
    run("rain_collector", rain_collector, view=(0.9, 1, 0.4))


if __name__ == "__main__":
    main()
