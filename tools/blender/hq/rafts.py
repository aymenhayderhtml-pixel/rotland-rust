"""Rotland rafts (V6): a slow cargo raft, a fast small skiff, and a shore dock.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/rafts.py
Outputs: assets/models/vehicles/cargo_raft.glb, skiff.glb, dock.glb
Front is +Y, origin at the water line (z 0) for the two boats. The dock origin is at the deck top.
Budget 500-3k tris each.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "vehicles")
PI = math.pi
DECK = 0.35  # deck top above the water line (boats)

C = {
    "log": "#5a4330", "log_dark": "#3f2e20", "plank": "#7d6447", "plank_dark": "#5a4530",
    "crate": "#8a6a3c", "rope": "#b9a77a", "steel": "#55504c", "hull": "#2f5f6e",
    "hull_dark": "#213f49", "seat": "#3b3634", "motor": "#1f1d1c", "post": "#4a3b2c",
}


def cargo_raft_parts():
    parts = []
    # Three log pontoons under the deck, running fore-aft, half sunk.
    for x in (-1.0, 0.0, 1.0):
        parts.append(kit.cyl("log", 0.22, 4.4, loc=(x, 0, -0.05), rot=(PI / 2, 0, 0), color=C["log"], segs=8))
    # Deck planks as slabs with dark seams between them.
    parts.append(kit.box("deck", (3.0, 4.4, 0.10), loc=(0, 0, DECK), color=C["plank"], bev=0.02))
    for i in range(-6, 7):
        parts.append(kit.box("seam", (3.02, 0.03, 0.11), loc=(0, i * 0.32, DECK + 0.005), color=C["plank_dark"]))
    # Cross beams under the deck.
    for y in (-1.6, 0.0, 1.6):
        parts.append(kit.box("beam", (2.6, 0.12, 0.12), loc=(0, y, DECK - 0.12), color=C["post"]))
    # Low rails around the edge with corner posts.
    for x in (-1.45, 1.45):
        parts.append(kit.box("rail", (0.06, 4.2, 0.06), loc=(x, 0, DECK + 0.35), color=C["post"]))
    for y in (-2.15, 2.15):
        parts.append(kit.box("rail", (2.9, 0.06, 0.06), loc=(0, y, DECK + 0.35), color=C["post"]))
    for x in (-1.45, 1.45):
        for y in (-2.15, 2.15):
            parts.append(kit.cyl("post", 0.05, 0.7, loc=(x, y, DECK + 0.35), color=C["post"], segs=6))
    # Big storage: two crates and a tarp-wrapped stack on the deck.
    parts.append(kit.box("crate", (1.0, 1.0, 0.8), loc=(-0.5, -1.0, DECK + 0.45), color=C["crate"], bev=0.04))
    parts.append(kit.box("crate", (1.0, 1.0, 0.8), loc=(0.5, -1.0, DECK + 0.45), color=C["crate"], bev=0.04))
    parts.append(kit.box("crate", (1.0, 1.0, 0.6), loc=(-0.5, 0.2, DECK + 0.35), color=C["crate"], bev=0.04))
    parts.append(kit.box("tarp", (1.1, 1.1, 0.25), loc=(0.5, 0.2, DECK + 0.42), color=C["rope"], bev=0.03))
    # Steering pole at the stern.
    parts.append(kit.tube("pole", (0, 2.0, DECK), (0, 2.0, DECK + 1.1), 0.04, C["steel"], segs=6))
    return parts


def skiff_parts():
    parts = []
    # Hull: a flat-bottom box with a pointed bow made of a tapered prism.
    parts.append(kit.box("hull", (1.3, 2.4, 0.42), loc=(0, -0.2, 0.05), color=C["hull"], bev=0.05))
    parts.append(kit.box("hull_top", (1.36, 2.46, 0.06), loc=(0, -0.2, 0.30), color=C["hull_dark"], bev=0.02))
    parts.append(kit.cyl("bow", 0.66, 0.9, loc=(0, 1.25, 0.05), rot=(PI / 2, 0, 0), color=C["hull"], segs=16))
    parts.append(kit.box("bow_cut", (1.4, 0.9, 0.6), loc=(0, 1.9, -0.1), color=C["hull"], bev=0.02))
    # Thwart seat across the middle, and a floor board.
    parts.append(kit.box("seat", (1.2, 0.3, 0.06), loc=(0, -0.2, 0.36), color=C["seat"], bev=0.01))
    parts.append(kit.box("floor", (1.1, 2.0, 0.04), loc=(0, -0.2, 0.22), color=C["plank"]))
    # Small outboard motor on the stern.
    parts.append(kit.box("motor_body", (0.32, 0.36, 0.5), loc=(0, -1.55, 0.3), color=C["motor"], bev=0.03))
    parts.append(kit.tube("motor_shaft", (0, -1.55, 0.05), (0, -1.55, 0.3), 0.04, C["steel"], segs=6))
    parts.append(kit.box("prop", (0.14, 0.04, 0.22), loc=(0, -1.6, -0.02), color=C["steel"]))
    # Gunwale rails along both sides, and a second thwart at the bow end.
    for x in (-0.66, 0.66):
        parts.append(kit.tube("gunwale", (x, -1.4, 0.4), (x, 1.0, 0.4), 0.035, C["hull_dark"], segs=12))
    parts.append(kit.box("seat2", (1.2, 0.3, 0.06), loc=(0, 0.8, 0.36), color=C["seat"], bev=0.01))
    # Small cargo box in the bow, to show it is for light loads.
    parts.append(kit.box("bag", (0.4, 0.4, 0.22), loc=(0, 0.7, 0.42), color=C["rope"], bev=0.03))
    return parts


def dock_parts():
    parts = []
    # Deck boards across the top, seams between them. Top at z 0.
    for i in range(-4, 5):
        parts.append(kit.box("board", (2.0, 0.22, 0.08), loc=(0, i * 0.5, -0.04), color=C["plank"], bev=0.01))
    # Stringers under the boards.
    for x in (-0.8, 0.8):
        parts.append(kit.box("stringer", (0.14, 4.4, 0.14), loc=(x, 0, -0.2), color=C["post"]))
    # Posts down into the lake bed, one row at each end and midpoint.
    for x in (-0.8, 0.8):
        for y in (-2.0, 0.0, 2.0):
            parts.append(kit.cyl("piling", 0.10, 1.4, loc=(x, y, -0.8), color=C["post"], segs=6))
    # Small cleat posts at the shore end (where boats tie up).
    for x in (-0.9, 0.9):
        parts.append(kit.cyl("cleat", 0.06, 0.12, loc=(x, 1.9, 0.08), color=C["steel"], segs=6))
    return parts


def export(name, parts):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(OUT, name + ".glb"), [obj])
    print(f"HQ RAFT {name} {tris} tris")


def main():
    os.makedirs(OUT, exist_ok=True)
    kit.reset()
    export("cargo_raft", cargo_raft_parts())
    kit.reset()
    export("skiff", skiff_parts())
    kit.reset()
    export("dock", dock_parts())


if __name__ == "__main__":
    main()
