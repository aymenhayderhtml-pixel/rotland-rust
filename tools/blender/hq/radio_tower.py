"""Radio tower (V10 W5 W7): a 25 m lattice steel tower with a ladder and a top platform.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/radio_tower.py
Outputs: assets/models/props/radio_tower.glb and assets/models/_previews/radio_tower.png.

Origin bottom-centre, about 4.4 m wide at the legs, 25 m tall, 3-8k triangles. Four tapered
legs with a ladder on the +Y face, X bracing on every panel, a railed top platform, an antenna
mast with a dish and a red beacon, and concrete footings. One leg-footprint box collider (the
game adds the real leg and platform colliders when it places the towers).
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
    "concrete": "#7a7770",
    "red": "#8a3b2e",
    "white": "#c9c6bc",
    "yellow": "#b8943a",
}

H = 25.0          # tower height
BASE = 2.2        # half width at the legs
TOP = 0.9         # half width at the platform
PANEL = 1.5       # height of one lattice panel
LEVELS = int(H / PANEL)


def half_at(z):
    """Half width of the tower at height z."""
    t = max(0.0, min(1.0, z / H))
    return BASE + (TOP - BASE) * t


def corner(z, sx, sz):
    h = half_at(z)
    return (sx * h, sz * h, z)


def box(name, size, loc, color, rot=(0, 0, 0)):
    return kit.box(name, size, loc=loc, rot=rot, color=color, tone=0.06)


def build():
    P = []
    faces = [(1, 1), (-1, 1), (-1, -1), (1, -1)]

    # Concrete footings under the four legs.
    for sx, sz in faces:
        P.append(box("footing", (0.55, 0.55, 0.4), (sx * BASE, sz * BASE, 0.2), C["concrete"]))
        P.append(box("footcap", (0.65, 0.65, 0.08), (sx * BASE, sz * BASE, 0.04), C["concrete"]))

    # Four tapered legs.
    for sx, sz in faces:
        P.append(kit.tube("leg", (sx * BASE, sz * BASE, 0.4), (sx * TOP, sz * TOP, H), 0.12,
                          C["steel"], segs=4))

    # Horizontal rings and X bracing on the four faces.
    for i in range(LEVELS + 1):
        z = min(i * PANEL, H)
        h = half_at(z)
        pts = [(h, h), (-h, h), (-h, -h), (h, -h)]
        for k in range(4):
            a, b = pts[k], pts[(k + 1) % 4]
            P.append(kit.tube("ring", (a[0], a[1], z), (b[0], b[1], z), 0.05, C["steel_dark"], segs=4))
    for i in range(LEVELS):
        z0, z1 = i * PANEL, (i + 1) * PANEL
        for k in range(4):
            ax, az = faces[k]
            bx, bz = faces[(k + 1) % 4]
            P.append(kit.tube("brace", corner(z0, ax, az), corner(z1, bx, bz), 0.045, C["steel"], segs=4))
            P.append(kit.tube("brace", corner(z0, bx, bz), corner(z1, ax, az), 0.045, C["steel"], segs=4))

    # Ladder on the +Y face: two rails and a rung every 0.45 m.
    for x in (-0.28, 0.28):
        P.append(kit.tube("rail", (x, BASE + 0.22, 0.4), (x, TOP + 0.22, H - 0.6), 0.028, C["steel_light"], segs=6))
    z = 0.8
    while z < H - 0.7:
        P.append(box("rung", (0.6, 0.06, 0.045), (0, half_at(z) + 0.22, z), C["steel_light"]))
        z += 0.45

    # Top platform with a railing.
    deck = H - 0.55
    P.append(box("deck", (2.6, 2.6, 0.12), (0, 0, deck), C["steel_dark"]))
    for i in range(6):
        a = i * PI / 3
        x, y = 1.15 * math.cos(a), 1.15 * math.sin(a)
        P.append(box("deckjoist", (0.12, 2.4, 0.08), (x, 0, deck - 0.1), C["steel"], rot=(0, 0, a)))
    for sx, sz in faces:
        P.append(box("railpost", (0.06, 0.06, 1.0), (sx * 1.22, sz * 1.22, deck + 0.56), C["steel_light"]))
    for k in range(4):
        a, b = faces[k], faces[(k + 1) % 4]
        for hgt in (0.5, 1.0):
            pa = (a[0] * 1.22, a[1] * 1.22, deck + hgt)
            pb = (b[0] * 1.22, b[1] * 1.22, deck + hgt)
            P.append(kit.tube("rail", pa, pb, 0.025, C["steel_light"], segs=4))

    # Antenna mast, cross arm, dish and beacon.
    P.append(kit.cyl("mast", 0.07, 3.6, loc=(0, 0, deck + 1.8), color=C["steel"], segs=10))
    P.append(box("crossarm", (2.0, 0.06, 0.06), (0, 0, deck + 3.1), C["steel_dark"]))
    for s in (-1, 1):
        P.append(kit.tube("element", (s * 0.2, 0, deck + 3.1), (s * 1.0, 0, deck + 3.1), 0.018,
                          C["steel_light"], segs=4))
        P.append(kit.cyl("tipelement", 0.03, 0.5, loc=(s * 1.0, 0, deck + 3.35), color=C["steel_light"], segs=6))
    P.append(kit.cyl("dish", 0.32, 0.08, loc=(0.42, 0.0, deck + 2.3), rot=(PI / 2, 0, 0.5), color=C["white"], segs=12))
    P.append(kit.cyl("dishhub", 0.06, 0.16, loc=(0.42, 0.1, deck + 2.3), rot=(PI / 2, 0, 0.5), color=C["steel_dark"], segs=8))
    P.append(kit.cyl("beacon", 0.09, 0.22, loc=(0, 0, deck + 3.8), color=C["red"], segs=10))
    P.append(kit.cyl("beacon_top", 0.06, 0.05, loc=(0, 0, deck + 3.95), color=C["yellow"], segs=8))

    # Base cabinet, cable and a warning sign.
    P.append(box("cabinet", (0.5, 0.35, 0.8), (BASE + 0.35, 0.5, 0.55), C["steel_dark"]))
    P.append(box("cabdoor", (0.42, 0.03, 0.66), (BASE + 0.35, 0.69, 0.55), C["steel"]))
    P.append(kit.cyl("lock", 0.03, 0.03, loc=(BASE + 0.35, 0.71, 0.55), rot=(PI / 2, 0, 0), color=C["yellow"], segs=8))
    P.append(kit.pipe("cable", [(BASE + 0.35, 0.5, 0.9), (BASE + 0.1, 0.75, 1.4), (0.2, half_at(2.0) + 0.1, 2.0)],
                      0.02, C["rust"], segs=6))
    P.append(box("sign", (0.3, 0.02, 0.4), (-0.9, BASE + 0.2, 2.0), C["yellow"]))
    P.append(box("signbolt", (0.04, 0.012, 0.18), (-0.9, BASE + 0.215, 2.0), C["steel_dark"], rot=(0, 0.4, 0)))

    # Rust spots on the lower legs so it does not look new.
    for i, (sx, sz) in enumerate(faces):
        for k in range(6):
            zz = 1.0 + k * 1.4
            hh = half_at(zz)
            P.append(box("rust", (0.1, 0.02, 0.16), (sx * hh + 0.1, sz * hh + 0.06, zz), C["rust"]))

    col = kit.box("radio_tower-col_0", (BASE * 2.1, BASE * 2.1, 4.0), loc=(0, 0, 2.0), color="#ffffff", tone=0.0)
    return P, [col]


def main():
    kit.reset()
    P, cols = build()
    obj = kit.join(P, "radio_tower")
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "props", "radio_tower.glb")
    kit.export_glb(out, [obj] + cols)
    kit.render(os.path.join(kit.PREVIEW_DIR, "radio_tower.png"), [obj], view=(1, -1, 0.25),
               size=1000, lens=45, margin=1.0)
    kit.render(os.path.join(kit.PREVIEW_DIR, "radio_tower_top.png"), [obj], view=(0.5, -1, 0.5),
               size=800, lens=60, margin=0.8, target=((0, 0, 22), 4.0))
    flag = "ok" if 3000 <= tris <= 8000 else "OUT OF BUDGET"
    print(f"RADIO TOWER: {tris} tris ({flag}) -> {out}")


if __name__ == "__main__":
    main()
