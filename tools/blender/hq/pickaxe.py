"""pickaxe (MINE-4B): a mine pickaxe for the weapon slot, same conventions as double_spear.py.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/pickaxe.py
Output: assets/models/weapons/pickaxe.glb (origin = grip centre, +Y along the handle, head at the top),
icon assets/icons/pickaxe.png (128 px), previews assets/models/_previews/pickaxe_*.png.
Shape: faceted ash handle with grain strips, leather wrap at the grip, steel eye ring and wedge,
a pointed pick on +X and a flat chisel on -X.
"""
import math
import os
import sys

import bpy  # noqa: E402,F401
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

OUT = os.path.join(kit.MODELS_DIR, "weapons", "pickaxe.glb")
ICON = os.path.join(kit.ROOT, "assets", "icons", "pickaxe.png")
SHOTS = kit.PREVIEW_DIR

WOOD, WOOD_DARK, WOOD_LIGHT = "#8a6440", "#6b4a2e", "#a07a50"
LEATHER, LEATHER_DARK = "#5a3a24", "#3c2618"
STEEL, STEEL_DARK, STEEL_LIGHT = "#8d9296", "#5f6368", "#c3c7cb"
PI = math.pi
HEAD_Y = 0.75


def handle():
    parts = [kit.cyl("handle", 0.022, 0.80, loc=(0, 0.35, 0), rot=(PI / 2, 0, 0), color=WOOD,
                     segs=16, tone=0.1)]
    # grain: thin darker and lighter strips along the wood (faceted, not textured)
    for i in range(6):
        a = i * PI / 3 + 0.2
        x, z = 0.0235 * math.cos(a), 0.0235 * math.sin(a)
        parts.append(kit.box("grain", (0.004, 0.70, 0.004), loc=(x, 0.40, z),
                             color=WOOD_DARK if i % 2 else WOOD_LIGHT, tone=0.0))
    # knot on the shaft
    parts.append(kit.cyl("knot", 0.0055, 0.012, loc=(0.0, 0.52, 0.0225), rot=(PI / 2, 0, 0),
                         color=WOOD_DARK, segs=8, tone=0.0))
    return parts


def leather_grip():
    parts = [kit.cyl("grip", 0.0245, 0.17, loc=(0, 0.075, 0), rot=(PI / 2, 0, 0), color=LEATHER,
                     segs=16, tone=0.06)]
    for i in range(12):  # raised wraps, alternating dark
        y = 0.005 + i * 0.0135
        parts.append(kit.cyl("wrap", 0.0262, 0.008, loc=(0, y, 0), rot=(PI / 2, 0, 0),
                             color=LEATHER_DARK if i % 2 else LEATHER, segs=16, tone=0.04))
    return parts


def taper(name, base, tip, w, color):
    """Four-sided pyramid from a square base (centre, width) to a point."""
    d = (tip - base).normalized()
    ref = Vector((0, 0, 1)) if abs(d.z) < 0.9 else Vector((1, 0, 0))
    u = d.cross(ref).normalized() * w
    v = d.cross(u).normalized() * w
    verts = [base + u + v, base - u + v, base - u - v, base + u - v, tip]
    faces = [(0, 1, 2, 3), (0, 4, 1), (1, 4, 2), (2, 4, 3), (3, 4, 0)]
    return kit.mesh_obj(name, [tuple(p) for p in verts], faces, color, tone=0.05)


def head():
    parts = []
    # eye: steel wedge the handle goes through, with a ring around the handle
    parts.append(kit.box("wedge", (0.05, 0.05, 0.09), loc=(0, HEAD_Y, 0), color=STEEL_DARK, bev=0.004, tone=0.04))
    parts.append(kit.cyl("eye_ring", 0.032, 0.03, loc=(0, HEAD_Y - 0.03, 0), rot=(PI / 2, 0, 0),
                         color=STEEL, segs=16, tone=0.03))
    parts.append(kit.cyl("eye_ring_in", 0.024, 0.034, loc=(0, HEAD_Y - 0.03, 0), rot=(PI / 2, 0, 0),
                         color=STEEL_DARK, segs=16, tone=0.0))
    # arm: a steel bar that bends down at both ends (the classic pick curve), thick at the eye
    pts = []
    for i in range(13):
        t = i / 12 * 2 - 1  # -1 .. 1
        pts.append(Vector((0.24 * t, HEAD_Y, -0.02 - 0.06 * t * t)))
    parts.append(kit.pipe("arm", pts, 0.018, STEEL, segs=10, tone=0.04))
    # pick point on +X, bending down with the arm
    tip_base, tip = Vector((0.20, HEAD_Y, -0.08)), Vector((0.36, HEAD_Y, -0.13))
    parts.append(taper("pick", tip_base, tip, 0.022, STEEL_LIGHT))
    parts.append(kit.box("pick_root", (0.06, 0.04, 0.05), loc=(0.20, HEAD_Y, -0.08), color=STEEL_DARK,
                         bev=0.005, tone=0.03))
    # flat chisel on -X: a wide blade with a bright edge
    parts.append(kit.box("chisel", (0.05, 0.035, 0.07), loc=(-0.23, HEAD_Y, -0.07), color=STEEL,
                         bev=0.005, tone=0.03))
    parts.append(kit.box("chisel_edge", (0.014, 0.04, 0.074), loc=(-0.26, HEAD_Y, -0.07), color=STEEL_LIGHT,
                         bev=0.002, tone=0.02))
    # rivets on the eye
    for z in (-0.045, 0.045):
        parts.append(kit.cyl("rivet", 0.0055, 0.008, loc=(0, HEAD_Y, z), rot=(0, PI / 2, 0), color=STEEL_LIGHT,
                             segs=8, tone=0.0))
    return parts


def build():
    return handle() + leather_grip() + head()


def icon(obj):
    scene = bpy.context.scene
    obj.rotation_euler = (0, 0, 0)
    pivot = bpy.data.objects.new("pivot", None)
    scene.collection.objects.link(pivot)
    obj.parent = pivot
    pivot.rotation_euler = (math.radians(40), 0, 0)
    bpy.context.view_layer.update()
    kit.render(ICON, [obj], view=(1.0, 0.0, 0.0), size=128, lens=60, margin=0.72)
    scene.render.film_transparent = True
    bpy.ops.render.render(write_still=True)
    scene.render.film_transparent = False
    obj.parent = None


def main():
    kit.reset()
    obj = kit.join(build(), "pickaxe")
    tris = kit.atlas(obj)
    kit.export_glb(OUT, [obj])
    kit.render(os.path.join(SHOTS, "pickaxe_front.png"), [obj], view=(1.0, 0.0, 0.1), size=1000, lens=50, margin=1.1)
    kit.render(os.path.join(SHOTS, "pickaxe_head.png"), [obj], view=(0.8, 0.5, 0.3), size=900, lens=60,
               margin=1.0, target=((0, HEAD_Y, -0.02), 0.32))
    icon(obj)
    print(f"PICKAXE: {tris} tris")


if __name__ == "__main__":
    main()
