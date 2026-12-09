"""Mine ore rocks (MINE-4B): seven ore rocks and a broken version of each.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/mine_ores.py
Outputs: assets/models/mine/mine_ore_<kind>.glb (whole, with a `rock-col_0` box) and
mine_ore_<kind>_broken.glb (no collider), previews assets/models/_previews/mine_ore_<kind>_*.png.
Origin bottom-centre, rock sits on z = 0, about 1.6 m wide and 0.9 m tall.
Shape: a lumpy icosphere (5120 faces) with the ore painted onto its faces, plus small grains,
blobs and crystals placed on the surface (the fine detail).
"""
import math
import os
import random
import sys

import bmesh
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bpy  # noqa: E402,F401
import kit  # noqa: E402
import mine_kit as mk  # noqa: E402
from mine_kit import C  # noqa: E402

SX, SY, SZ = 0.85, 0.7, 0.9
STONE_BASE = ("#6f6a62", "#837d72", "#5a5650")
# kind: (seed, base colours, ore colour rule key, grain list of (count, colour, r_min, r_max, squash), crystals)
ORES = {
    "coal": dict(seed=101, base=STONE_BASE, grains=[(44, "#1b1a19", 0.025, 0.05, 0.5)]),
    "copper": dict(seed=102, base=STONE_BASE, grains=[(26, "#c46a2c", 0.02, 0.035, 0.35),
                                                      (22, "#3f9c86", 0.04, 0.07, 0.4)]),
    "iron": dict(seed=103, base=("#7b5a48", "#6a4c3c", "#8a6852"),
                 grains=[(30, "#a04a2a", 0.03, 0.06, 0.6), (20, "#4e3426", 0.02, 0.03, 0.6)]),
    "silver": dict(seed=104, base=("#55585c", "#4a4d51", "#61656a"),
                   grains=[(40, "#e3e8ec", 0.012, 0.025, 0.4)]),
    "quartz": dict(seed=105, base=("#8e8a82", "#7d786f", "#9b968c"),
                   grains=[(30, "#dfe7ea", 0.02, 0.04, 0.6)], crystals=(10, 4, "#f2f6f7", 0.3, 0.55)),
    "gold": dict(seed=106, base=("#d9d4c7", "#cbc5b6", "#e4dfd3"),
                 grains=[(8, "#e6c35c", 0.02, 0.04, 0.5), (30, "#f0d070", 0.008, 0.015, 0.6)]),
    "gem": dict(seed=107, base=("#3a3640", "#2e2b34", "#463f4c"),
                grains=[(40, "#c9a6e0", 0.02, 0.03, 0.8)],
                crystals=(10, 3, ("#8a3bb0", "#b8334c"), 0.25, 0.5)),
}


def shade(p):
    """Stable 0..1 hash of a position: small per-area variation of the base rock."""
    return (math.sin(p.x * 91.7 + p.y * 37.3 + p.z * 53.1) * 43758.5453) % 1.0


def wave(p, f):
    return math.sin(f * p.x + 1.3 * math.sin(f * 0.7 * p.z)) + math.sin(f * 0.8 * p.y + 1.7 * p.z)


def base_color(kind, p):
    b = ORES[kind]["base"]
    h = shade(p)
    return b[0] if h < 0.5 else b[1] if h < 0.8 else b[2]


def ore_color(kind, p):
    """Ore rule per face (p = face centre). Returns a hex colour."""
    if kind == "coal" and abs(wave(p, 4.0)) < 0.22 and p.z > 0.1:
        return "#1f1d1c"  # black seams
    if kind == "copper" and p.z > 0.2 * SZ and copper_score(p) > CU_CUT[0]:
        return "#2f8a78" if copper_score(p) < CU_CUT[1] else "#3f9c86"  # malachite patches
    if kind == "iron":
        band = math.floor((p.z + 0.08 * math.sin(p.x * 5.0)) * 9.0) % 2
        return "#8a4a2e" if band == 0 else "#5e3a24"  # rust and brown bands
    if kind == "silver" and abs(wave(p, 3.2)) < 0.16:
        return "#d7dde2"  # silver veins
    if kind == "quartz" and abs(wave(p, 2.2)) < 0.10:
        return "#eef3f5"  # clear quartz veins
    if kind == "gold":
        if abs(gold_score(p)) < 0.07 and p.z > 0.05:
            return "#d9b24a"  # thin branching gold veins along the cracks
        return base_color(kind, p)
    return base_color(kind, p)


def copper_score(p):
    return wave(p, 2.5) + 0.6 * wave(p, 6.0)


def gold_score(p):
    return wave(p, 5.0) + 0.5 * wave(p, 11.0)


CU_CUT = [0.0, 0.0]  # filled per rock: patches cover ~30% of the faces, darker core top 10%


def rock_body(seed, sz, subdiv=5):
    """Lumpy icosphere, flattened on the bottom, scaled to the rock size. Returns the bmesh."""
    rnd = random.Random(seed)
    lumps = []
    for _ in range(5):
        ax = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1))).normalized()
        lumps.append((ax, rnd.uniform(1.2, 3.0), rnd.uniform(0, 6.28), rnd.uniform(0.06, 0.12)))
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=subdiv, radius=1.0)
    for v in bm.verts:
        d = v.co.normalized()
        k = 1.0 + rnd.uniform(-0.03, 0.03)
        for ax, f, ph, amp in lumps:
            k += amp * math.sin(f * d.dot(ax) * 4 + ph)
        p = d * k
        p = Vector((p.x * SX, p.y * SY, p.z * sz))
        v.co = Vector((p.x, p.y, max(p.z, 0.0)))
    flat = [f for f in bm.faces if all(v.co.z < 1e-6 for v in f.verts)]
    bmesh.ops.delete(bm, geom=flat, context="FACES")
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def paint(name, bm, color_fn):
    """Bake a bmesh to an object with one material slot per colour (atlas takes the colours)."""
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    slots = {}
    for poly in me.polygons:
        col = color_fn(poly.center)
        if col not in slots:
            slots[col] = len(slots)
            me.materials.append(kit.mat(col, 0.06))
        poly.material_index = slots[col]
    return kit._link(name, me)


def blob(name, center, r, color, rnd, squash=0.6, sub=2):
    """Small lumpy sphere (80 faces at sub 2, 320 at sub 3) for grains, nodules and chips."""
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=sub, radius=1.0)
    for v in bm.verts:
        s = Vector((r * (1 + rnd.uniform(-0.2, 0.2)), r * (1 + rnd.uniform(-0.2, 0.2)), r * squash))
        v.co = Vector((v.co.x * s.x, v.co.y * s.y, v.co.z * s.z))
    return kit.place(kit.bm_obj(name, bm, color, 0.05), center)


def crystal(name, base, direction, length, radius, color):
    """Six-sided prism with a pointed tip (18 triangles), grows from base along direction."""
    d = direction.normalized()
    ref = Vector((0, 0, 1)) if abs(d.z) < 0.9 else Vector((1, 0, 0))
    u = d.cross(ref).normalized()
    w = d.cross(u)
    ring = [math.tau * i / 6 for i in range(6)]
    low = [base + (u * math.cos(a) + w * math.sin(a)) * radius for a in ring]
    high = [base + d * length * 0.8 + (u * math.cos(a) + w * math.sin(a)) * radius * 0.7 for a in ring]
    verts = low + high + [base + d * length]
    faces = []
    for i in range(6):
        j = (i + 1) % 6
        faces.append((i, j, 6 + j, 6 + i))
        faces.append((6 + i, 6 + j, 12))
    return kit.mesh_obj(name, [tuple(v) for v in verts], faces, color, tone=0.04)


def surface_points(bm, rnd, count):
    """Random outward points on the upper rock (position, normal)."""
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    verts = [v for v in bm.verts if v.co.z > 0.15 * SZ]
    picks = rnd.sample(verts, min(count, len(verts)))
    return [(Vector(v.co), Vector(v.normal).normalized()) for v in picks]


def add_ore_extras(kind, bm, rnd, parts):
    ore = ORES[kind]
    surf = surface_points(bm, rnd, 400)
    k = 0
    for count, col, r0, r1, squash in ore["grains"]:
        for _ in range(count):
            p, n = surf[rnd.randrange(len(surf))]
            r = rnd.uniform(r0, r1)
            parts.append(blob(f"grain{k}", p + n * r * squash * 0.4, r, col, rnd, squash))
            k += 1
    if "crystals" in ore:
        clusters, per, cols, l0, l1 = ore["crystals"]
        for c in range(clusters):
            p, n = surf[rnd.randrange(len(surf))]
            for j in range(per):
                col = cols if isinstance(cols, str) else cols[rnd.randrange(2)]
                up = (n + Vector((0, 0, 0.6)) + Vector((rnd.uniform(-.3, .3), rnd.uniform(-.3, .3), 0))).normalized()
                length = rnd.uniform(l0, l1)
                base = p + Vector((rnd.uniform(-.06, .06), rnd.uniform(-.06, .06), 0)) - up * length * 0.25
                parts.append(crystal(f"crystal{c}_{j}", base, up, length, rnd.uniform(0.04, 0.07), col))
    return parts


def set_copper_cut(bm):
    """Patches cover about 30% of the upper faces (darker core on the top 10%)."""
    scores = sorted(copper_score(f.calc_center_median()) for f in bm.faces if f.calc_center_median().z > 0.2 * SZ)
    CU_CUT[0] = scores[int(len(scores) * 0.70)]
    CU_CUT[1] = scores[int(len(scores) * 0.90)]


def ore_rock(kind):
    rnd = random.Random(ORES[kind]["seed"] * 7 + 1)
    bm = rock_body(ORES[kind]["seed"], SZ, subdiv=6)
    if kind == "copper":
        set_copper_cut(bm)
    body = paint(f"mine_ore_{kind}", bm, lambda c: ore_color(kind, c))
    # surface samples need the shaped rock, so rebuild it for the sampling pass
    bm2 = rock_body(ORES[kind]["seed"], SZ, subdiv=6)
    if kind == "copper":
        set_copper_cut(bm2)
    parts = add_ore_extras(kind, bm2, rnd, [])
    bm2.free()
    return body, parts


def broken_rock(kind):
    """Same base, ore removed, 40% of the height, with six chips lying around it."""
    rnd = random.Random(ORES[kind]["seed"] * 7 + 2)
    bm = rock_body(ORES[kind]["seed"], SZ * 0.4)
    body = paint(f"mine_ore_{kind}_broken", bm, lambda c: base_color(kind, c))
    chips = []
    for i in range(6):
        a = i * math.tau / 6 + rnd.uniform(-0.3, 0.3)
        dist = rnd.uniform(0.75, 0.95)
        pos = Vector((math.cos(a) * dist, math.sin(a) * dist * 0.8, 0.0))
        chips.append(blob(f"chip{i}", pos, rnd.uniform(0.08, 0.14), base_color(kind, pos), rnd, 0.5, sub=3))
    return body, chips


def run(name, parts, cols, views):
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(mk.OUT, name + ".glb"), [obj] + cols)
    for suffix, view, kw in views:
        kit.render(os.path.join(mk.SHOTS, f"{name}_{suffix}.png"), [obj], view=view, **kw)
    print(f"MINE {name}: {tris} tris, {len(cols)} colliders")
    return tris


def build_ore(kind):
    kit.reset()
    body, parts = ore_rock(kind)
    col = mk.collider("rock-col_0", (1.6, 1.3, 1.0), (0, 0, 0.5))
    views = [("front", (0, 1, 0.35), dict(size=900, lens=50, margin=1.0)),
             ("q34", (0.8, 1, 0.5), dict(size=900, lens=50, margin=1.0))]
    run(f"mine_ore_{kind}", [body] + parts, [col], views)


def build_broken(kind):
    kit.reset()
    body, chips = broken_rock(kind)
    views = [("q34", (0.8, 1, 0.5), dict(size=900, lens=50, margin=1.0))]
    run(f"mine_ore_{kind}_broken", [body] + chips, [], views)


def main():
    for kind in ORES:
        build_ore(kind)
        build_broken(kind)


if __name__ == "__main__":
    main()
