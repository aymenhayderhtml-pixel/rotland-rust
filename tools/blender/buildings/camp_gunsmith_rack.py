"""camp_gunsmith_rack: wall rack with four rifles on hooks, a shelf of ammo boxes and a solid frame.

Footprint 1.8 m (x) by 0.8 m (y). Front (+Y) faces the room. The two uprights of the frame are solid (collider).
The back board, hooks, rifles, shelf and boxes are visual only.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_gunsmith_rack", "buildings", 1200
RIFLE_Z = (1.62, 1.30, 0.98, 0.66)
RIFLE_COLORS = ("bark_light", "wood_crate", "bark_dark", "bark_light")


def _rifle(k, z, wood, y=-0.22):
    """One rifle lying across the rack: stock, receiver, barrel, magazine and a sling loop."""
    k.box((-0.78, y - 0.05, z - 0.05), (-0.16, y + 0.05, z + 0.07), wood)  # stock
    k.box((-0.16, y - 0.04, z - 0.01), (0.10, y + 0.04, z + 0.06), "gun_black")  # receiver
    k.box((0.10, y - 0.02, z + 0.00), (0.74, y + 0.02, z + 0.03), "gun_black")  # barrel
    k.box((-0.02, y - 0.03, z - 0.10), (0.06, y + 0.03, z - 0.01), "metal")  # magazine
    k.box((0.66, y - 0.03, z + 0.03), (0.76, y + 0.03, z + 0.06), "rust")  # muzzle brake
    k.box((-0.40, y - 0.03, z + 0.07), (-0.33, y + 0.03, z + 0.16), "gun_black")  # sling loop
    k.box((-0.68, y - 0.04, z + 0.06), (-0.60, y + 0.04, z + 0.12), "metal")  # sling buckle


def build(model):
    k = kit.Kit(model)

    # Solid frame: two uprights (collider) and a top rail
    for x in (-0.90, 0.82):
        k.solid((x, -0.40, 0.0), (x + 0.08, -0.30, 1.90), "bark_dark", base="rack_post")
    k.box((-0.90, -0.42, 1.86), (0.90, -0.28, 1.92), "bark_dark")

    # Back board of planks, with cross battens
    for i, x in enumerate((-0.82, -0.46, -0.10, 0.26)):
        color = "bark_light" if i % 2 == 0 else "wood_crate"
        k.box((x, -0.34, 0.05), (x + 0.34, -0.30, 1.86), color)
    k.box((-0.88, -0.36, 1.45), (0.88, -0.30, 1.50), "bark_dark")
    k.box((-0.88, -0.36, 0.30), (0.88, -0.30, 0.35), "bark_dark")

    # Hooks and rifles
    for z, wood in zip(RIFLE_Z, RIFLE_COLORS):
        for hx in (-0.55, 0.45):
            k.box((hx - 0.03, -0.30, z - 0.02), (hx + 0.03, -0.20, z + 0.04), "metal")
            k.box((hx - 0.03, -0.20, z - 0.04), (hx + 0.03, -0.17, z + 0.02), "metal")
        _rifle(k, z, wood)

    # Shelf at the bottom with ammo boxes and a tin of primers
    k.box((-0.90, -0.42, 0.60), (0.90, -0.10, 0.66), "wood_crate")
    k.box((-0.90, -0.42, 0.56), (-0.84, -0.10, 0.60), "bark_dark")  # shelf brace
    k.box((0.84, -0.42, 0.56), (0.90, -0.10, 0.60), "bark_dark")
    k.box((-0.80, -0.30, 0.66), (-0.42, -0.12, 0.92), "wood_crate")  # ammo box
    k.box((-0.78, -0.28, 0.92), (-0.44, -0.14, 0.94), "bark_dark")  # lid
    k.box((-0.36, -0.30, 0.66), (0.02, -0.12, 0.84), "red_paint")  # ammo tin
    k.box((-0.34, -0.28, 0.84), (0.00, -0.14, 0.87), "rock_light")  # tin lid
    k.box((0.14, -0.32, 0.66), (0.44, -0.16, 0.78), "wood_crate")  # cartridge crate
    k.box((0.16, -0.30, 0.78), (0.42, -0.18, 0.80), "bark_dark")
    k.box((0.56, -0.36, 0.66), (0.74, -0.24, 0.72), "brass")  # brass casings in a tray
    k.box((0.52, -0.34, 0.72), (0.78, -0.22, 0.78), "metal")

    # Empties: none


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, view=kit.FRONT_VIEW) else 1


if __name__ == "__main__":
    sys.exit(main())
