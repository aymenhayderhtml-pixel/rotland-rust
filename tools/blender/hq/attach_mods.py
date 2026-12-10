"""C5 weapon attachment models: bayonet, weapon light, laser, nail wrap, serrated edge, grip tape.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/attach_mods.py
Outputs: assets/models/attachments/<id>.glb
Previews: assets/models/_previews/attach_<id>.png

Coordinates: metres, +Y forward (the barrel / shaft direction), +Z up, origin at the mount
point. Every model is 100-800 triangles. The stat effects live in data/attachments.json and
game_core/src/weapons/attachments.rs.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "attachments")
SHOTS = kit.PREVIEW_DIR
PI = math.pi

C = {
    "steel": "#8a8e92", "steel_dark": "#4a4e52", "black": "#22242a", "gun_black": "#2f3238",
    "edge": "#c9d0d6", "brass": "#a88a4a", "lens": "#f2d27a", "red": "#a33a2e",
    "leather": "#5a4128", "tape": "#3c4045", "wood": "#6b4a2e",
}


def along_y(name, r, depth, y, color, segs=10, z=0.0, r2=None):
    """Cylinder whose axis is +Y, centred at (0, y, z)."""
    return kit.cyl(name, r, depth, loc=(0, y, z), rot=(PI / 2, 0, 0), color=color,
                   segs=segs, r2=r2)


# ------------------------------------------------------------------ ranged
def bayonet():
    P = []
    # Socket collar that slips over the muzzle, then the blade running forward.
    P.append(along_y("socket", 0.014, 0.030, 0.0, C["steel_dark"], segs=8))
    P.append(along_y("socket_lip", 0.016, 0.006, 0.016, C["steel"], segs=8))
    P.append(kit.box("blade", (0.010, 0.150, 0.026), loc=(0, 0.100, 0.004), color=C["steel"], bev=0.002))
    P.append(kit.box("edge", (0.004, 0.140, 0.012), loc=(0, 0.095, 0.020), color=C["edge"]))
    # Clip point: a short tapered top section.
    P.append(kit.prism("tip", [(0.170, -0.008), (0.205, 0.002), (0.170, 0.016)],
                       lambda y, z: 0.005, C["edge"]))
    # Handle and guard behind the socket.
    P.append(kit.box("guard", (0.030, 0.008, 0.020), loc=(0, -0.020, 0.0), color=C["steel_dark"]))
    P.append(along_y("handle", 0.010, 0.050, -0.045, C["leather"], segs=8))
    P.append(along_y("pommel", 0.012, 0.008, -0.072, C["steel_dark"], segs=8))
    return P, [], []


def weapon_light():
    P = []
    # Rail clamp under the barrel, lamp body, lens and a thumb switch.
    P.append(kit.box("clamp", (0.026, 0.040, 0.012), loc=(0, 0, 0.006), color=C["gun_black"]))
    P.append(kit.box("clamp_jaw", (0.030, 0.012, 0.010), loc=(0, 0, -0.004), color=C["steel_dark"]))
    P.append(along_y("body", 0.013, 0.056, 0.020, C["black"], segs=10, z=-0.014))
    P.append(along_y("bezel", 0.015, 0.008, 0.050, C["steel_dark"], segs=10, z=-0.014))
    P.append(along_y("lens", 0.012, 0.004, 0.055, C["lens"], segs=10, z=-0.014))
    P.append(kit.box("switch", (0.008, 0.010, 0.008), loc=(0, -0.004, -0.026), color=C["red"]))
    return P, [], []


def laser():
    P = []
    P.append(kit.box("clamp", (0.022, 0.032, 0.010), loc=(0, 0, 0.005), color=C["gun_black"]))
    P.append(along_y("body", 0.009, 0.040, 0.012, C["steel_dark"], segs=8, z=-0.010))
    P.append(along_y("ring", 0.010, 0.004, 0.030, C["black"], segs=8, z=-0.010))
    P.append(along_y("lens", 0.007, 0.004, 0.034, C["red"], segs=8, z=-0.010))
    P.append(kit.box("switch", (0.006, 0.008, 0.006), loc=(0, -0.008, -0.018), color=C["brass"]))
    P.append(kit.cyl("screw", 0.003, 0.008, loc=(0, -0.012, 0.010), color=C["brass"], segs=6))
    return P, [], []


# ------------------------------------------------------------------ melee
def nail_wrap():
    P = []
    # Leather wrap around the shaft, with six rusty nails poking out.
    P.append(along_y("wrap", 0.019, 0.060, 0.0, C["leather"], segs=10))
    P.append(along_y("wrap_edge0", 0.021, 0.006, -0.030, C["tape"], segs=10))
    P.append(along_y("wrap_edge1", 0.021, 0.006, 0.030, C["tape"], segs=10))
    for i in range(6):
        a = i * math.tau / 6
        d = (math.cos(a), 0.0, math.sin(a))
        base = (d[0] * 0.018, -0.020 + i * 0.008, d[2] * 0.018)
        tip = (d[0] * 0.040, base[1] + 0.006, d[2] * 0.040)
        P.append(kit.tube(f"nail{i}", base, tip, 0.0025, C["steel"], segs=5, r1=0.001))
    return P, [], []


def serrated_edge():
    # A saw-toothed strip lashed along the shaft: profile in (y, z), extruded across X.
    n = 7
    y0, y1 = -0.085, 0.085
    base_z, tooth_z = 0.010, 0.028
    step = (y1 - y0) / n
    profile = [(y0, -0.010), (y1, -0.010), (y1, base_z)]
    for i in range(n):
        ya = y1 - i * step
        profile.append((ya - step * 0.55, tooth_z))
        profile.append((ya - step, base_z))
    P = [kit.prism("teeth", profile, lambda y, z: 0.004, C["edge"])]
    for y in (-0.060, 0.060):
        P.append(kit.box("lash", (0.012, 0.010, 0.030), loc=(0, y, 0.0), color=C["tape"]))
    for y in (-0.060, 0.0, 0.060):
        P.append(kit.cyl("rivet", 0.003, 0.014, loc=(0, y, 0.0), rot=(0, PI / 2, 0),
                         color=C["brass"], segs=6))
    return P, [], []


def grip_tape():
    P = []
    # Overlapping tape bands with a raised seam.
    for i in range(5):
        y = -0.032 + i * 0.016
        P.append(along_y(f"band{i}", 0.017, 0.020, y, C["tape"], segs=10))
    P.append(kit.box("seam", (0.004, 0.090, 0.004), loc=(0.016, 0, 0.012), color=C["black"]))
    return P, [], []


# ------------------------------------------------------------------ run
BUILDERS = {
    "bayonet": bayonet,
    "weapon_light": weapon_light,
    "laser": laser,
    "nail_wrap": nail_wrap,
    "serrated_edge": serrated_edge,
    "grip_tape": grip_tape,
}

VIEWS = {
    "bayonet": (1.0, -0.9, 0.5),
    "weapon_light": (1.0, -0.9, 0.6),
    "laser": (1.0, -0.9, 0.6),
    "nail_wrap": (1.0, -0.9, 0.5),
    "serrated_edge": (1.0, -0.9, 0.6),
    "grip_tape": (1.0, -0.9, 0.5),
}


def run(name, builder, view):
    kit.reset()
    parts, cols, marks = builder()
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj] + cols + marks)
    if os.environ.get("ATTACH_SHOTS", "1") != "0":
        kit.render(os.path.join(SHOTS, f"attach_{name}.png"), [obj], view=view, size=512, lens=55, margin=1.1)
    flag = "ok" if 100 <= tris <= 800 else "OUT OF BUDGET"
    print(f"ATTACH {name}: {tris} tris ({flag})")
    return tris


def main():
    for name, builder in BUILDERS.items():
        run(name, builder, VIEWS[name])


if __name__ == "__main__":
    main()
