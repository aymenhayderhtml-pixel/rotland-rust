"""Rotland rail handcar (V5): a two-person pump car that rides the rail loop.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/handcar.py
Output: assets/models/vehicles/handcar.glb
Front is +Y, origin at the bottom centre = the track bed (rail top at z 0.35, as train_track.glb).
Wheels sit on the rails (x +-0.72). Budget 1-3k tris.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "vehicles")
PI = math.pi
RAIL_TOP, GAUGE, WHEEL_R, DECK = 0.35, 0.72, 0.30, 0.95

C = {
    "frame": "#3b3634", "frame_dark": "#262221", "deck": "#6b5a44", "deck_dark": "#4d3f2f",
    "steel": "#55504c", "chrome": "#9c9a94", "rust": "#7a4428", "wheel": "#1f1d1c",
    "seat": "#2e3a3f", "pump": "#a03b2b",
}


def build():
    parts = []
    # Frame rails under the deck, one per side, running fore-aft.
    for x in (-0.55, 0.55):
        parts.append(kit.box("frame_rail", (0.10, 2.3, 0.12), loc=(x, 0, DECK - 0.22), color=C["frame"], bev=0.02))
    # Deck plank.
    parts.append(kit.box("deck", (1.35, 2.1, 0.08), loc=(0, 0, DECK), color=C["deck"], bev=0.02))
    for i in range(-3, 4):
        parts.append(kit.box("plank_gap", (1.36, 0.03, 0.09), loc=(0, i * 0.28, DECK + 0.005), color=C["deck_dark"]))
    # Cross beams.
    for y in (-0.85, 0.85):
        parts.append(kit.box("beam", (1.3, 0.10, 0.10), loc=(0, y, DECK - 0.22), color=C["steel"]))
    # Four wheels on the rails: axles across the gauge, wheel discs at each rail.
    for y in (-0.80, 0.80):
        parts.append(kit.cyl("axle", 0.035, GAUGE * 2 + 0.1, loc=(0, y, RAIL_TOP + WHEEL_R), rot=(0, PI / 2, 0),
                             color=C["steel"], segs=8))
        for x in (-GAUGE, GAUGE):
            parts.append(kit.cyl("wheel", WHEEL_R, 0.07, loc=(x, y, RAIL_TOP + WHEEL_R), rot=(0, PI / 2, 0),
                                 color=C["wheel"], segs=12))
    # Pump lever, pivot post and the handle bar the two riders push.
    parts.append(kit.box("pivot_post", (0.12, 0.12, 0.7), loc=(0, -0.25, DECK + 0.35), color=C["frame_dark"]))
    parts.append(kit.tube("pump_arm", (-0.75, -0.25, DECK + 0.95), (0.75, -0.25, DECK + 0.95), 0.03, C["chrome"],
                          segs=6))
    for x in (-0.75, 0.75):
        parts.append(kit.tube("pump_drop", (x, -0.25, DECK + 0.95), (x, -0.25, DECK + 0.6), 0.03, C["chrome"], segs=6))
    parts.append(kit.box("pump_grip", (0.25, 0.08, 0.08), loc=(-0.75, -0.25, DECK + 0.98), color=C["pump"]))
    parts.append(kit.box("pump_grip", (0.25, 0.08, 0.08), loc=(0.75, -0.25, DECK + 0.98), color=C["pump"]))
    # Seat bench at the back, and a small rust lamp at the front.
    parts.append(kit.box("seat", (0.9, 0.35, 0.14), loc=(0, 0.6, DECK + 0.2), color=C["seat"], bev=0.03))
    parts.append(kit.box("seat_back", (0.9, 0.08, 0.35), loc=(0, 0.78, DECK + 0.38), color=C["seat"], bev=0.03))
    parts.append(kit.cyl("lamp", 0.07, 0.08, loc=(0, 1.1, DECK + 0.1), rot=(PI / 2, 0, 0), color=C["rust"], segs=8))
    # Cargo crate lashed to the back (the cargo upgrade adds storage on the train, not here).
    parts.append(kit.box("spare_can", (0.25, 0.25, 0.3), loc=(0.35, 0.8, DECK + 0.2), color=C["rust"], bev=0.02))
    return parts


def main():
    kit.reset()
    os.makedirs(OUT, exist_ok=True)
    obj = kit.join(build(), "handcar")
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, "handcar.glb"), [obj])
    print(f"HQ HANDCAR {tris} tris")


if __name__ == "__main__":
    main()
