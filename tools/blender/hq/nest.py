"""Plague nest (V10 W4 Z3): a glowing red organic cluster on the ground.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/nest.py
Outputs: assets/models/zombies/plague_nest.glb and assets/models/_previews/plague_nest.png.

About 8k triangles, origin bottom-centre, about 3 m wide and 2 m tall. A dark ground membrane,
a lumpy red mound, pods around it, vein tendrils and roots, bone spikes and bright glowing
blisters. The "glow" is very bright red/orange palette colours (the game has no emissive). One
box collider. The nest HP, waves and town threat are in game_zombie/src/nests.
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

TAU = math.tau

C = {
    "membrane": "#2a0a10",
    "root": "#3d0d12",
    "vein": "#4a1020",
    "flesh_dark": "#5a1018",
    "flesh": "#7d1620",
    "flesh_red": "#a3262c",
    "bone": "#b9a48f",
    "glow_deep": "#c22a2a",
    "glow": "#ff5a3a",
    "glow_hot": "#ffb27a",
}


def lumpy_ico(name, radius, subdiv, color, seed, squash=1.0, amp=0.2):
    """Icosphere with sine lumps: an organic pod, blob or membrane. Faces stay flat-shaded."""
    rnd = random.Random(seed)
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=subdiv, radius=1.0)
    lumps = []
    for _ in range(4):
        ax = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1))).normalized()
        lumps.append((ax, rnd.uniform(1.5, 3.5), rnd.uniform(0, TAU), rnd.uniform(amp * 0.4, amp)))
    for v in bm.verts:
        d = v.co.normalized()
        k = 1.0
        for ax, f, ph, a in lumps:
            k += a * math.sin(f * d.dot(ax) * 3.0 + ph)
        v.co = Vector((d.x * radius * k, d.y * radius * k, d.z * radius * k * squash))
    return kit.bm_obj(name, bm, color, tone=0.08)


def ring_dir(i, count, rnd, tilt=0.0):
    """Outward direction for item i of count, with a little randomness and an upward tilt."""
    a = i * TAU / count + rnd.uniform(-0.25, 0.25)
    return Vector((math.cos(a), math.sin(a), tilt))


def build():
    rnd = random.Random(2077)
    objs = []

    # Ground membrane and a ring of flat roots spreading out from it.
    objs.append(kit.place(lumpy_ico("membrane", 1.55, 4, C["membrane"], 1, squash=0.12, amp=0.18), (0, 0, 0.03)))
    for i in range(7):
        d = ring_dir(i, 7, rnd, 0.0)
        p0 = d * 0.7 + Vector((0, 0, 0.06))
        p1 = d * 1.45 + Vector((rnd.uniform(-0.3, 0.3), rnd.uniform(-0.3, 0.3), 0.02))
        objs.append(kit.tube(f"root{i}", p0, p1, rnd.uniform(0.05, 0.09), C["root"], segs=8, r1=0.01))

    # The main mound: a few overlapping lumps of different reds.
    masses = [
        ((0.0, 0.0, 0.62), 0.85, C["flesh"], 0.95),
        ((0.35, 0.15, 0.85), 0.55, C["flesh_red"], 1.05),
        ((-0.3, -0.2, 0.9), 0.5, C["flesh_dark"], 1.1),
    ]
    for i, (loc, r, col, sq) in enumerate(masses):
        objs.append(kit.place(lumpy_ico(f"mass{i}", r, 4, col, 10 + i, squash=sq), loc))

    # Pods leaning around the mound, some almost on the ground.
    for i in range(8):
        a = i * TAU / 8 + rnd.uniform(-0.2, 0.2)
        dist = rnd.uniform(0.75, 1.15)
        r = rnd.uniform(0.26, 0.46)
        z = rnd.uniform(0.12, 0.45)
        col = (C["flesh"], C["flesh_red"], C["flesh_dark"])[i % 3]
        pod = lumpy_ico(f"pod{i}", r, 3, col, 20 + i, squash=rnd.uniform(0.7, 1.15))
        objs.append(kit.place(pod, (math.cos(a) * dist, math.sin(a) * dist, z)))

    # Vein tendrils crawling from the mound out over the ground.
    for i in range(6):
        d = ring_dir(i, 6, rnd, 0.0)
        side = Vector((-d.y, d.x, 0))
        pts = [
            d * 0.35 + Vector((0, 0, 0.45)),
            d * 0.75 + side * rnd.uniform(-0.15, 0.15) + Vector((0, 0, 0.22)),
            d * 1.1 + side * rnd.uniform(-0.2, 0.2) + Vector((0, 0, 0.08)),
            d * rnd.uniform(1.3, 1.6) + Vector((0, 0, 0.02)),
        ]
        objs.append(kit.pipe(f"tendril{i}", pts, rnd.uniform(0.04, 0.07), C["vein"], segs=8))

    # Bone spikes poking out of the mound.
    for i in range(10):
        d = ring_dir(i, 10, rnd, rnd.uniform(0.2, 0.9)).normalized()
        base = Vector((0, 0, 0.75)) + d * 0.55
        tip = base + d * rnd.uniform(0.25, 0.55)
        objs.append(kit.tube(f"spike{i}", base, tip, rnd.uniform(0.04, 0.07), C["bone"], segs=6, r1=0.0))

    # Glowing blisters on the mound: small bright spheres, the "emissive" look.
    for i in range(16):
        d = Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-0.2, 1))).normalized()
        at = Vector((0, 0, 0.85)) + d * rnd.uniform(0.55, 0.85)
        r = rnd.uniform(0.05, 0.13)
        col = (C["glow"], C["glow_hot"], C["glow_deep"])[i % 3]
        objs.append(kit.place(lumpy_ico(f"blister{i}", r, 2, col, 40 + i, amp=0.15), at))

    # A big glowing sac in the top of the mound.
    objs.append(kit.place(lumpy_ico("sac", 0.22, 3, C["glow"], 99, squash=1.2, amp=0.12), (0.1, -0.05, 1.25)))

    col = kit.box("collision-convcolonly", (2.6, 2.6, 1.8), loc=(0, 0, 0.9), color="#ffffff")
    return objs, col


def main():
    kit.reset()
    objs, col = build()
    obj = kit.join(objs, "plague_nest")
    # Origin bottom-centre: the lowest vertex (the ground membrane) sits exactly on z = 0.
    zmin = min(v.co.z for o in (obj, col) for v in o.data.vertices)
    for o in (obj, col):
        for v in o.data.vertices:
            v.co.z -= zmin
    tris = kit.atlas(obj)
    out = os.path.join(kit.MODELS_DIR, "zombies", "plague_nest.glb")
    kit.export_glb(out, [obj, col])
    kit.render(os.path.join(kit.PREVIEW_DIR, "plague_nest.png"), [obj], view=(0.8, -1, 0.55), size=900, lens=50, margin=0.9)
    print(f"NEST: {tris} tris -> {out}")


if __name__ == "__main__":
    main()
