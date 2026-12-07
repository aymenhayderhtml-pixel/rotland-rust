"""R97 character-overhaul previews: front, side, face close-up and hand close-up.

Run:
    flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/preview_r97.py -- --only=human_player

Writes small JPGs to docs/screenshots/r97/<name>_<view>.jpg (front, side, face, face34, hand).
No animation clips and no contact sheets, so it is fast enough to iterate on the body.
"""
import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS_DIR = os.path.abspath(os.path.join(HERE, ".."))
ROOT_DIR = os.path.abspath(os.path.join(TOOLS_DIR, "..", ".."))
sys.path.insert(0, TOOLS_DIR)
sys.path.insert(0, HERE)

import build_characters  # noqa: E402
import common  # noqa: E402
import humanoid  # noqa: E402
import palette  # noqa: E402

OUT_DIR = os.path.join(ROOT_DIR, "docs", "screenshots", "r97")

# view name -> (camera position, look-at target, lens angle degrees)
VIEWS = {
    "front": ((0.0, 3.2, 1.0), (0.0, 0.0, 0.90), 32),
    "side": ((3.2, 0.0, 1.0), (0.0, 0.0, 0.90), 32),
    "back": ((0.0, -3.2, 1.0), (0.0, 0.0, 0.90), 32),
    "face": ((0.0, 0.95, 1.68), (0.0, 0.0, 1.66), 30),
    "face34": ((0.55, 0.80, 1.74), (0.0, 0.0, 1.66), 30),
    "hand": ((0.92, 0.30, 1.42), (0.65, 0.0, 1.12), 26),
    "torso": ((0.7, 1.35, 1.35), (0.0, 0.0, 1.20), 34),
}


def _only_names():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    for arg in argv:
        if arg.startswith("--only="):
            return arg.split("=", 1)[1].split(",")
    return ["human_player"]


def _camera(scene, pos, target, angle):
    cam = scene.camera
    if cam is None:
        cam_data = bpy.data.cameras.new("R97Camera")
        cam = bpy.data.objects.new("R97Camera", cam_data)
        scene.collection.objects.link(cam)
        scene.camera = cam
    cam.data.angle = math.radians(angle)
    cam.location = Vector(pos)
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()


def _render(scene, name, view):
    pos, target, angle = VIEWS[view]
    _camera(scene, pos, target, angle)
    scene.render.resolution_x = 800
    scene.render.resolution_y = 800
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "JPEG"
    scene.render.image_settings.quality = 88
    scene.view_settings.view_transform = "Standard"
    path = os.path.join(OUT_DIR, f"{name}_{view}.jpg")
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    print(f"R97 preview {name} {view} -> {path}")


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    wanted = set(_only_names())
    variants = [v for v in build_characters.VARIANTS if v["name"] in wanted]
    for variant in variants:
        common.reset_scene()
        palette.write_palette_png()
        palette.write_palette_png_b()
        palette.write_palette_png_c()
        arm_obj, mesh_obj = humanoid.build_humanoid(variant)
        scene = bpy.context.scene

        # Neutral studio light, same look as the normal rest preview.
        sun_data = bpy.data.lights.new("R97Sun", "SUN")
        sun_data.energy = 3.5
        sun = bpy.data.objects.new("R97Sun", sun_data)
        scene.collection.objects.link(sun)
        sun.rotation_euler = (math.radians(55), 0.0, math.radians(135))
        common._setup_workbench(scene)

        for view in VIEWS:
            _render(scene, variant["name"], view)
        print(f"R97 {variant['name']}: {len(mesh_obj.data.polygons)} triangles")


if __name__ == "__main__":
    main()
