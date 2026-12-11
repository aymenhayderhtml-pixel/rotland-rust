"""Rotland shields and armor tiers (V10 C7).

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/shields_armor.py
Output: assets/models/items/shield_wood.glb, shield_riot.glb and armor_<tier>_<slot>.glb (12 files).
Origin on the ground, front is +Y. Shields stand upright facing +Y. Budget 300-2k tris each.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "items")
PI = math.pi

C = {
    "wood": "#8b6a3e", "wood_dark": "#5c4426", "iron": "#55504c", "chrome": "#9c9a94",
    "riot": "#2a2f36", "riot_rim": "#4a5058", "glass": "#7fa3b8",
    "padded": "#c8b8a0", "padded_dark": "#a89a84", "leather": "#6b4a2b", "leather_dark": "#4a3220",
    "scrap": "#7d7f80", "scrap_dark": "#5a5c5e", "rust": "#7a4428",
    "military": "#4a5a35", "military_dark": "#333d24", "strap": "#2b2b26",
}


def wood_shield():
    parts = []
    # Round planked disc, facing +Y, centre 0.6 m up.
    parts.append(kit.cyl("disc", 0.36, 0.05, loc=(0, 0, 0.6), rot=(PI / 2, 0, 0), color=C["wood"], segs=14, bev=0.01))
    for z_off in (-0.14, 0.0, 0.14):
        parts.append(kit.box("plank", (0.66, 0.06, 0.06), loc=(0, 0.0, 0.6 + z_off), color=C["wood_dark"], bev=0.005))
    parts.append(kit.cyl("rim", 0.37, 0.02, loc=(0, 0, 0.6), rot=(PI / 2, 0, 0), color=C["wood_dark"], segs=14))
    parts.append(kit.cyl("boss", 0.08, 0.05, loc=(0, 0.02, 0.6), rot=(PI / 2, 0, 0), color=C["iron"], segs=10))
    parts.append(kit.box("grip", (0.04, 0.05, 0.14), loc=(0, -0.03, 0.6), color=C["strap"]))
    return parts


def riot_shield():
    parts = []
    parts.append(kit.box("plate", (0.52, 0.04, 0.95), loc=(0, 0, 0.6), color=C["riot"], bev=0.03))
    parts.append(kit.box("rim_top", (0.56, 0.06, 0.05), loc=(0, 0, 1.08), color=C["riot_rim"], bev=0.01))
    parts.append(kit.box("rim_bot", (0.56, 0.06, 0.05), loc=(0, 0, 0.12), color=C["riot_rim"], bev=0.01))
    parts.append(kit.box("window", (0.24, 0.02, 0.22), loc=(0, 0.025, 0.8), color=C["glass"], bev=0.01))
    parts.append(kit.box("grip", (0.05, 0.06, 0.12), loc=(0, -0.04, 0.5), color=C["strap"]))
    return parts


def armor_piece(tier, slot):
    """Simple wearable pieces. Each tier adds plates; heavier tiers get darker trim."""
    base = {"padded": C["padded"], "leather": C["leather"], "scrap": C["scrap"], "military": C["military"]}[tier]
    dark = {"padded": C["padded_dark"], "leather": C["leather_dark"], "scrap": C["scrap_dark"],
            "military": C["military_dark"]}[tier]
    parts = []
    if slot == "head":
        parts.append(kit.cyl("cap", 0.14, 0.16, loc=(0, 0, 0.42), color=base, segs=12, bev=0.01))
        parts.append(kit.box("brim", (0.32, 0.22, 0.03), loc=(0, 0.0, 0.34), color=dark, bev=0.01))
        if tier in ("scrap", "military"):
            parts.append(kit.box("visor", (0.26, 0.04, 0.05), loc=(0, 0.12, 0.40), color=dark, bev=0.01))
    elif slot == "body":
        parts.append(kit.box("vest", (0.46, 0.26, 0.56), loc=(0, 0, 0.78), color=base, bev=0.02))
        parts.append(kit.box("collar", (0.36, 0.20, 0.06), loc=(0, 0, 1.08), color=dark, bev=0.01))
        for x in (-0.14, 0.14):
            parts.append(kit.box("strap", (0.05, 0.28, 0.05), loc=(x, 0, 1.0), color=dark))
        if tier in ("scrap", "military"):
            parts.append(kit.box("chest_plate", (0.40, 0.04, 0.36), loc=(0, 0.14, 0.78), color=dark, bev=0.01))
        if tier == "military":
            parts.append(kit.box("pouch", (0.14, 0.08, 0.12), loc=(0.18, 0.14, 0.52), color=dark, bev=0.01))
    else:
        for x in (-0.12, 0.12):
            parts.append(kit.box("leg", (0.18, 0.18, 0.62), loc=(x, 0, 0.36), color=base, bev=0.02))
            parts.append(kit.box("knee", (0.20, 0.06, 0.12), loc=(x, 0.10, 0.44), color=dark, bev=0.01))
        parts.append(kit.box("belt", (0.46, 0.22, 0.08), loc=(0, 0, 0.72), color=dark, bev=0.01))
        if tier in ("scrap", "military"):
            parts.append(kit.box("shin_plate", (0.36, 0.04, 0.30), loc=(0, 0.12, 0.28), color=dark, bev=0.01))
    return parts


def export_one(parts, name, path):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(path, [obj])
    print(f"HQ {name.upper()} {tris} tris")


def main():
    kit.reset()
    os.makedirs(OUT, exist_ok=True)
    export_one(wood_shield(), "shield_wood", os.path.join(OUT, "shield_wood.glb"))
    export_one(riot_shield(), "shield_riot", os.path.join(OUT, "shield_riot.glb"))
    for tier in ("padded", "leather", "scrap", "military"):
        for slot in ("head", "body", "legs"):
            name = f"armor_{tier}_{slot}"
            export_one(armor_piece(tier, slot), name, os.path.join(OUT, f"{name}.glb"))


if __name__ == "__main__":
    main()
