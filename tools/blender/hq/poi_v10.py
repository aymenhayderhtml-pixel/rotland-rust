"""Landmark POIs (V10 D5): highway pileup, sawmill, dam, airstrip, prison, radio ridge.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/poi_v10.py
Outputs: assets/models/poi/poi_<name>.glb and previews in assets/models/_previews/.

Origin on the ground at the lot centre. Blender X is the lot's first size (data/poi_v10.json
lot[0]) and Blender Y the second (lot[1]). Objects named "<model>-col_N" are box colliders
(same convention as radio_tower). Each model is 2-15k triangles.
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402

PI = math.pi
C = {
    "asphalt": "#3a3c40", "line": "#c8c4b4", "concrete": "#8a877f", "concrete_dark": "#5e5c57",
    "rust": "#7a4428", "steel": "#6a6e72", "steel_dark": "#3c4044", "wood": "#7d5a36",
    "wood_light": "#b08752", "bark": "#5a3f28", "sawdust": "#c9a96e", "fence": "#5a5d60",
    "glass": "#23303a", "wire": "#2a2c2e", "red": "#8a3b2e", "white": "#d2cfc4",
    "orange": "#d06a22", "yellow": "#b8943a", "tarp": "#4f6b48", "dirt": "#6b5a44",
    "car_red": "#8a2e25", "car_blue": "#2e4a6e", "car_white": "#c7c4ba", "car_grey": "#5d6166",
    "car_green": "#3e5a3a", "truck": "#a5a08c", "dark": "#1c1d20", "tire": "#141414",
}


def at(cx, cy, yaw, ox, oy):
    """Local (ox, oy) in a frame turned by yaw around (cx, cy) -> world x, y."""
    c, s = math.cos(yaw), math.sin(yaw)
    return (cx + ox * c - oy * s, cy + ox * s + oy * c)


def box(P, name, size, loc, color, rot=(0, 0, 0), bev=0.0, tone=0.05):
    P.append(kit.box(name, size, loc=loc, rot=rot, color=color, bev=bev, tone=tone))
    return P[-1]


def cyl(P, name, r, depth, loc, color, rot=(0, 0, 0), segs=10, r2=None):
    P.append(kit.cyl(name, r, depth, loc=loc, rot=rot, color=color, segs=segs, r2=r2))
    return P[-1]


def tube(P, name, p0, p1, r, color, segs=6):
    P.append(kit.tube(name, p0, p1, r, color, segs=segs))
    return P[-1]


def collider(name, size, loc):
    return kit.box(name, size, loc=loc, color="#ffffff", tone=0.0)


def scatter(P, n, area, color, size, seed, bev=0.04, z0=0.0):
    """Seeded small beveled clutter (debris, rubble, stones) inside area = (x0, x1, y0, y1)."""
    rnd = random.Random(seed)
    x0, x1, y0, y1 = area
    for _ in range(n):
        s = rnd.uniform(size[0], size[1])
        x, y = rnd.uniform(x0, x1), rnd.uniform(y0, y1)
        h = s * rnd.uniform(0.3, 0.6)
        box(P, "clutter", (s, s * rnd.uniform(0.6, 1.0), h), (x, y, z0 + h / 2), color,
            rot=(0, 0, rnd.uniform(0, PI)), bev=bev, tone=0.08)


# ------------------------------------------------------------------ 1 highway pileup
def car(P, cx, cy, yaw, color, tilt=0.0):
    box(P, "car_body", (4.3, 1.8, 0.8), (cx, cy, 0.6), color, rot=(tilt, 0, yaw), bev=0.08, tone=0.08)
    ox, oy = at(cx, cy, yaw, -0.2, 0)
    box(P, "car_cab", (2.3, 1.6, 0.65), (ox, oy, 1.2), C["glass"], rot=(tilt, 0, yaw), bev=0.1)
    for dx in (-1.4, 1.4):
        for dy in (-0.95, 0.95):
            wx, wy = at(cx, cy, yaw, dx, dy)
            cyl(P, "wheel", 0.36, 0.24, (wx, wy, 0.36), C["tire"], rot=(PI / 2, 0, yaw), segs=10)


def pileup(P):
    box(P, "road", (40, 16, 0.12), (0, 0, 0.06), C["asphalt"], tone=0.02)
    for x in (-19.5, 19.5):
        box(P, "rail_post", (0.2, 0.2, 0.9), (x, -7.4, 0.5), C["steel"])
        box(P, "rail_post", (0.2, 0.2, 0.9), (x, 7.4, 0.5), C["steel"])
    box(P, "rail", (40, 0.12, 0.2), (0, -7.4, 0.75), C["steel"], bev=0.02)
    box(P, "rail", (40, 0.12, 0.2), (0, 7.4, 0.75), C["steel"], bev=0.02)
    for i, (x, y, color) in enumerate([
        (-14, -3.0, "car_red"), (-9, 3.2, "car_blue"), (-4, -2.2, "car_white"), (1, 3.4, "car_grey"),
        (6, -3.0, "car_green"), (11, 2.6, "car_red"), (16, -2.8, "car_blue"), (-16, 3.6, "car_white"),
    ]):
        car(P, x, y, 0.15 * (i % 3) - 0.1, C[color], tilt=0.06 * ((i % 2) * 2 - 1))
    car(P, -2, 5.6, PI / 2 + 0.3, C["car_grey"], tilt=0.25)
    # jackknifed truck: cab and trailer at an angle across the road
    box(P, "truck_cab", (6.2, 2.6, 3.0), (8, -1.0, 1.7), C["truck"], rot=(0, 0, 0.15), bev=0.1)
    box(P, "truck_window", (0.2, 2.2, 1.0), (10.9, -1.0, 2.5), C["glass"], rot=(0, 0, 0.15))
    box(P, "trailer", (12.5, 2.6, 3.4), (-2.5, 0.6, 1.9), C["white"], rot=(0, 0, 0.85), bev=0.06)
    for k, (wx, wy) in enumerate([(8, -2.5), (8, 0.5), (-2, -0.8), (-4.5, 2.2), (-0.8, 2.4)]):
        cyl(P, "truck_wheel", 0.55, 0.4, (wx, wy, 0.55), C["tire"], rot=(PI / 2, 0, 0.15), segs=12)
    for i in range(6):
        box(P, "barrel", (0.2, 0.2, 0.2), (-17 + i * 0.6, -6.0, 0.1), C["red"])
    for i in range(5):
        cyl(P, "barrel", 0.3, 0.9, (-12 + i * 0.7, -5.4, 0.45), C["orange"], segs=8)
    box(P, "debris", (1.2, 0.8, 0.3), (-7, -5.8, 0.2), C["dark"], rot=(0, 0, 0.5))
    scatter(P, 60, (-19, 19, -6.5, 6.5), C["dark"], (0.2, 0.6), 11)
    P.append(collider("poi_pileup-col_0", (6.2, 2.6, 3.0), (8, -1.0, 1.7)))
    P.append(collider("poi_pileup-col_1", (12.5, 2.6, 3.4), (-2.5, 0.6, 1.9)))


# ------------------------------------------------------------------ 2 sawmill
def sawmill(P):
    box(P, "pad", (30, 24, 0.25), (0, 0, 0.12), C["concrete"], bev=0.02)
    for x in (-7, 7):
        for y in (-4, 4):
            cyl(P, "post", 0.16, 4.6, (x, y, 2.3), C["wood"], segs=8)
    box(P, "roof", (18, 11, 0.25), (0, 0, 4.7), C["steel_dark"], rot=(0.10, 0, 0))
    box(P, "roof_back", (18, 0.2, 1.6), (0, 5.2, 4.0), C["steel"])
    # circular saw on a bench
    box(P, "bench", (4, 1.5, 0.9), (-2, -6.5, 0.9), C["wood"], bev=0.03)
    cyl(P, "blade", 0.9, 0.05, (-2, -6.5, 1.9), C["steel"],
        rot=(PI / 2, 0, 0), segs=16)
    box(P, "saw_frame", (0.2, 0.2, 1.6), (-0.1, -6.5, 1.3), C["steel_dark"])
    box(P, "conveyor", (9, 1.0, 0.5), (-9, -9.5, 0.9), C["steel_dark"])
    # log piles: three layers of horizontal logs
    for k, (x0, y0) in enumerate([(-6, 9), (5, 8.5)]):
        layers = [5, 4, 3, 2]
        for lvl, n in enumerate(layers):
            for j in range(n):
                cyl(P, "log", 0.38, 6.0, (x0 + (j - (n - 1) / 2) * 0.82 + lvl * 0.4 * (k - 0.5),
                                          y0, 0.4 + lvl * 0.66),
                    C["bark"] if (j + lvl) % 2 == 0 else C["wood"], rot=(0, PI / 2, 0), segs=8)
    # sawdust mound and stacked planks
    cyl(P, "sawdust", 2.4, 0.7, (4, -8, 0.35), C["sawdust"], segs=14, r2=1.2)
    for i in range(5):
        box(P, "plank", (4.0, 0.3, 0.08), (-12, -2 + i * 0.1, 0.4 + i * 0.09), C["wood_light"])
    box(P, "shed_wall", (0.2, 20, 3.0), (-9, 0, 1.5), C["steel"], bev=0.02)
    scatter(P, 110, (-13, 13, -11, 11), C["sawdust"], (0.15, 0.5), 12, z0=0.25)
    P.append(collider("poi_sawmill-col_0", (18, 0.4, 1.2), (0, 5.2, 4.0)))
    P.append(collider("poi_sawmill-col_1", (9, 1.0, 1.0), (-9, -9.5, 0.9)))


# ------------------------------------------------------------------ 3 dam
def dam(P):
    box(P, "wall", (40, 3.0, 7.0), (0, -4.0, 3.5), C["concrete"], bev=0.04)
    for x in range(-18, 19, 6):
        box(P, "buttress", (1.2, 3.0, 4.6), (x, -1.0, 2.3), C["concrete_dark"])
    box(P, "walkway", (40, 1.6, 0.3), (0, -4.6, 7.15), C["concrete"], bev=0.02)
    for x in range(-19, 20, 2):
        box(P, "rail_post", (0.1, 0.1, 1.0), (x + 0.5, -5.3, 7.7), C["steel"])
    box(P, "handrail", (40, 0.08, 0.08), (0, -5.3, 8.2), C["steel"])
    for i, (x, h) in enumerate([(-6, 1.0), (-4, 0.8), (-2, 0.6)]):
        box(P, "step", (12, 1.2, h), (-14 + x * 0.1, 1.2 + i * 0.6, h / 2), C["concrete_dark"])
    box(P, "gatehouse", (3.2, 3.0, 3.0), (-17, -4.2, 8.7), C["rust"])
    box(P, "gatehouse_roof", (3.6, 3.4, 0.3), (-17, -4.2, 10.3), C["steel_dark"])
    for x in (-8, 0, 8):
        box(P, "gate_frame", (0.4, 0.4, 5.0), (x, -4.0, 2.7), C["steel_dark"])
        box(P, "gate_bar", (0.12, 0.12, 6.0), (x, -4.0, 5.1), C["steel"])
    cyl(P, "ladder", 0.05, 6.0, (14, -5.2, 3.5), C["steel"], segs=6)
    scatter(P, 160, (-20, 20, 0.5, 6.0), C["concrete_dark"], (0.3, 0.9), 13, bev=0.06)
    scatter(P, 60, (-19, 19, -5.5, -4.2), C["concrete"], (0.1, 0.3), 14, z0=7.3)
    P.append(collider("poi_dam-col_0", (40, 3.0, 7.0), (0, -4.0, 3.5)))


# ------------------------------------------------------------------ 4 airstrip
def airstrip(P):
    box(P, "runway", (110, 12, 0.12), (0, 0, 0.06), C["asphalt"], tone=0.02)
    for i in range(-10, 11):
        box(P, "centre_dash", (3.2, 0.3, 0.02), (i * 5.2, 0, 0.14), C["line"], tone=0.02)
    box(P, "apron", (32, 20, 0.14), (-40, -15, 0.07), C["concrete"], tone=0.02)
    # hangar: box body and an arched roof
    box(P, "hangar", (24, 16, 7.0), (-40, -15, 3.5), C["steel_dark"], bev=0.05)
    cyl(P, "hangar_roof", 8.0, 24, (-40, -15, 7.0), C["steel"], rot=(0, PI / 2, 0), segs=12)
    box(P, "hangar_door", (0.2, 10, 6), (-52.1, -15, 3.0), C["steel"])
    # control tower
    box(P, "tower", (4, 4, 9), (35, -12, 4.5), C["white"], bev=0.05)
    box(P, "tower_glass", (4.2, 4.2, 1.2), (35, -12, 8.4), C["glass"])
    box(P, "tower_roof", (5, 5, 0.3), (35, -12, 9.2), C["steel_dark"])
    # windsock
    cyl(P, "windsock_pole", 0.08, 6.0, (30, -20, 3.0), C["white"], segs=6)
    cyl(P, "windsock", 0.6, 2.0, (30, -20, 5.8), C["orange"], rot=(0, PI / 2, 0), segs=8, r2=0.15)
    # wrecked small plane on its belly, nose down
    cyl(P, "fuselage", 0.9, 10, (-4, 18, 0.9), C["white"], rot=(0.25, PI / 2, 0.4), segs=10)
    box(P, "wing", (2.0, 10.0, 0.12), (-4.5, 18.5, 0.6), C["white"], rot=(0.3, 0.2, 0.4))
    box(P, "tail", (1.4, 0.12, 2.0), (3.0, 18.0, 1.4), C["red"], rot=(0.25, 0, 0.4))
    cyl(P, "prop", 0.1, 2.4, (-9.0, 16.0, 0.9), C["dark"], rot=(0, PI / 2, 0.4), segs=6)
    scatter(P, 70, (-55, 55, -30, 30), C["dirt"], (0.4, 1.2), 15, z0=0.0)
    P.append(collider("poi_airstrip-col_0", (24, 16, 7.0), (-40, -15, 3.5)))
    P.append(collider("poi_airstrip-col_1", (4, 4, 9), (35, -12, 4.5)))


# ------------------------------------------------------------------ 5 prison
def fence_ring(P, hx, hy):
    """Chain-link ring with posts every 4 m and a wire band."""
    pts = []
    for x in range(-int(hx), int(hx) + 1, 4):
        pts += [(x, -hy), (x, hy)]
    for y in range(-int(hy) + 4, int(hy), 4):
        pts += [(-hx, y), (hx, y)]
    for x, y in pts:
        cyl(P, "fence_post", 0.07, 2.8, (x, y, 1.4), C["fence"], segs=6)
    for (x0, y0), (x1, y1) in [((-hx, -hy), (hx, -hy)), ((hx, -hy), (hx, hy)),
                               ((hx, hy), (-hx, hy)), ((-hx, hy), (-hx, -hy))]:
        mx, my = (x0 + x1) / 2, (y0 + y1) / 2
        length = math.hypot(x1 - x0, y1 - y0)
        ang = math.atan2(y1 - y0, x1 - x0)
        box(P, "fence_mesh", (length, 0.05, 2.5), (mx, my, 1.4), C["wire"], rot=(0, 0, ang))
        box(P, "wire_band", (length, 0.08, 0.1), (mx, my, 2.75), C["steel"], rot=(0, 0, ang))


def prison(P):
    box(P, "yard", (50, 40, 0.15), (0, 0, 0.07), C["dirt"], tone=0.02)
    fence_ring(P, 24, 19)
    box(P, "cell_block", (30, 10, 7.0), (-5, 8, 3.5), C["concrete"], bev=0.04)
    for row in (0, 1):
        for i in range(8):
            box(P, "window", (1.1, 0.12, 1.2), (-5 - 13.5 + i * 3.9, 8 - 5.1, 2.5 + row * 2.4), C["dark"])
    box(P, "block_roof", (30.4, 10.4, 0.3), (-5, 8, 7.15), C["concrete_dark"])
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = 23 * sx, 18 * sy
            for dx, dy in [(-1, -1), (1, -1), (1, 1), (-1, 1)]:
                tube(P, "tower_leg", (x + dx * 1.1, y + dy * 1.1, 0), (x, y, 8.5), 0.12, C["steel"], segs=5)
            box(P, "tower_cabin", (2.8, 2.8, 2.4), (x, y, 9.7), C["concrete_dark"])
            box(P, "tower_roof", (3.4, 3.4, 0.25), (x, y, 11.1), C["steel_dark"])
            box(P, "tower_rail", (3.0, 0.05, 0.05), (x, y, 10.9), C["steel"])
    box(P, "gate_post", (0.4, 0.4, 3.2), (-6, -19, 1.6), C["concrete"])
    box(P, "gate_post", (0.4, 0.4, 3.2), (6, -19, 1.6), C["concrete"])
    box(P, "gate_bar", (12, 0.1, 0.1), (0, -19, 2.9), C["steel"])
    scatter(P, 90, (-22, 22, -16, 16), C["dirt"], (0.2, 0.7), 16)
    P.append(collider("poi_prison-col_0", (30, 10, 7.0), (-5, 8, 3.5)))
    P.append(collider("poi_prison-col_1", (2.8, 2.8, 2.4), (23, 18, 9.7)))
    P.append(collider("poi_prison-col_2", (2.8, 2.8, 2.4), (-23, -18, 9.7)))


# ------------------------------------------------------------------ 6 radio ridge
def mast(P, x, y, h, base, color="#c9c6bc"):
    tip = 0.8
    corners = [(1, 1), (-1, 1), (-1, -1), (1, -1)]
    for dx, dy in corners:
        tube(P, "mast_leg", (x + dx * base, y + dy * base, 0.0), (x + dx * tip, y + dy * tip, h),
             0.12, color, segs=5)
    levels = int(h / 2.0)
    for k in range(1, levels + 1):
        z = k * 2.0
        half = base + (tip - base) * (z / h)
        for dx, dy in [(1, 0), (0, 1)]:
            L = 2 * half
            box(P, "mast_rung", (L if dy == 0 else 0.08, 0.08 if dy == 0 else L, 0.08),
                (x, y, z), C["red"] if k % 4 == 0 else color)
    for dx, dy in corners:
        cyl(P, "beacon_pad", 0.25, 0.3, (x + dx * tip, y + dy * tip, 0.15), C["concrete_dark"], segs=6)
    box(P, "mast_beacon", (0.3, 0.3, 0.3), (x, y, h + 0.2), C["red"])


def radio_ridge(P):
    mast(P, -6, -4, 22, 2.0)
    mast(P, 4, -6, 16, 1.6)
    mast(P, 2, 5, 12, 1.2)
    # dish on the tall mast, tilted up
    cyl(P, "dish", 1.4, 0.2, (-6, -4, 16.0), C["white"], rot=(PI / 2 - 0.5, 0, 0.3), segs=16)
    cyl(P, "dish_feed", 0.08, 1.2, (-6, -4, 16.8), C["steel"], rot=(0.6, 0, 0), segs=6)
    # equipment shed and cable run
    box(P, "equip_shed", (5, 4, 3), (-9, 7, 1.5), C["steel_dark"], bev=0.03)
    box(P, "shed_door", (0.1, 1.2, 2.2), (-11.55, 7, 1.1), C["steel"])
    box(P, "cable_tray", (12, 0.3, 0.2), (-1, 0.5, 0.6), C["steel"])
    box(P, "generator_pad", (5, 3, 0.2), (7, 6, 0.1), C["concrete"])
    cyl(P, "generator", 0.8, 1.6, (7, 6, 1.0), C["yellow"], rot=(0, PI / 2, 0), segs=10)
    scatter(P, 90, (-14, 14, -12, 12), C["dirt"], (0.3, 0.9), 17, z0=0.0)
    P.append(collider("poi_radio_ridge-col_0", (5, 4, 3), (-9, 7, 1.5)))
    P.append(collider("poi_radio_ridge-col_1", (2.0, 2.0, 6.0), (-6, -4, 3.0)))


MODELS = [
    ("pileup", pileup), ("sawmill", sawmill), ("dam", dam),
    ("airstrip", airstrip), ("prison", prison), ("radio_ridge", radio_ridge),
]


def build_one(name, fn):
    kit.reset()
    P = []
    fn(P)
    cols = [o for o in P if "-col_" in o.name]
    body = [o for o in P if "-col_" not in o.name]
    obj = kit.join(body, f"poi_{name}")
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "poi", f"poi_{name}.glb")
    kit.export_glb(out, [obj] + cols)
    kit.render(os.path.join(kit.PREVIEW_DIR, f"poi_{name}.png"), [obj], view=(1, -1, 0.5),
               size=900, lens=50, margin=0.9)
    flag = "ok" if 2000 <= tris <= 15000 else "OUT OF BUDGET"
    print(f"POI {name}: {tris} tris ({flag}) -> {out}")


def main():
    for name, fn in MODELS:
        build_one(name, fn)


if __name__ == "__main__":
    main()
