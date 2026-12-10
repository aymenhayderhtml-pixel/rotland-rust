"""Gadgets (V10 W6 C4): smoke grenade, hand flare, noise decoy, bear trap, C4 charge and detonator.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/gadgets.py
Outputs: assets/models/items/*.glb and assets/models/_previews/*.png.

Origin bottom-centre, metres, +Y forward. Each model is 100-1k triangles and has no collider:
the game draws them and the gadget rules decide what they do.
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
    "grey": "#7a7770",
    "yellow": "#b8943a",
    "green": "#4e5c3a",
    "orange": "#c46a2a",
}


def box(name, size, loc, color, rot=(0, 0, 0), bev=0.0):
    return kit.box(name, size, loc=loc, rot=rot, color=color, bev=bev)


def cyl(name, r, depth, loc, color, segs=8, r2=None, rot=(0, 0, 0)):
    return kit.cyl(name, r, depth, loc=loc, rot=rot, color=color, segs=segs, r2=r2)


def tube(name, p0, p1, r, color, segs=6):
    return kit.tube(name, p0, p1, r, color, segs=segs)


def finish(name, parts):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "items", name + ".glb")
    kit.export_glb(out, [obj])
    kit.render(os.path.join(kit.PREVIEW_DIR, name + ".png"), [obj], view=(1, -1, 0.6),
               size=700, lens=50, margin=0.9)
    flag = "ok" if 100 <= tris <= 1000 else "OUT OF BUDGET"
    print(f"GADGET {name}: {tris} tris ({flag}) -> {out}")
    return tris


def smoke_grenade():
    P = []
    # Fat canister body with two painted bands.
    P.append(cyl("body", 0.045, 0.16, (0, 0, 0.08), C["grey"], segs=12))
    P.append(cyl("band_a", 0.047, 0.025, (0, 0, 0.05), C["white"], segs=12))
    P.append(cyl("band_b", 0.047, 0.025, (0, 0, 0.12), C["yellow"], segs=12))
    P.append(cyl("shoulder", 0.045, 0.03, (0, 0, 0.175), C["steel_dark"], segs=12, r2=0.028))
    # Top cap, fuse head and spoon.
    P.append(cyl("cap", 0.028, 0.035, (0, 0, 0.2), C["steel"], segs=10))
    P.append(cyl("fuse", 0.012, 0.03, (0, 0, 0.225), C["brass"], segs=8))
    P.append(box("spoon", (0.018, 0.11, 0.012), (0.02, -0.035, 0.2), C["steel_light"]))
    P.append(box("hinge", (0.03, 0.02, 0.02), (0.02, 0.02, 0.205), C["steel_dark"]))
    # Pull ring.
    ring = [(0.05 + 0.018 * math.cos(a), -0.01, 0.21 + 0.018 * math.sin(a))
            for a in [i * 2 * PI / 8 for i in range(8)]]
    for i in range(8):
        P.append(tube("ring", ring[i], ring[(i + 1) % 8], 0.004, C["brass"], segs=4))
    # Bottom rim.
    P.append(cyl("base", 0.046, 0.012, (0, 0, 0.006), C["steel_dark"], segs=12))
    return P


def hand_flare():
    P = []
    # Red cardboard tube with a cap and a striker top.
    P.append(cyl("tube", 0.022, 0.26, (0, 0, 0.13), C["red_bright"], segs=10))
    P.append(cyl("label", 0.023, 0.08, (0, 0, 0.12), C["white"], segs=10))
    P.append(cyl("cap", 0.024, 0.04, (0, 0, 0.28), C["steel_dark"], segs=10))
    P.append(cyl("tip", 0.016, 0.025, (0, 0, 0.305), C["black"], segs=8))
    # Striker button on the side and a small stand-off spike.
    P.append(box("striker", (0.015, 0.02, 0.02), (0.02, 0, 0.29), C["steel_light"]))
    P.append(cyl("spike", 0.006, 0.05, (0, 0, 0.02), C["steel"], segs=6, r2=0.001))
    return P


def noise_decoy():
    P = []
    # Small speaker box with a grille, a battery hatch and an antenna.
    P.append(box("body", (0.12, 0.08, 0.1), (0, 0, 0.05), C["green"], bev=0.004))
    P.append(box("grille", (0.08, 0.01, 0.06), (0, -0.042, 0.055), C["black"]))
    for i in range(4):
        P.append(box("slot", (0.07, 0.006, 0.006), (0, -0.047, 0.035 + i * 0.014), C["steel_dark"]))
    P.append(box("hatch", (0.07, 0.05, 0.008), (0, 0.0, 0.104), C["steel_dark"]))
    P.append(box("latch", (0.015, 0.012, 0.012), (0.045, -0.02, 0.105), C["steel_light"]))
    P.append(tube("antenna", (-0.04, 0.03, 0.1), (-0.06, 0.05, 0.26), 0.005, C["steel_light"], segs=4))
    P.append(cyl("light", 0.012, 0.012, (0.035, -0.03, 0.108), C["red_bright"], segs=6))
    # Carry strap and a toggle switch.
    P.append(tube("strap", (-0.06, 0.04, 0.07), (-0.09, 0.0, 0.02), 0.004, C["black"], segs=3))
    P.append(tube("strap2", (-0.09, 0.0, 0.02), (-0.06, -0.04, 0.07), 0.004, C["black"], segs=3))
    P.append(box("switch", (0.02, 0.012, 0.008), (0.03, -0.045, 0.09), C["white"]))
    return P


def bear_trap():
    P = []
    # Base ring and the trigger plate.
    P.append(cyl("base", 0.3, 0.02, (0, 0, 0.01), C["rust_dark"], segs=14))
    P.append(cyl("plate", 0.13, 0.015, (0, 0, 0.03), C["steel"], segs=10))
    P.append(cyl("plate_hub", 0.03, 0.02, (0, 0, 0.045), C["steel_light"], segs=8))
    # Two spring coils on the sides.
    for s in (-1, 1):
        P.append(cyl("spring", 0.035, 0.09, (s * 0.2, 0, 0.06), C["steel_dark"], segs=8,
                     rot=(0, PI / 2, 0)))
        P.append(cyl("spring_cap", 0.04, 0.02, (s * 0.25, 0, 0.06), C["steel"], segs=8,
                     rot=(0, PI / 2, 0)))
    # Two jaws, open in a V, with teeth.
    for s in (-1, 1):
        a = s * 0.5
        P.append(box("jaw", (0.5, 0.05, 0.03), (0, 0, 0.1), C["steel"], rot=(0, s * 0.35, 0)))
        for i in range(6):
            x = -0.2 + i * 0.08
            P.append(cyl("tooth", 0.012, 0.045, (x, 0, 0.125 + s * 0.02), C["steel_light"],
                         segs=4, r2=0.001, rot=(PI / 2, 0, 0)))
        P.append(box("jaw_bar", (0.05, 0.12, 0.03), (s * 0.24, 0, 0.1), C["rust"]))
    # Chain and a stake.
    for i in range(5):
        P.append(tube("chain", (0.3 + i * 0.05, 0.0, 0.02), (0.33 + i * 0.05, 0.02, 0.0), 0.008,
                      C["steel_dark"], segs=4))
    P.append(cyl("stake", 0.02, 0.12, (0.56, 0.01, 0.06), C["rust"], segs=6, r2=0.002))
    return P


def c4_charge():
    P = []
    # The explosive block with tape bands.
    P.append(box("block", (0.24, 0.14, 0.08), (0, 0, 0.04), C["green"], bev=0.008))
    P.append(box("tape_a", (0.03, 0.15, 0.085), (-0.06, 0, 0.04), C["black"]))
    P.append(box("tape_b", (0.03, 0.15, 0.085), (0.06, 0, 0.04), C["black"]))
    # Timer display and a keypad on top.
    P.append(box("timer", (0.09, 0.06, 0.03), (0.05, 0.02, 0.095), C["steel_dark"]))
    P.append(box("screen", (0.06, 0.035, 0.005), (0.05, 0.02, 0.112), C["red_bright"]))
    for i in range(3):
        P.append(box("key", (0.012, 0.012, 0.008), (-0.07 + i * 0.018, -0.04, 0.088), C["steel_light"]))
    # Wires from the block to three blasting caps.
    wire_pts = [(-0.09, -0.05, 0.08), (-0.14, -0.09, 0.05), (-0.1, -0.13, 0.02)]
    for i in range(len(wire_pts) - 1):
        P.append(tube("wire_red", wire_pts[i], wire_pts[i + 1], 0.006, C["red"], segs=4))
    wire_pts = [(0.0, -0.06, 0.08), (0.04, -0.11, 0.04), (0.09, -0.12, 0.02)]
    for i in range(len(wire_pts) - 1):
        P.append(tube("wire_black", wire_pts[i], wire_pts[i + 1], 0.006, C["black"], segs=4))
    for i, x in enumerate((-0.12, 0.0, 0.1)):
        P.append(cyl("cap", 0.014, 0.05, (x, -0.13, 0.025), C["brass"], segs=6))
    # Antenna and a small light.
    P.append(tube("antenna", (0.1, 0.05, 0.09), (0.13, 0.08, 0.2), 0.004, C["steel_light"], segs=4))
    P.append(cyl("led", 0.008, 0.008, (-0.09, 0.04, 0.088), C["red_bright"], segs=6))
    return P


def detonator():
    P = []
    # Handheld box with a plunger.
    P.append(box("body", (0.1, 0.08, 0.12), (0, 0, 0.06), C["red"], bev=0.006))
    P.append(box("grip", (0.09, 0.05, 0.06), (0, 0.02, 0.03), C["black"]))
    P.append(cyl("shaft", 0.012, 0.08, (0, 0, 0.16), C["steel"], segs=8))
    P.append(cyl("plunger", 0.04, 0.025, (0, 0, 0.205), C["steel_light"], segs=10))
    P.append(cyl("plunger_cap", 0.045, 0.012, (0, 0, 0.222), C["rust"], segs=10))
    # Crank handle on the side and the binding posts.
    P.append(cyl("crank_hub", 0.018, 0.02, (0.055, 0.0, 0.06), C["brass"], segs=8,
                 rot=(0, PI / 2, 0)))
    P.append(box("crank_arm", (0.012, 0.02, 0.07), (0.065, -0.02, 0.08), C["steel_light"]))
    P.append(cyl("crank_knob", 0.012, 0.025, (0.065, -0.03, 0.115), C["black"], segs=6))
    for s in (-1, 1):
        P.append(cyl("post", 0.01, 0.025, (s * 0.03, -0.035, 0.13), C["brass"], segs=6))
        P.append(tube("lead", (s * 0.03, -0.04, 0.13), (s * 0.05, -0.09, 0.02), 0.004,
                      C["black"], segs=3))
    # A small red safety light and a label plate.
    P.append(cyl("light", 0.01, 0.01, (-0.03, -0.041, 0.09), C["red_bright"], segs=6,
                 rot=(PI / 2, 0, 0)))
    P.append(box("label", (0.05, 0.005, 0.03), (0.01, -0.042, 0.05), C["white"]))
    return P


def main():
    for name, build in (
        ("smoke_grenade", smoke_grenade),
        ("hand_flare", hand_flare),
        ("noise_decoy", noise_decoy),
        ("bear_trap", bear_trap),
        ("c4_charge", c4_charge),
        ("detonator", detonator),
    ):
        kit.reset()
        finish(name, build())


if __name__ == "__main__":
    main()
