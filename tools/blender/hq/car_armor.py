"""Car armor (V10 W6 V2): five bolt-on pieces fitted at the vehicle bay.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/car_armor.py
Outputs: assets/models/vehicles/armor_{bullbar,window_cages,roof_rack,extra_fuel_tank,plates}.glb
(plus previews in assets/models/_previews/).

Each piece is centred on its mount point (the `offset` in data/vehicle_armor.json). Blender +Y is
the car's front (-> -Z in the game). Each piece is 300-2k tris.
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
    "metal": "#6a6e72",
    "metal_dark": "#3c4044",
    "metal_light": "#9a9ea2",
    "steel_warn": "#8a7a3a",
    "glass_bar": "#2c2f33",
    "tank": "#a8382c",
    "tank_dark": "#6e2219",
    "plate": "#4b5258",
    "rivet": "#22262a",
}


def box(name, size, loc, color):
    return kit.box(name, size, loc=loc, color=color, tone=0.06)


def bar(name, p0, p1, r, color, segs=8):
    return kit.tube(name, p0, p1, r, color, segs=segs)


def rivets(points, color=C["rivet"]):
    return [box("rivet", (0.03, 0.03, 0.03), p, color) for p in points]


def build_bullbar():
    """A steel frame on the nose: two bars, push tubes back to the chassis, a centre guard."""
    P = []
    for z in (-0.05, 0.22):
        P.append(bar("bar", (-0.75, 0.18, z), (0.75, 0.18, z), 0.035, C["metal"], segs=10))
    for sx in (-1, 1):
        P.append(bar("upright", (sx * 0.72, 0.18, -0.25), (sx * 0.72, 0.18, 0.28), 0.035, C["metal"]))
        P.append(bar("push", (sx * 0.6, 0.18, -0.2), (sx * 0.6, -0.35, -0.2), 0.045, C["metal_dark"]))
        P.append(bar("brace", (sx * 0.72, 0.18, -0.05), (sx * 0.4, 0.18, 0.22), 0.025, C["metal"]))
    P.append(box("guard", (0.16, 0.12, 0.5), (0.0, 0.22, 0.08), C["steel_warn"]))
    P.append(box("plate_mid", (0.5, 0.05, 0.2), (0.0, 0.2, -0.22), C["metal_dark"]))
    P.extend(rivets([(sx * 0.72, 0.2, z) for sx in (-1, 1) for z in (-0.05, 0.22)]))
    return P


def build_window_cages():
    """Bars over the side glass and the rear glass: zombies cannot reach through."""
    P = []
    xs = (-0.84, 0.84)
    for sx in xs:
        for k in range(9):
            y = -0.7 + k * 0.175
            P.append(box("cage_bar", (0.035, 0.035, 0.62), (sx, y, 0.0), C["glass_bar"]))
        for z in (-0.3, 0.3):
            P.append(box("cage_rail", (0.04, 1.44, 0.04), (sx, 0.0, z), C["metal"]))
    # Rear glass cage: bars across the back.
    for k in range(7):
        x = -0.66 + k * 0.22
        P.append(box("rear_bar", (0.035, 0.035, 0.6), (x, -0.75, 0.0), C["glass_bar"]))
    P.append(box("rear_rail", (1.7, 0.04, 0.04), (0.0, -0.75, 0.3), C["metal"]))
    P.append(box("rear_rail_low", (1.7, 0.04, 0.04), (0.0, -0.75, -0.3), C["metal"]))
    P.extend(rivets([(sx, y, 0.3) for sx in xs for y in (-0.7, 0.0, 0.7)]))
    return P


def build_roof_rack():
    """A bolted roof basket: two long rails, cross bars and a low lip all round."""
    P = []
    for sx in (-1, 1):
        P.append(bar("rail", (sx * 0.7, -1.05, 0.05), (sx * 0.7, 1.05, 0.05), 0.035, C["metal"], segs=8))
        P.append(box("lip", (0.05, 2.1, 0.12), (sx * 0.72, 0.0, 0.1), C["metal_dark"]))
    for y in (-1.0, -0.5, 0.0, 0.5, 1.0):
        P.append(bar("cross", (-0.7, y, 0.05), (0.7, y, 0.05), 0.03, C["metal"], segs=8))
    P.append(box("front_lip", (1.5, 0.05, 0.12), (0.0, 1.05, 0.1), C["metal_dark"]))
    P.append(box("back_lip", (1.5, 0.05, 0.12), (0.0, -1.05, 0.1), C["metal_dark"]))
    # Strap posts that hold the basket to the roof.
    for sx in (-1, 1):
        for y in (-0.6, 0.6):
            P.append(bar("post", (sx * 0.7, y, -0.12), (sx * 0.7, y, 0.05), 0.03, C["metal_dark"], segs=6))
    P.extend(rivets([(sx * 0.7, y, 0.05) for sx in (-1, 1) for y in (-1.0, 0.0, 1.0)]))
    return P


def build_extra_fuel_tank():
    """A spare can on a bracket under the tail, with a filler cap and straps."""
    P = [kit.cyl_x("tank", 0.2, 0.7, (0.0, 0.0, 0.0), C["tank"], segs=32)]
    for end in (-0.36, 0.36):
        P.append(kit.cyl_x("tank_cap", 0.22, 0.05, (end, 0.0, 0.0), C["tank_dark"], segs=32))
    for x in (-0.22, 0.22):
        P.append(box("strap", (0.05, 0.46, 0.5), (x, 0.0, 0.0), C["metal_dark"]))
    P.append(box("bracket", (0.8, 0.5, 0.05), (0.0, 0.0, -0.26), C["metal"]))
    P.append(bar("filler", (0.0, 0.0, 0.2), (0.0, 0.0, 0.36), 0.03, C["metal_light"], segs=6))
    return P


def build_plates():
    """Welded steel over the side panels and the bonnet, with rivet rows."""
    P = []
    for sx in (-1, 1):
        P.append(box("side_plate", (0.05, 3.3, 0.9), (sx * 0.95, 0.0, 0.0), C["plate"]))
        P.append(box("sill_plate", (0.08, 3.3, 0.14), (sx * 0.95, 0.0, -0.5), C["metal_dark"]))
        P.extend(rivets([(sx * 0.98, y, z) for y in (-1.4, -0.7, 0.0, 0.7, 1.4) for z in (-0.3, 0.3)]))
    P.append(box("bonnet_plate", (1.8, 1.1, 0.05), (0.0, 1.05, 0.5), C["plate"]))
    P.append(box("boot_plate", (1.8, 0.8, 0.05), (0.0, -1.3, 0.5), C["plate"]))
    P.append(box("roof_plate", (1.8, 2.1, 0.04), (0.0, -0.1, 0.92), C["plate"]))
    return P


PIECES = [
    ("armor_bullbar", build_bullbar),
    ("armor_window_cages", build_window_cages),
    ("armor_roof_rack", build_roof_rack),
    ("armor_extra_fuel_tank", build_extra_fuel_tank),
    ("armor_plates", build_plates),
]


def make(name, build):
    kit.reset()
    P = build()
    obj = kit.join(P, name)
    kit.apply_transform(obj)
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "vehicles", f"{name}.glb")
    kit.export_glb(out, [obj])
    kit.render(os.path.join(kit.PREVIEW_DIR, f"{name}.png"), [obj], view=(1, -1, 0.5),
               size=900, lens=50, margin=1.0)
    flag = "ok" if 300 <= tris <= 2000 else "OUT OF BUDGET"
    print(f"{name.upper()}: {tris} tris ({flag}) -> {out}")
    return tris


def main():
    for name, build in PIECES:
        make(name, build)


if __name__ == "__main__":
    main()
