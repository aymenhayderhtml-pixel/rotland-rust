"""Livestock (V10 Z7): chicken, goat, rabbit for pens and the wild.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/livestock.py
Outputs: assets/models/animals/{chicken,goat,rabbit}.glb and assets/models/_previews/*.png.

Origin at the feet, centre, metres, +Y forward. Each model is 1-4k triangles, no collider.
The game animates them (hop for rabbits, peck for chickens); this file only builds the shapes.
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
    "white": "#d8d4c8",
    "cream": "#c9b68e",
    "brown": "#7a5532",
    "brown_dark": "#4a3320",
    "grey": "#8a8782",
    "grey_dark": "#4f4d4a",
    "beak": "#c8a64a",
    "red": "#a4322a",
    "black": "#1e1f22",
    "pink": "#c98a86",
}


def box(name, size, loc, color, rot=(0, 0, 0), bev=0.0):
    return kit.box(name, size, loc=loc, rot=rot, color=color, bev=bev)


def cyl(name, r, depth, loc, color, segs=8, r2=None, rot=(0, 0, 0)):
    return kit.cyl(name, r, depth, loc=loc, rot=rot, color=color, segs=segs, r2=r2)


def sph(name, r, loc, color, segs=8, scale=(1, 1, 1)):
    """Low-poly ellipsoid: `segs` around, `segs // 2` rings from pole to pole."""
    rings = max(3, segs // 2)
    v, f = [(0.0, 0.0, -1.0)], []
    for k in range(1, rings):
        t = PI * k / rings - PI / 2
        for i in range(segs):
            a = 2 * PI * i / segs
            v.append((math.cos(t) * math.cos(a), math.cos(t) * math.sin(a), math.sin(t)))
    v.append((0.0, 0.0, 1.0))
    for i in range(segs):
        f.append((0, 1 + (i + 1) % segs, 1 + i))
    for k in range(rings - 2):
        base, nxt = 1 + k * segs, 1 + (k + 1) * segs
        for i in range(segs):
            j = (i + 1) % segs
            f.append((base + i, base + j, nxt + j, nxt + i))
    last = 1 + (rings - 2) * segs
    top = len(v) - 1
    for i in range(segs):
        f.append((last + i, last + (i + 1) % segs, top))
    v = [(x * r * scale[0], y * r * scale[1], z * r * scale[2]) for x, y, z in v]
    v = [(x + loc[0], y + loc[1], z + loc[2]) for x, y, z in v]
    return kit.mesh_obj(name, v, f, color, tone=0.05, smooth=True)


def finish(name, parts):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "animals", name + ".glb")
    kit.export_glb(out, [obj])
    kit.render(os.path.join(kit.PREVIEW_DIR, name + ".png"), [obj], view=(1, -1, 0.4),
               size=700, lens=50, margin=0.9)
    flag = "ok" if 1000 <= tris <= 4000 else "OUT OF BUDGET"
    print(f"LIVESTOCK {name}: {tris} tris ({flag}) -> {out}")


def chicken():
    P = []
    P.append(sph("body", 0.1, (0, 0, 0.2), C["white"], segs=24, scale=(0.8, 1.1, 1.0)))
    P.append(box("tail", (0.08, 0.06, 0.1), (0, -0.14, 0.27), C["white"], rot=(-0.5, 0, 0)))
    P.append(box("neck", (0.07, 0.07, 0.12), (0, 0.11, 0.3), C["white"], rot=(0.4, 0, 0)))
    P.append(sph("head", 0.05, (0, 0.14, 0.38), C["white"], segs=22))
    P.append(box("beak", (0.02, 0.05, 0.02), (0, 0.2, 0.37), C["beak"]))
    P.append(box("wattle", (0.015, 0.02, 0.03), (0, 0.16, 0.33), C["red"]))
    P.append(box("comb", (0.01, 0.04, 0.03), (0, 0.13, 0.43), C["red"]))
    for s in (-1, 1):
        P.append(box("eye", (0.012, 0.012, 0.012), (s * 0.04, 0.165, 0.39), C["black"]))
        P.append(box("leg", (0.012, 0.012, 0.1), (s * 0.05, 0.0, 0.05), C["beak"]))
        P.append(box("foot", (0.03, 0.06, 0.01), (s * 0.05, 0.02, 0.005), C["beak"]))
        P.append(sph("wing", 0.06, (s * 0.09, 0.0, 0.22), C["cream"], segs=12, scale=(0.35, 1.0, 0.8)))
    return P


def goat():
    P = []
    P.append(sph("body", 0.17, (0, 0, 0.5), C["grey"], segs=24, scale=(0.9, 1.8, 1.0)))
    P.append(box("chest", (0.32, 0.2, 0.34), (0, 0.22, 0.52), C["grey_dark"], bev=0.03))
    P.append(box("neck", (0.16, 0.16, 0.3), (0, 0.36, 0.7), C["grey"], rot=(0.5, 0, 0)))
    P.append(sph("head", 0.09, (0, 0.5, 0.8), C["grey"], segs=22, scale=(0.8, 1.2, 1.0)))
    P.append(box("snout", (0.1, 0.08, 0.1), (0, 0.66, 0.76), C["cream"]))
    P.append(box("beard", (0.03, 0.03, 0.08), (0, 0.62, 0.68), C["cream"], rot=(0.3, 0, 0)))
    for s in (-1, 1):
        P.append(cyl("horn", 0.012, 0.12, (s * 0.05, 0.44, 0.9), C["cream"], segs=5,
                     rot=(0.4, 0, s * 0.3)))
        P.append(box("ear", (0.05, 0.02, 0.1), (s * 0.09, 0.44, 0.84), C["grey_dark"]))
        P.append(box("eye", (0.02, 0.02, 0.02), (s * 0.07, 0.56, 0.84), C["black"]))
        for fy in (-0.2, 0.2):
            P.append(box("leg", (0.07, 0.07, 0.42), (s * 0.1, fy, 0.21), C["grey_dark"]))
            P.append(box("hoof", (0.08, 0.08, 0.04), (s * 0.1, fy, 0.02), C["brown_dark"]))
    P.append(box("tail", (0.04, 0.04, 0.1), (0, -0.33, 0.62), C["cream"], rot=(0.8, 0, 0)))
    P.append(cyl("udder", 0.05, 0.08, (0, -0.02, 0.27), C["pink"], segs=6))
    return P


def rabbit():
    P = []
    P.append(sph("body", 0.14, (0, 0, 0.14), C["brown"], segs=24, scale=(0.9, 1.3, 0.9)))
    P.append(sph("head", 0.08, (0, 0.16, 0.22), C["brown"], segs=22))
    P.append(box("snout", (0.05, 0.04, 0.04), (0, 0.23, 0.2), C["cream"]))
    for s in (-1, 1):
        P.append(box("ear", (0.03, 0.02, 0.2), (s * 0.03, 0.15, 0.37), C["brown_dark"], rot=(-0.15, 0, 0)))
        P.append(box("eye", (0.015, 0.015, 0.015), (s * 0.04, 0.22, 0.24), C["black"]))
        P.append(box("hind", (0.06, 0.12, 0.08), (s * 0.07, -0.08, 0.08), C["brown"], bev=0.01))
        P.append(box("hind_foot", (0.04, 0.1, 0.02), (s * 0.07, 0.0, 0.01), C["brown_dark"]))
        P.append(box("fore", (0.03, 0.06, 0.04), (s * 0.04, 0.12, 0.04), C["brown"]))
    P.append(sph("tail", 0.03, (0, -0.17, 0.16), C["cream"], segs=6))
    return P


def main():
    for name, build in (("chicken", chicken), ("goat", goat), ("rabbit", rabbit)):
        kit.reset()
        finish(name, build())


if __name__ == "__main__":
    main()
