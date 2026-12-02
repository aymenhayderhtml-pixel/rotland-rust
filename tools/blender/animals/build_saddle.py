"""Builds the western saddle as a static model: assets/models/animals/horse_saddle.glb (R52-03).

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_saddle.py
The glb has one root node `horse_saddle` (an empty) with one mesh node per part (see saddle_mesh.py).
No skin, no armature, no animation: the game draws it at the horse's `saddle` joint (R52-07).
Units are metres; the origin is the saddle joint. FPS does not apply (one static frame).
Previews go to assets/models/_previews: horse_saddle_side.png, _front.png, _back.png and _closeup.png.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402

import common  # noqa: E402
import saddle_mesh  # noqa: E402

NAME = "horse_saddle"
OUT_GLB = os.path.join(common.MODELS_DIR, "animals", NAME + ".glb")
# Views: the horse faces +Y, so `front` looks from the head side (+Y) and `back` from the tail side (-Y).
VIEWS = {
    "side": (1.0, 0.0, 0.25),
    "front": (0.0, 1.0, 0.25),
    "back": (0.0, -1.0, 0.25),
}
CLOSEUP_PARTS = ("pommel", "horn", "stirrup_iron_L", "stirrup_leather_L")
CLOSEUP_VIEW = (0.8, 0.5, 0.4)  # from the front right and above, so the pommel and the stirrup both show


def _bounds(parts):
    """Min and max corner over every part, in model metres (Blender Z up)."""
    lo = [1e9, 1e9, 1e9]
    hi = [-1e9, -1e9, -1e9]
    for _, bm in parts:
        for v in bm.verts:
            for k in range(3):
                lo[k] = min(lo[k], v.co[k])
                hi[k] = max(hi[k], v.co[k])
    return lo, hi


def _copies(parts, labels=None):
    """Copies for preview only; the originals are kept for the export (the merge frees its inputs)."""
    return [bm.copy() for label, bm in parts if labels is None or label in labels]


def _render_previews(parts):
    os.makedirs(common.PREVIEW_DIR, exist_ok=True)
    for view_name, direction in VIEWS.items():
        whole = common._to_object(common.combine(_copies(parts)), NAME + "_preview", painted=True)
        common.render_preview(NAME + "_" + view_name, whole, view=direction)
        common._remove_objects([whole])
    close = common._to_object(common.combine(_copies(parts, CLOSEUP_PARTS)), NAME + "_closeup_obj", painted=True)
    _render_closeup(close)
    common._remove_objects([close])


def _render_closeup(obj):
    """Tight picture of the pommel and stirrup. common.render_preview never frames closer than 0.5 m,
    so this one sets its own camera distance from the object's size."""
    corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
    lo = Vector([min(c[k] for c in corners) for k in range(3)])
    hi = Vector([max(c[k] for c in corners) for k in range(3)])
    center = (lo + hi) / 2
    radius = (hi - lo).length / 2
    scene = bpy.context.scene
    cam_data = bpy.data.cameras.new("CloseCam")
    cam_data.angle = math.radians(40)
    cam = bpy.data.objects.new("CloseCam", cam_data)
    scene.collection.objects.link(cam)
    direction = Vector(CLOSEUP_VIEW).normalized()
    cam.location = center + direction * (radius / math.sin(cam_data.angle / 2) * 1.1)
    cam.rotation_euler = (center - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    os.makedirs(common.PREVIEW_DIR, exist_ok=True)
    scene.render.resolution_x = common.PREVIEW_SIZE
    scene.render.resolution_y = common.PREVIEW_SIZE
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.film_transparent = False
    scene.view_settings.view_transform = "Standard"
    scene.render.filepath = os.path.join(common.PREVIEW_DIR, NAME + "_closeup.png")
    common._setup_workbench(scene)
    bpy.ops.render.render(write_still=True)
    common._remove_objects([cam])
    print("preview horse_saddle_closeup -> " + scene.render.filepath)


def _export(parts):
    root = bpy.data.objects.new(NAME, None)
    root.empty_display_type = "PLAIN_AXES"
    root.empty_display_size = 0.1
    bpy.context.scene.collection.objects.link(root)
    objs = [root]
    for label, bm in parts:
        obj = common._to_object(bm, NAME + "_" + label, painted=True)
        obj.parent = root
        objs.append(obj)
    os.makedirs(os.path.dirname(OUT_GLB), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for obj in objs:
        obj.select_set(True)
    bpy.ops.export_scene.gltf(filepath=OUT_GLB, export_format="GLB", use_selection=True,
                              export_yup=True, export_apply=True)
    return len(objs) - 1


def main():
    common.reset_scene()
    parts = saddle_mesh.build_parts()
    tris = sum(len(bm.faces) for _, bm in parts)
    lo, hi = _bounds(parts)
    print(f"SADDLE parts={len(parts)} tris={tris} (budget 1500-2500)")
    print(f"SADDLE bounds x {lo[0]:.3f}..{hi[0]:.3f} (width {hi[0] - lo[0]:.3f}), "
          f"y {lo[1]:.3f}..{hi[1]:.3f} (length {hi[1] - lo[1]:.3f}), "
          f"z {lo[2]:.3f}..{hi[2]:.3f} (height {hi[2] - lo[2]:.3f})")
    _render_previews(parts)
    nodes = _export(parts)
    print(f"SADDLE exported {nodes} mesh nodes under root `{NAME}` -> {OUT_GLB}")


if __name__ == "__main__":
    main()
