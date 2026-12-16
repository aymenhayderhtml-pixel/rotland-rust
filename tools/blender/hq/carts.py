"""Carts (V10 W5 V4): the wooden hand cart and the car trailer.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/carts.py
Outputs: assets/models/vehicles/hand_cart.glb and assets/models/vehicles/car_trailer.glb
(plus previews in assets/models/_previews/).

Origin bottom-centre, forward is +Y in Blender (-> -Z in the game, the car contract; the
handles and the trailer tongue point that way), 1-4k triangles each. The game has no cart
collider yet: the carts are drawn props.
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
    "wood": "#8a6438",
    "wood_light": "#a87f4a",
    "wood_dark": "#5e4326",
    "metal": "#6a6e72",
    "metal_dark": "#3c4044",
    "metal_light": "#9a9ea2",
    "tyre": "#26282a",
    "rust": "#7a4428",
    "red": "#8a3b2e",
    "amber": "#b8943a",
    "rope": "#b8a678",
}


def box(name, size, loc, color, rot=(0, 0, 0)):
    return kit.box(name, size, loc=loc, rot=rot, color=color, tone=0.06)


def wheel(x, y, z, r, width, color=C["tyre"]):
    """A wheel with its axle along X, a metal hub and wooden spokes."""
    parts = [
        kit.cyl_x("tyre", r, width, (x, y, z), color, segs=24),
        kit.cyl_x("hub", r * 0.24, width + 0.04, (x, y, z), C["metal"], segs=12),
    ]
    for k in range(8):
        a = k * PI / 4
        parts.append(box("spoke", (0.03, r * 1.7, 0.03), (x, y, z), C["wood_light"], rot=(a, 0, 0)))
    return parts


def build_hand_cart():
    P = []
    # Two big wheels on a steel axle.
    for sx in (-1, 1):
        P.extend(wheel(sx * 0.62, 0.12, 0.38, 0.38, 0.1))
    P.append(kit.tube("axle", (-0.68, 0.12, 0.38), (0.68, 0.12, 0.38), 0.04, C["metal_dark"], segs=8))

    # Bed frame: two long rails and the floor slats.
    for sx in (-1, 1):
        P.append(box("rail", (0.1, 1.35, 0.1), (sx * 0.44, 0.0, 0.44), C["wood_dark"]))
    for i in range(6):
        y = -0.52 + i * 0.21
        P.append(box("floor", (0.96, 0.16, 0.05), (0.0, y, 0.5), C["wood"]))

    # Side and end boards with a gap between planks.
    for sx in (-1, 1):
        for z in (0.62, 0.76):
            P.append(box("side", (0.05, 1.28, 0.13), (sx * 0.49, 0.0, z), C["wood_light"]))
    for sy in (-1, 1):
        for z in (0.62, 0.76):
            P.append(box("end", (0.96, 0.05, 0.13), (0.0, sy * 0.63, z), C["wood_light"]))
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(box("post", (0.07, 0.07, 0.42), (sx * 0.49, sy * 0.63, 0.66), C["wood_dark"]))

    # Two pulling shafts rising to grips at the puller's hand height (Issue 014: the hands must
    # reach them with the arms down; grip centre (+-0.28, -1.45, 0.90) = data/carts.json handGrip*).
    for sx in (-1, 1):
        P.append(kit.tube("shaft", (sx * 0.42, -0.55, 0.5), (sx * 0.28, -1.35, 0.90), 0.035, C["wood_dark"], segs=8))
        P.append(kit.tube("grip", (sx * 0.28, -1.35, 0.90), (sx * 0.28, -1.55, 0.90), 0.045, C["metal_dark"], segs=8))
        P.append(kit.tube("brace", (sx * 0.47, -0.6, 0.8), (sx * 0.38, -0.8, 0.64), 0.02, C["metal"], segs=6))
    P.append(kit.tube("crossbar", (-0.35, -0.95, 0.70), (0.35, -0.95, 0.70), 0.025, C["metal"], segs=8))

    # Back legs and a small toolbox on the bed.
    for sx in (-1, 1):
        P.append(kit.tube("leg", (sx * 0.36, 0.52, 0.42), (sx * 0.36, 0.58, 0.0), 0.03, C["wood_dark"], segs=6))
    P.append(box("toolbox", (0.3, 0.22, 0.18), (0.0, 0.4, 0.6), C["metal_dark"]))
    P.append(box("toolbox_lid", (0.32, 0.24, 0.03), (0.0, 0.4, 0.7), C["metal"]))
    P.append(box("latch", (0.06, 0.03, 0.06), (0.0, 0.29, 0.62), C["amber"]))

    # A coil of rope hanging off the side.
    P.append(kit.pipe("rope", [(0.52, -0.2, 0.66), (0.56, -0.1, 0.55), (0.52, 0.0, 0.66), (0.56, 0.1, 0.55)],
                      0.012, C["rope"], segs=6))
    # A lantern hooked on the left post and four corner bolts.
    P.append(box("lantern", (0.1, 0.1, 0.16), (-0.55, -0.63, 0.9), C["amber"]))
    P.append(box("lantern_top", (0.12, 0.12, 0.03), (-0.55, -0.63, 0.99), C["metal_dark"]))
    P.append(kit.tube("lantern_hook", (-0.55, -0.63, 0.99), (-0.5, -0.63, 1.06), 0.012, C["metal"], segs=5))
    for sx in (-1, 1):
        for sy in (-1, 1):
            P.append(box("bolt", (0.06, 0.06, 0.06), (sx * 0.49, sy * 0.63, 0.86), C["metal"]))
    return P


def build_car_trailer():
    P = []
    # Deck and frame.
    P.append(box("deck", (1.8, 3.0, 0.1), (0, 0, 0.6), C["wood"]))
    for i in range(7):
        y = -1.35 + i * 0.45
        P.append(box("plank", (1.74, 0.4, 0.03), (0, y, 0.66), C["wood_light"]))
    for sx in (-1, 1):
        P.append(box("frame", (0.12, 3.35, 0.14), (sx * 0.62, 0, 0.52), C["metal_dark"]))
    P.append(box("crossmember", (1.9, 0.12, 0.12), (0, 0.2, 0.52), C["metal_dark"]))

    # Side walls and end gates.
    for sx in (-1, 1):
        P.append(box("side_low", (0.06, 3.0, 0.3), (sx * 0.9, 0, 0.8), C["metal"]))
        P.append(box("side_top", (0.05, 3.0, 0.08), (sx * 0.9, 0, 0.99), C["metal_light"]))
        for y in (-1.2, -0.4, 0.4, 1.2):
            P.append(box("sidepost", (0.09, 0.09, 0.42), (sx * 0.9, y, 0.82), C["metal_dark"]))
    P.append(box("gate_front", (1.8, 0.06, 0.3), (0, -1.5, 0.8), C["metal"]))
    P.append(box("gate_back", (1.8, 0.06, 0.3), (0, 1.5, 0.8), C["metal"]))
    P.append(box("gate_back_top", (1.8, 0.05, 0.08), (0, 1.5, 0.99), C["metal_light"]))
    for sx in (-1, 1):
        P.append(box("hinge", (0.12, 0.04, 0.08), (sx * 0.7, 1.53, 0.72), C["metal_dark"]))
    P.append(box("latch", (0.1, 0.05, 0.12), (0, 1.54, 0.86), C["amber"]))

    # Wheels and fenders.
    for sx in (-1, 1):
        P.extend(wheel(sx * 0.98, 0.25, 0.35, 0.35, 0.12))
        P.append(box("fender", (0.26, 0.95, 0.06), (sx * 0.98, 0.25, 0.78), C["metal"]))
        P.append(box("fender_side", (0.04, 0.95, 0.18), (sx * 1.1, 0.25, 0.7), C["metal_dark"]))
    P.append(kit.tube("axle", (-1.05, 0.25, 0.35), (1.05, 0.25, 0.35), 0.045, C["metal_dark"], segs=8))
    for sx in (-1, 1):
        P.append(kit.tube("leaf", (sx * 0.7, 0.25, 0.5), (sx * 0.95, 0.25, 0.4), 0.03, C["rust"], segs=6))

    # Tongue and coupler at the front (-Y).
    P.append(kit.tube("tongue_a", (-0.6, -1.5, 0.5), (0.0, -2.35, 0.45), 0.05, C["metal_dark"], segs=8))
    P.append(kit.tube("tongue_b", (0.6, -1.5, 0.5), (0.0, -2.35, 0.45), 0.05, C["metal_dark"], segs=8))
    P.append(box("coupler", (0.16, 0.3, 0.14), (0, -2.5, 0.45), C["metal"]))
    P.append(kit.tube("coupler_pin", (0, -2.62, 0.38), (0, -2.62, 0.55), 0.025, C["metal_light"], segs=6))
    P.append(kit.cyl("jack", 0.04, 0.35, loc=(0, -2.1, 0.28), color=C["metal_light"], segs=8))
    P.append(box("jack_foot", (0.16, 0.16, 0.05), (0, -2.1, 0.1), C["metal_dark"]))
    for sx in (-1, 1):
        P.append(kit.tube("chain", (sx * 0.5, -1.55, 0.52), (sx * 0.08, -2.3, 0.48), 0.015, C["rust"], segs=5))
    # Spare wheel flat on the tongue.
    P.extend(wheel(0.0, -1.8, 0.72, 0.3, 0.09, C["tyre"]))
    # Lights: red at the back, amber at the front corners.
    for sx in (-1, 1):
        P.append(box("tail_light", (0.14, 0.05, 0.12), (sx * 0.75, 1.54, 0.68), C["red"]))
        P.append(box("marker", (0.08, 0.05, 0.06), (sx * 0.86, -1.51, 0.92), C["amber"]))
    P.append(box("plate", (0.32, 0.03, 0.16), (0, 1.56, 0.6), C["metal_light"]))
    # Ramp stored on the deck.
    P.append(box("ramp", (1.0, 0.5, 0.04), (0.2, 0.8, 0.72), C["rust"], rot=(0.06, 0, 0.1)))
    return P


def make(name, build):
    kit.reset()
    P = build()
    obj = kit.join(P, name)
    # The parts are laid out with -Y as the front; the game's car contract is +Y front.
    kit.place(obj, rot=(0, 0, PI))
    kit.apply_transform(obj)
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "vehicles", f"{name}.glb")
    kit.export_glb(out, [obj])
    kit.render(os.path.join(kit.PREVIEW_DIR, f"{name}.png"), [obj], view=(1, -1, 0.5),
               size=900, lens=50, margin=1.0)
    flag = "ok" if 1000 <= tris <= 4000 else "OUT OF BUDGET"
    print(f"{name.upper()}: {tris} tris ({flag}) -> {out}")
    return tris


def main():
    make("hand_cart", build_hand_cart)
    make("car_trailer", build_car_trailer)


if __name__ == "__main__":
    main()
