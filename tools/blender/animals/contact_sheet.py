"""Two-row close-up animal sheet (ANIMALS-2): row 1 side profile, row 2 3/4 view, one column per animal.

Run: blender -b --python tools/blender/animals/contact_sheet.py -- <out.png> <name> [<name> ...]
Each name is assets/models/animals/<name>.glb, shown at rest pose, framed tight in its own cell.
"""
import math
import os
import sys
import tempfile

import bpy
import numpy as np
from mathutils import Vector

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
ANIMALS = os.path.join(REPO, "assets", "models", "animals")
CELL_W, CELL_H = 600, 450
VIEWS = (("side", 90.0, 4.0), ("3q", 35.0, 14.0))  # (name, azimuth from front, elevation) in degrees


def _scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x, sc.render.resolution_y = CELL_W, CELL_H
    sc.render.film_transparent = False
    sc.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("w")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.78, 0.80, 0.82, 1.0)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.9
    sc.world = world
    for rot, power in (((math.radians(50), 0, math.radians(30)), 3.5), ((math.radians(70), 0, math.radians(-140)), 1.2)):
        sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
        sun.data.energy = power
        sun.rotation_euler = rot
        sc.collection.objects.link(sun)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type = "ORTHO"
    sc.collection.objects.link(cam)
    sc.camera = cam
    return sc, cam


def _load(name):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(ANIMALS, name + ".glb"))
    objs = [o for o in bpy.data.objects if o not in before]
    for o in objs:
        if o.type == "MESH" and o.name.startswith("Icosphere"):  # glTF bone display shape
            o.hide_render = True
    objs = [o for o in objs if not o.hide_render]
    for o in objs:
        if o.type == "ARMATURE":
            if o.animation_data:
                o.animation_data.action = None
            for pb in o.pose.bones:
                pb.location, pb.rotation_quaternion, pb.scale = (0, 0, 0), (1, 0, 0, 0), (1, 1, 1)
    bpy.context.view_layer.update()
    return objs


def _bounds(objs):
    deps = bpy.context.evaluated_depsgraph_get()
    pts = []
    for o in objs:
        if o.type == "MESH":
            ev = o.evaluated_get(deps)
            pts += [ev.matrix_world @ v.co for v in ev.to_mesh().vertices]
    lo = Vector([min(p[i] for p in pts) for i in range(3)])
    hi = Vector([max(p[i] for p in pts) for i in range(3)])
    return lo, hi


def _shoot(sc, cam, lo, hi, az, el, path):
    centre = (lo + hi) / 2
    a, e = math.radians(az), math.radians(el)
    # glTF import turns +Y-forward models to face -Y; the camera orbits from the front (-Y)
    d = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
    cam.location = centre + d * 20.0
    cam.rotation_euler = (centre - cam.location).to_track_quat("-Z", "Y").to_euler()
    size = hi - lo
    cam.data.ortho_scale = max(size.x, size.y, size.z * CELL_W / CELL_H) * 1.15
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    img = bpy.data.images.load(path)
    px = np.array(img.pixels[:], dtype=np.float32).reshape(CELL_H, CELL_W, 4)
    bpy.data.images.remove(img)
    return px


def main():
    argv = sys.argv[sys.argv.index("--") + 1:]
    out, names = os.path.abspath(argv[0]), argv[1:]
    tmp = tempfile.mkdtemp(dir=os.environ.get("ROTLAND_TMP"))
    rows = {v[0]: [] for v in VIEWS}
    for name in names:
        sc, cam = _scene()
        objs = _load(name)
        lo, hi = _bounds(objs)
        for view, az, el in VIEWS:
            rows[view].append(_shoot(sc, cam, lo, hi, az, el, os.path.join(tmp, f"{name}_{view}.png")))
        print(f"SHEET {name}: {hi.z - lo.z:.2f} m tall")
    grid = np.vstack([np.hstack(rows[v[0]]) for v in reversed(VIEWS)])  # pixel rows start at the bottom
    img = bpy.data.images.new("sheet", width=grid.shape[1], height=grid.shape[0])
    img.pixels.foreach_set(grid.ravel())
    img.filepath_raw = out
    img.file_format = "PNG"
    img.save()
    print(f"SHEET -> {out}")


if __name__ == "__main__":
    main()
