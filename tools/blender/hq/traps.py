"""Placeable traps (V10 W5 B3): spike strip, barbed wire, blade trap, tripwire flare and auto turret.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/traps.py
Outputs: assets/models/props/trap_*.glb and assets/models/_previews/trap_*.png.

Origin bottom-centre, metres, +Y forward. Each model is 200-3k triangles and has no collider:
traps never block a zombie (they hit the ones that cross them).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402

PI = math.pi

C = {
    "steel": "#6a6e72",
    "steel_dark": "#3c4044",
    "steel_light": "#9a9ea2",
    "rust": "#7a4428",
    "rust_dark": "#4e2c1a",
    "wood": "#8a6a3a",
    "wood_dark": "#5a4426",
    "brass": "#b8943a",
    "red": "#8a3b2e",
    "red_bright": "#b03a2e",
    "white": "#c9c6bc",
    "black": "#24262a",
    "concrete": "#7a7770",
    "yellow": "#b8943a",
}


def box(name, size, loc, color, rot=(0, 0, 0)):
    return kit.box(name, size, loc=loc, rot=rot, color=color, tone=0.06)


def cyl(name, r, depth, loc, color, segs=8, r2=None, rot=(0, 0, 0)):
    return kit.cyl(name, r, depth, loc=loc, rot=rot, color=color, segs=segs, r2=r2)


def tube(name, p0, p1, r, color, segs=6):
    return kit.tube(name, p0, p1, r, color, segs=segs)


def finish(name, parts):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "props", name + ".glb")
    kit.export_glb(out, [obj])
    kit.render(os.path.join(kit.PREVIEW_DIR, name + ".png"), [obj], view=(1, -1, 0.6),
               size=700, lens=50, margin=0.9)
    flag = "ok" if 200 <= tris <= 3000 else "OUT OF BUDGET"
    print(f"TRAP {name}: {tris} tris ({flag}) -> {out}")
    return tris


def spike_strip():
    P = []
    # Heavy base plate with a raised rim.
    P.append(box("base", (1.7, 0.36, 0.05), (0, 0, 0.025), C["steel_dark"]))
    P.append(box("rim_f", (1.7, 0.05, 0.07), (0, 0.155, 0.06), C["rust"]))
    P.append(box("rim_b", (1.7, 0.05, 0.07), (0, -0.155, 0.06), C["rust"]))
    P.append(box("rim_l", (0.05, 0.31, 0.07), (-0.825, 0, 0.06), C["rust"]))
    P.append(box("rim_r", (0.05, 0.31, 0.07), (0.825, 0, 0.06), C["rust"]))
    # Two rows of steel spikes on small sockets.
    for i in range(8):
        x = -0.7 + i * 0.2
        for y in (-0.09, 0.09):
            P.append(cyl("socket", 0.05, 0.04, (x, y, 0.07), C["steel"], segs=6))
            P.append(cyl("spike", 0.032, 0.22, (x, y, 0.19), C["steel_light"], segs=6, r2=0.002))
    # End handles and bolts.
    for x in (-0.82, 0.82):
        P.append(cyl("handle", 0.025, 0.3, (x, 0, 0.12), C["steel"], segs=6, rot=(PI / 2, 0, 0)))
    for i in range(4):
        P.append(cyl("bolt", 0.022, 0.02, (-0.75 + i * 0.5, 0.19, 0.025), C["steel_light"], segs=6))
    return P


def barbed_wire():
    P = []
    # Two leaning stakes.
    for s in (-1, 1):
        P.append(box("stake", (0.08, 0.08, 1.0), (s * 0.55, 0, 0.5), C["wood"], rot=(0, s * 0.08, 0)))
        P.append(box("stake_cap", (0.1, 0.1, 0.05), (s * 0.55, 0, 1.02), C["steel_dark"]))
        P.append(cyl("stake_bolt", 0.02, 0.14, (s * 0.55, 0.0, 0.8), C["steel_light"],
                     segs=6, rot=(PI / 2, 0, 0)))
    # Coiled wire between them (a helix of small straight tubes).
    n = 36
    turns = 3.0
    pts = []
    for i in range(n + 1):
        t = i / n
        x = -0.55 + t * 1.1
        a = t * turns * 2.0 * PI
        pts.append((x, 0.24 * math.cos(a), 0.55 + 0.24 * math.sin(a)))
    for i in range(n):
        P.append(tube("coil", pts[i], pts[i + 1], 0.01, C["steel_light"], segs=4))
    # Barbs: small crossed spikes on the coil.
    for i in range(6, n, 6):
        p = pts[i]
        for d in ((0.05, 0.0, 0.05), (0.0, 0.06, -0.04)):
            P.append(tube("barb", p, (p[0] + d[0], p[1] + d[1], p[2] + d[2]), 0.006,
                          C["steel"], segs=3))
    # A lower straight strand.
    P.append(tube("strand", (-0.55, 0.05, 0.28), (0.55, 0.05, 0.28), 0.008, C["steel_light"], segs=4))
    return P


def blade_trap():
    P = []
    # Square base with a trigger plate.
    P.append(box("base", (0.62, 0.62, 0.08), (0, 0, 0.04), C["rust_dark"]))
    P.append(box("plate", (0.4, 0.4, 0.03), (0, 0, 0.095), C["steel"]))
    P.append(box("hinge", (0.44, 0.06, 0.05), (0, -0.2, 0.1), C["steel_dark"]))
    # Corner posts and bolts.
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(box("post", (0.06, 0.06, 0.14), (sx * 0.27, sy * 0.27, 0.15), C["steel_dark"]))
            P.append(cyl("bolt", 0.018, 0.02, (sx * 0.27, sy * 0.27, 0.23), C["steel_light"], segs=6))
    # Hub, spring coil and four blades.
    P.append(cyl("hub", 0.09, 0.12, (0, 0, 0.2), C["steel"], segs=10))
    P.append(cyl("hub_cap", 0.05, 0.05, (0, 0, 0.28), C["steel_light"], segs=8))
    coil = [(0.1 * math.cos(i * 0.9), 0.1 * math.sin(i * 0.9), 0.16 + i * 0.012) for i in range(12)]
    for i in range(len(coil) - 1):
        P.append(tube("spring", coil[i], coil[i + 1], 0.008, C["steel_dark"], segs=4))
    for k in range(4):
        a = k * PI / 2 + PI / 4
        cx, cy = math.cos(a), math.sin(a)
        P.append(box("arm", (0.42, 0.05, 0.025), (cx * 0.2, cy * 0.2, 0.22), C["steel_light"],
                     rot=(0, 0, a)))
        # A tapered blade tip at the end of the arm.
        P.append(box("blade", (0.14, 0.03, 0.02), (cx * 0.43, cy * 0.43, 0.22), C["white"],
                     rot=(0, 0, a)))
        P.append(box("blade_edge", (0.06, 0.012, 0.022), (cx * 0.52, cy * 0.52, 0.22),
                     C["steel_dark"], rot=(0, 0, a)))
    return P


def tripwire_flare():
    P = []
    # Two stakes with a wire between them.
    for s in (-1, 1):
        P.append(box("stake", (0.06, 0.06, 0.42), (s * 0.62, 0, 0.21), C["wood_dark"]))
        P.append(box("stake_cap", (0.08, 0.08, 0.04), (s * 0.62, 0, 0.44), C["steel"]))
        P.append(cyl("eyelet", 0.015, 0.02, (s * 0.62, 0.04, 0.36), C["steel_light"],
                     segs=6, rot=(PI / 2, 0, 0)))
    wire_pts = [(-0.62, 0.04, 0.36), (-0.2, 0.04, 0.3), (0.2, 0.04, 0.3), (0.62, 0.04, 0.36)]
    for i in range(len(wire_pts) - 1):
        P.append(tube("wire", wire_pts[i], wire_pts[i + 1], 0.006, C["steel_light"], segs=3))
    # The flare canister in the middle, with a cap, a lever and a label band.
    P.append(cyl("can", 0.055, 0.2, (0, 0.08, 0.2), C["red_bright"], segs=10))
    P.append(cyl("can_band", 0.057, 0.04, (0, 0.08, 0.2), C["white"], segs=10))
    P.append(cyl("can_cap", 0.04, 0.05, (0, 0.08, 0.32), C["steel"], segs=8))
    P.append(box("lever", (0.03, 0.09, 0.02), (0.05, 0.1, 0.32), C["steel_light"]))
    P.append(tube("fuse", (0.0, 0.08, 0.34), (0.0, 0.04, 0.37), 0.008, C["black"], segs=4))
    P.append(box("ground_plate", (0.3, 0.2, 0.02), (0, 0.0, 0.01), C["steel_dark"]))
    return P


def auto_turret():
    P = []
    # Tripod.
    for k in range(3):
        a = k * 2.0 * PI / 3.0
        foot = (0.42 * math.cos(a), 0.42 * math.sin(a), 0.02)
        P.append(tube("leg", (0, 0, 0.82), foot, 0.03, C["steel_dark"], segs=5))
        P.append(box("foot", (0.1, 0.1, 0.04), (foot[0], foot[1], 0.02), C["steel"]))
    P.append(cyl("swivel", 0.1, 0.1, (0, 0, 0.86), C["steel"], segs=10))
    P.append(cyl("swivel_cap", 0.13, 0.05, (0, 0, 0.93), C["steel_light"], segs=10))
    # Head and gun.
    P.append(box("head", (0.26, 0.22, 0.16), (0, 0, 1.02), C["steel_dark"]))
    P.append(box("head_plate", (0.28, 0.02, 0.14), (0, -0.12, 1.02), C["steel"]))
    P.append(tube("barrel", (0, 0.1, 1.03), (0, 0.52, 1.03), 0.024, C["black"], segs=8))
    P.append(cyl("muzzle", 0.035, 0.08, (0, 0.55, 1.03), C["steel_dark"], segs=8,
                 rot=(PI / 2, 0, 0)))
    P.append(box("receiver", (0.12, 0.16, 0.1), (0, 0.06, 1.08), C["steel"]))
    # Ammo box on the side with a brass round on top.
    P.append(box("ammo_box", (0.14, 0.18, 0.14), (0.18, 0.0, 1.0), C["rust"]))
    P.append(box("ammo_lid", (0.15, 0.19, 0.03), (0.18, 0.0, 1.08), C["steel_dark"]))
    P.append(cyl("round", 0.015, 0.09, (0.18, 0.06, 1.11), C["brass"], segs=6, r2=0.008))
    P.append(tube("ammo_feed", (0.14, 0.02, 1.06), (0.05, 0.06, 1.08), 0.012, C["brass"], segs=4))
    # Small antenna and a red sight light.
    P.append(tube("antenna", (-0.1, -0.08, 1.08), (-0.16, -0.12, 1.35), 0.006, C["steel_light"], segs=4))
    P.append(cyl("antenna_tip", 0.015, 0.03, (-0.16, -0.12, 1.36), C["red"], segs=6))
    P.append(box("sight", (0.04, 0.05, 0.05), (0, 0.12, 1.13), C["steel_light"]))
    P.append(cyl("sight_glass", 0.015, 0.01, (0, 0.15, 1.13), C["red_bright"], segs=8,
                 rot=(PI / 2, 0, 0)))
    return P


def main():
    for name, build in (
        ("trap_spike_strip", spike_strip),
        ("trap_barbed_wire", barbed_wire),
        ("trap_blade", blade_trap),
        ("trap_tripwire_flare", tripwire_flare),
        ("trap_auto_turret", auto_turret),
    ):
        kit.reset()
        finish(name, build())


if __name__ == "__main__":
    main()
