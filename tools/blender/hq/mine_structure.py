"""Rotland mine kit, part 1 (MINE-4A): portal, timber support sets, rail, cart, lamp, cable, ladder.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/mine_structure.py
Outputs: assets/models/mine/mine_<name>.glb (9 files), previews assets/models/_previews/mine_<name>_*.png
Portal faces +Y; the tunnel goes into the hill at -Y. Rail top = 0.21 m above its origin; carts sit on rail top.
Lamp: empty "light" marks the bulb centre. Cable: lowest point at the origin, hooks 0.9 m up at x = +-2.
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402
import mine_kit as mk  # noqa: E402
from mine_kit import C, PI  # noqa: E402


def portal():
    rnd = random.Random(11)
    P, cols = [], []
    for s in (-1, 1):
        x = s * 2.31
        P.append(mk.wood("post", (x, 0, 2.2), (0.42, 0.46, 4.4), bev=0.035, tone=0.09))
        for k in range(9):  # adze facets and notches on the front face
            z = 0.4 + k * 0.42 + rnd.uniform(-0.05, 0.05)
            P.append(kit.box("adze", (rnd.uniform(0.16, 0.32), 0.012, 0.04),
                             loc=(x + rnd.uniform(-0.06, 0.06), 0.236, z), color=C["timber_dark"], tone=0.0))
        for z in (1.1, 2.9):  # iron strap plates with four bolts
            P.append(mk.iron("strap", (x, 0.244, z), (0.36, 0.02, 0.44), bev=0.004))
            for dx in (-0.14, 0.14):
                for dz in (-0.16, 0.16):
                    P.append(mk.bolt("bolt", (x + dx, 0.262, z + dz), "y"))
        cols.append(mk.collider(f"post-col_{'L' if s < 0 else 'R'}", (0.42, 0.46, 4.4), (x, 0, 2.2)))
    P.append(mk.wood("header", (0, 0, 4.05), (5.4, 0.5, 0.5), color=C["timber_light"], bev=0.03))
    for x in (-1.7, 1.7):  # header straps
        P.append(mk.iron("hstrap", (x, 0.258, 4.05), (0.7, 0.03, 0.42), bev=0.004))
        for dx in (-0.28, 0.28):
            for dz in (-0.14, 0.14):
                P.append(mk.bolt("hbolt", (x + dx, 0.28, 4.05 + dz), "y"))
    P.append(mk.wood("sign", (0, 0.28, 4.05), (2.0, 0.06, 0.44), color=C["board"], bev=0.01, tone=0.1))
    for dx in (-0.92, 0.92):
        for dz in (-0.18, 0.18):
            P.append(mk.bolt("nail", (dx, 0.31, 4.05 + dz), "y", r=0.012, depth=0.012))
    P += mk.sign_letters("letter", "MINE", 0.325, 4.05, 0.034, C["letter"], rnd=rnd, wear=0.03)
    for k in range(12):  # pitched plank roof over the header
        x = -2.75 + 0.5 * k
        P.append(kit.box("roof", (0.46, rnd.uniform(2.2, 2.4), 0.07), loc=(x, rnd.uniform(-0.05, 0.05), 5.6),
                         rot=(-0.2915, 0, 0), color=C["timber_grey"], bev=0.01, tone=0.1))
    for x in (-2.2, 0.0, 2.2):  # rafters under the roof, struts to the header
        P.append(kit.box("rafter", (0.16, 2.2, 0.16), loc=(x, 0, 5.48), rot=(-0.2915, 0, 0), color=C["timber_dark"]))
    for x in (-2.2, 2.2):
        P.append(mk.wood("strut", (x, 0, 4.85), (0.14, 0.14, 1.05), color=C["timber_dark"], bev=0.0))
    for s in (-1, 1):  # dry-stone walls, angled back into the hill (-Y)
        for j in range(8):
            x = 2.5
            while x < 6.3:
                w = rnd.uniform(0.45, 0.6)
                xc = x + w / 2
                t = (xc - 2.5) / 3.8
                zc = 0.2 + j * 0.36 + rnd.uniform(-0.03, 0.03)
                if zc < 2.9 - 0.9 * t:
                    P.append(mk.stone("wstone", (s * xc, 0.25 - 0.9 * t, zc), (w / 2 * 0.95, 0.3, 0.18), rnd,
                                      subdiv=2 if j < 4 else 1))
                    P.append(mk.stone("wback", (s * (xc + 0.1), 0.25 - 0.9 * t - 0.4, zc), (w / 2, 0.3, 0.2), rnd,
                                      subdiv=1))
                x += w
        cols.append(mk.collider(f"wall-col_{'L' if s < 0 else 'R'}", (3.9, 0.9, 2.45), (s * 4.4, -0.2, 1.2),
                                rot=(0, 0, math.atan2(-0.9, 3.8 * s))))
    return P, cols, []


def support(old=False):
    rnd = random.Random(29 if old else 23)
    P, cols = [], []
    for s in (-1, 1):
        x = s * 1.75
        if old and s > 0:  # leaning, cracked post
            P.append(kit.tube("post_old", (x, 0, 0), (x + 0.18, 0.06, 3.05), 0.17, C["timber"], segs=16, r1=0.15, tone=0.08))
            P.append(kit.box("crack", (0.01, 0.03, 1.1), loc=(x + 0.12, 0.14, 1.5), color=C["timber_dark"], tone=0.0))
        else:
            P.append(kit.tube("post", (x, 0, 0), (x, 0, 3.1), 0.17, C["timber"], segs=24, r1=0.15, tone=0.08))
        for k in range(18):  # bark knots
            P.append(mk.stone("knot", (x + 0.15 * s, rnd.uniform(-0.1, 0.1), rnd.uniform(0.4, 2.8)), (0.035, 0.035, 0.035),
                              rnd, subdiv=1, jitter=0.2, tone=0.08, color=C["timber_dark"]))
        for k in range(6):  # rubble at the foot
            P.append(mk.stone("foot", (x + rnd.uniform(-0.3, 0.3), rnd.uniform(-0.3, 0.3), 0.04), (0.12, 0.12, 0.08), rnd,
                              subdiv=1, jitter=0.25, color=C["stone_dark"]))
        for z in (0.9, 3.0):  # iron collars
            P.append(kit.tube("collar", (x, 0, z), (x, 0, z + 0.05), 0.185, C["iron"], segs=24, tone=0.05))
        P.append(kit.box("wedge", (0.14, 0.12, 0.2), loc=(s * 1.93, 0, 3.2), rot=(0, 0, s * 0.6), color=C["timber_dark"]))
        P.append(mk.iron("bracket", (s * 1.93, 0, 2.7), (0.03, 0.12, 0.6), bev=0.004))
        for dz in (-0.22, 0.22):
            P.append(mk.bolt("bbolt", (s * 1.95, 0, 2.7 + dz), "x"))
        cols.append(mk.collider(f"post-col_{'L' if s < 0 else 'R'}", (0.34, 0.34, 3.1), (x, 0, 1.55)))
    # one long log across both posts: 4.1 m + the posts overhang, lying along X on top of the posts
    P.append(kit.cyl_x("cap", 0.18, 4.1, (0, 0, 3.27), C["timber_light"], segs=24, tone=0.08))
    if old:
        P.append(kit.box("cap_crack", (0.012, 0.4, 0.06), loc=(0.5, 0, 3.4), color=C["timber_dark"], tone=0.0))
    for k in range(10):  # lagging boards over the cap, uneven lengths
        if old and k == 4:
            continue
        ln = rnd.uniform(1.1, 2.2)
        x = -1.9 + 0.4 * k
        P.append(kit.box("lagging", (0.36, ln, 0.06), loc=(x, rnd.uniform(-0.1, 0.1), 3.48),
                         rot=(0, 0, rnd.uniform(-0.03, 0.03)), color=C["timber_grey"], bev=0.01, tone=0.1))
        for dy in (-ln / 2 + 0.15, ln / 2 - 0.15, -ln / 4, ln / 4):
            P.append(mk.bolt("nail", (x, dy, 3.52), "z", r=0.01, depth=0.02))
    return P, cols, []


def rail():
    rnd = random.Random(41)
    P = []
    prof = [(-0.035, 0.0), (0.035, 0.0), (0.035, 0.012), (0.010, 0.022), (0.010, 0.068), (0.024, 0.076),
            (0.024, 0.090), (-0.024, 0.090), (-0.024, 0.076), (-0.010, 0.068), (-0.010, 0.022), (-0.035, 0.012)]
    for k in range(8):  # sleepers, a little uneven
        y = -1.75 + k * 0.5 + rnd.uniform(-0.03, 0.03)
        P.append(kit.box("sleeper", (1.1, 0.14, 0.12), loc=(0, y, 0.06), rot=(0, 0, rnd.uniform(-0.03, 0.03)),
                         color=C["timber"], bev=0.01, tone=0.1))
        for s in (-1, 1):
            P.append(kit.box("tieplate", (0.14, 0.12, 0.012), loc=(s * 0.3, y, 0.126), color=C["iron"], tone=0.05))
            for ds in (-0.04, 0.04):
                P.append(kit.box("spike", (0.012, 0.012, 0.04), loc=(s * 0.3 + ds, y + 0.03, 0.135), color=C["iron_light"], tone=0.0))
    for s in (-1, 1):
        P.append(mk.extrude_xz("rail", [(x + s * 0.3, z + 0.12) for x, z in prof], -2.0, 2.0, C["rail"], tone=0.06))
        for side in (-0.04, 0.04):  # fish plates at the middle joint
            P.append(kit.box("fish", (0.012, 0.32, 0.06), loc=(s * 0.3 + side * 1.6, 0, 0.165), color=C["iron"], tone=0.05))
            for dy in (-0.1, 0.1):
                P.append(mk.bolt("fbolt", (s * 0.3 + side * 1.6, dy, 0.165), "x", r=0.008, depth=0.02))
    for _ in range(40):  # ballast stones between the sleepers
        r = rnd.uniform(0.03, 0.06)
        P.append(mk.stone("ballast", (rnd.uniform(-0.9, 0.9), rnd.uniform(-2, 2), 0.02), (r, r, r * 0.6), rnd,
                          subdiv=1, jitter=0.25, color=C["stone_dark"]))
    return P, [], []


def cart(ore=False):
    rnd = random.Random(59 if ore else 53)
    P = []
    wr = 0.13
    tub = C["steel"]
    wheel_c = C["wheel"]
    for s in (-1, 1):  # side walls with a dent, end walls
        dents = [(rnd.uniform(-0.3, 0.3), rnd.uniform(0.4, 0.6), 0.14, 0.012)] if s > 0 else []
        P.append(mk.panel("tub_side", (0.04, 1.0, 0.42), (s * 0.34, 0, 0.51), tub, cuts=10, outer=s, dents=dents))
        P.append(mk.panel("tub_end", (0.72, 0.04, 0.42), (0, s * 0.48, 0.51), tub, cuts=6))
        for y in (-0.3, 0.2):  # rust patches welded over the wall
            P.append(kit.box("patch", (0.012, 0.2, 0.14), loc=(s * 0.352, y, 0.45 + 0.1 * (y > 0)),
                             color=C["patch"], tone=0.15))
        for y in (-0.35, 0.0, 0.35):  # vertical angle ribs outside the side walls
            P.append(kit.box("rib", (0.03, 0.03, 0.42), loc=(s * 0.36, y, 0.51), color=C["steel_dark"], tone=0.05))
        for y in [-0.42 + 0.12 * i for i in range(8)]:  # rivets on the side walls
            for z in (0.36, 0.5, 0.66):
                P.append(kit.cyl("rivet", 0.012, 0.02, loc=(s * 0.346, y, z), rot=(0, PI / 2, 0),
                                 color=C["rivet"], segs=8, tone=0.0))
        P.append(kit.tube("bead", (s * 0.345, -0.5, 0.725), (s * 0.345, 0.5, 0.725), 0.018, C["steel_light"], segs=6))
        P.append(kit.tube("bead_end", (-0.345, s * 0.5, 0.725), (0.345, s * 0.5, 0.725), 0.018, C["steel_light"], segs=6))
        for x in [-0.25 + 0.1 * i for i in range(6)]:  # rivets on the end walls
            P.append(kit.cyl("rivet", 0.012, 0.02, loc=(x, s * 0.486, 0.66), rot=(PI / 2, 0, 0), color=C["rivet"], segs=8, tone=0.0))
    P.append(kit.box("floor", (0.68, 0.96, 0.04), loc=(0, 0, 0.32), color=C["steel_dark"], tone=0.05))
    for s in (-1, 1):  # chassis: long channels, couplers, hooks
        P.append(kit.box("chassis", (0.05, 1.12, 0.05), loc=(s * 0.30, 0, 0.28), color=C["steel_dark"], tone=0.05))
        P.append(kit.box("coupler", (0.1, 0.14, 0.07), loc=(0, s * 0.6, 0.27), color=C["iron"], tone=0.05))
        P.append(kit.tube("hook", (0, s * 0.66, 0.27), (0, s * 0.74, 0.27), 0.02, C["iron"], segs=8))
    for y in (-0.42, 0.42):
        P.append(kit.box("xmember", (0.7, 0.06, 0.05), loc=(0, y, 0.28), color=C["steel_dark"], tone=0.05))
    for y in (-0.36, 0.36):  # axles, wheels with flanges and spokes, bearings
        P.append(kit.tube("axle", (-0.3, y, wr), (0.3, y, wr), 0.02, C["iron"], segs=8))
        for x in (-0.30, 0.30):
            side = 1 if x > 0 else -1
            P.append(kit.cyl_x("wheel", wr, 0.05, (x, y, wr), wheel_c, segs=32))
            P.append(kit.cyl_x("flange", wr + 0.012, 0.02, (x - 0.03 * side, y, wr), C["steel"], segs=32))
            P.append(kit.cyl_x("tread", wr + 0.005, 0.03, (x + 0.01 * side, y, wr), C["steel_dark"], segs=32, tone=0.0))
            for k in range(6):  # bolts on the outer face of each wheel
                a = 2 * PI * k / 6
                P.append(kit.cyl_x("wbolt", 0.008, 0.01, (x + 0.03 * side, y + 0.07 * math.cos(a), wr + 0.07 * math.sin(a)),
                                   C["bolt"], segs=6, tone=0.0))
            P.append(kit.cyl_x("hub", 0.035, 0.07, (x, y, wr), C["steel"], segs=8))
            for k in range(6):
                P.append(kit.box("spoke", (0.03, 0.02, 2 * wr - 0.04), loc=(x, y, wr), rot=(k * PI / 6, 0, 0),
                                 color=C["steel"], tone=0.0))
            P.append(kit.box("bearing", (0.05, 0.1, 0.1), loc=(side * 0.345, y, wr), color=C["iron"], tone=0.05))
    for s in (-1, 1):  # push handle uprights at the -Y end
        P.append(kit.tube("handle", (s * 0.2, -0.64, 0.28), (s * 0.2, -0.64, 0.98), 0.018, C["iron"], segs=8))
    P.append(kit.tube("handle_bar", (-0.2, -0.64, 0.98), (0.2, -0.64, 0.98), 0.02, C["iron"], segs=8))
    if ore:
        pal = [C["ore_coal"], C["ore_iron"], C["ore_copper"], C["ore_gold"], C["ore_quartz"], C["stone"]]
        for _ in range(44):
            r = rnd.uniform(0.05, 0.1)
            P.append(mk.stone("ore", (rnd.uniform(-0.26, 0.26), rnd.uniform(-0.4, 0.4), rnd.uniform(0.36, 0.62)),
                              (r, r * 0.8, r * 0.7), rnd, subdiv=1, jitter=0.25, color=rnd.choice(pal), tone=0.12))
    name = "cart_ore" if ore else "cart"
    return P, [mk.collider(f"{name}-col_0", (0.72, 1.0, 0.42), (0, 0, 0.51))], []


def lamp():
    rnd = random.Random(61)
    P = []
    centre = (0, 0.2, 0.40)
    P.append(mk.iron("lamp_plate", (0, -0.12, 0.17), (0.22, 0.04, 0.34), bev=0.01, tone=0.05))
    for dx in (-0.08, 0.08):
        for dz in (-0.12, 0.12):
            P.append(mk.bolt("plate_bolt", (dx, -0.095, 0.17 + dz), "y", r=0.012, depth=0.01))
    P.append(kit.tube("arm", (0, -0.10, 0.40), (0, 0.2, 0.40), 0.02, C["iron"], segs=8))
    for i in range(10):  # cage wires: meridians pole to pole
        phi = PI * i / 10
        pts = [(centre[0] + 0.1 * math.sin(t) * math.cos(phi), centre[1] + 0.1 * math.sin(t) * math.sin(phi),
                centre[2] + 0.1 * math.cos(t)) for t in [0.12 + k * (PI - 0.24) / 8 for k in range(9)]]
        P.append(kit.pipe("wire", pts, 0.004, C["iron_light"], segs=6))
    for th in (0.7, 2.44):  # cage rings
        ring = [(centre[0] + 0.1 * math.sin(th) * math.cos(2 * PI * k / 18),
                 centre[1] + 0.1 * math.sin(th) * math.sin(2 * PI * k / 18),
                 centre[2] + 0.1 * math.cos(th)) for k in range(19)]
        P.append(kit.pipe("ring", ring, 0.004, C["iron_light"], segs=6))
    P.append(mk.stone("bulb", centre, (0.055, 0.055, 0.06), rnd, subdiv=2, jitter=0.0, color=C["bulb"], tone=0.03))
    P.append(kit.cyl("socket", 0.03, 0.05, loc=(0, 0.2, 0.52), color=C["iron"], segs=8))
    loop = [(0.03 * math.cos(a), 0.2, 0.58 + 0.03 * math.sin(a)) for a in [k * 1.5 * PI / 11 for k in range(12)]]
    P.append(kit.pipe("hook", [(0, 0.2, 0.545)] + loop, 0.006, C["iron"], segs=6))
    return P, [], [kit.empty("light", centre)]


def cable():
    a = 2.35  # catenary: sags to 0 at the middle, 0.9 m up at the hooks (x = +-2)
    pts = [(x, 0.0, a * (math.cosh(x / a) - 1)) for x in [-2 + 4 * k / 24 for k in range(25)]]
    P = [kit.pipe("cable", pts, 0.012, C["cable"], segs=8, tone=0.0)]
    for s in (-1, 1):
        P.append(kit.cyl_x("insulator", 0.035, 0.1, (s * 2.06, 0, 0.9), C["steel_light"], segs=12))
        P.append(mk.iron("cplate", (s * 2.12, 0, 0.9), (0.04, 0.12, 0.2), tone=0.05))
        for dz in (-0.07, 0.07):
            P.append(mk.bolt("cbolt", (s * 2.14, 0, 0.9 + dz), "x", r=0.01, depth=0.01))
    return P, [], []


def ladder():
    P = []
    for s in (-1, 1):
        P.append(mk.wood("stile", (s * 0.25, 0, 2.5), (0.07, 0.05, 5.0), bev=0.012, tone=0.08))
    for k in range(16):
        z = 0.3 + 0.3 * k
        P.append(kit.cyl_x("rung", 0.018, 0.5, (0, 0, z), C["timber_light"], segs=10, tone=0.08))
        for s in (-1, 1):
            for dz in (-0.012, 0.012):
                P.append(mk.bolt("nail", (s * 0.25, -0.026, z + dz), "y", r=0.006, depth=0.02))
    for z in (0.8, 2.5, 4.2):
        P.append(mk.iron("bracket", (0, -0.07, z), (0.56, 0.1, 0.05), bev=0.004))
    return P, [], []


def run(name, builder, views):
    kit.reset()
    parts, cols, marks = builder()
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(mk.OUT, name + ".glb"), [obj] + cols + marks)
    for suffix, view, kw in views:
        kit.render(os.path.join(mk.SHOTS, f"{name}_{suffix}.png"), [obj], view=view, **kw)
    print(f"MINE {name}: {tris} tris, {len(cols)} colliders")
    return tris


def main():
    run("mine_portal", portal, [("front", (0, 1, 0.3), dict(size=1000, lens=40, margin=1.0)),
                                ("q34", (0.7, 1, 0.35), dict(size=900, lens=40, margin=1.0)),
                                ("sign", (0, 1, 0.1), dict(size=800, lens=60, target=((0, 0.3, 4.05), 1.0)))])
    run("mine_support", support, [("front", (0.3, 1, 0.3), dict(size=900, lens=50, margin=1.0)),
                                  ("q34", (0.8, 0.6, 0.5), dict(size=900, lens=50, margin=1.0)),
                                  ("low", (1.0, 0.5, 0.12), dict(size=900, lens=50, margin=1.0))])
    run("mine_support_old", lambda: support(old=True), [("front", (0.3, 1, 0.3), dict(size=900, lens=50, margin=1.0))])
    run("mine_rail", rail, [("q34", (0.8, -0.6, 0.6), dict(size=900, lens=50, margin=1.0)),
                            ("close", (0.5, -0.3, 0.4), dict(size=800, lens=60, target=((0, 0, 0.1), 0.6)))])
    run("mine_cart", lambda: cart(False), [("q34", (1, -0.7, 0.6), dict(size=900, lens=50, margin=1.1))])
    run("mine_cart_ore", lambda: cart(True), [("q34", (1, -0.7, 0.6), dict(size=900, lens=50, margin=1.1))])
    run("mine_lamp", lamp, [("front", (0.4, 1, 0.2), dict(size=800, lens=60, target=((0, 0.1, 0.3), 0.4)))])
    run("mine_cable", cable, [("side", (0, 1, 0.25), dict(size=900, lens=50, margin=1.0))])
    run("mine_ladder", ladder, [("front", (0.5, 1, 0.1), dict(size=900, lens=50, margin=1.0))])


if __name__ == "__main__":
    main()
