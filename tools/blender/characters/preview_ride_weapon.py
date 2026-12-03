"""Picture script for the R53-04 saddle upper-body clips (preview only, writes no game file).

Builds the player, lays each upper clip over the seated riding pose (poses_ride.SEAT for legs and hips),
and renders 4 frames per clip (start, 1/3, 2/3, end) from the side and from 3/4 view into
/tmp/r53-pics/poses/. A thin wireframe barrel (radius 0.25 m, the horse barrel half-width) marks the horse
so arms and elbows can be checked against it. Not in the GLB.

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/preview_ride_weapon.py
"""
import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS_DIR = os.path.abspath(os.path.join(HERE, ".."))
sys.path.insert(0, TOOLS_DIR)
sys.path.insert(0, HERE)

import build_characters as bc  # noqa: E402
import common  # noqa: E402
import humanoid  # noqa: E402
import palette  # noqa: E402
import poses_ride  # noqa: E402
import poses_ride_weapon  # noqa: E402

OUT_DIR = "/tmp/r53-pics/poses"
BARREL_RADIUS_M = 0.25  # new: DECISIONS 2026-12-02 (R52-04: horse barrel half-width at knee height, preview only)
SIZE = 420
HIPS_Z = 0.45  # new: DECISIONS 2026-12-02 (preview: seated hips joint height above the feet, R52-04 notes)


def composite(clip):
    """The clip's upper-body keys on top of the seated riding pose (legs and hips from SEAT)."""
    frames = {t: {**poses_ride.SEAT, **pose} for t, pose in clip["frames"].items()}
    return {"length": clip["length"], "loop": clip["loop"], "export_fps": clip["export_fps"], "frames": frames}


def add_barrel(scene):
    """Wireframe cylinder under the seated hips: the horse barrel, for clearance checks."""
    mesh = bpy.data.meshes.new("HorseBarrelPreview")
    obj = bpy.data.objects.new("HorseBarrelPreview", mesh)
    scene.collection.objects.link(obj)
    import bmesh

    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=24,
                          radius1=BARREL_RADIUS_M, radius2=BARREL_RADIUS_M, depth=0.5)
    bm.to_mesh(mesh)
    bm.free()
    obj.location = (0.0, 0.0, HIPS_Z - 0.25)
    obj.display_type = "WIRE"
    return obj


def side_camera(scene, cam):
    """Camera on the rider's right side (+X), looking across the body."""
    target = Vector((0.0, -0.05, HIPS_Z - 0.2))
    cam.location = Vector((3.2, -0.05, HIPS_Z - 0.2))
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()


def front_camera(scene, cam):
    """Camera in front of the rider (+Y is forward in this rig), looking back at the chest."""
    target = Vector((0.0, -0.05, HIPS_Z - 0.2))
    cam.location = Vector((0.0, 3.2, HIPS_Z - 0.2))
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()


def render(scene, path):
    scene.render.filepath = path
    bpy.context.view_layer.update()
    bpy.ops.render.render(write_still=True)


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    variant = next(v for v in bc.VARIANTS if v["name"] == "human_player")
    bc._register_extra_roles(variant)
    common.reset_scene()
    palette.write_palette_png()
    palette.write_palette_png_b()
    palette.write_palette_png_c()
    arm_obj, _mesh_obj = humanoid.build_humanoid(variant)

    scene = bpy.context.scene
    scene.render.resolution_x = SIZE
    scene.render.resolution_y = SIZE
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "Standard"
    common._setup_workbench(scene)
    cam = bc.setup_character_camera(scene, target_z=0.55, cam_dist_mult=1.15)
    add_barrel(scene)

    cam_34 = (cam.location.copy(), cam.rotation_euler.copy())
    for name, clip in poses_ride_weapon.CLIPS.items():
        comp = composite(clip)
        bc.apply_pose_keyframes(arm_obj, name, comp, variant.get("posture"))
        length = clip["length"]
        for i, t in enumerate([0.0, length / 3.0, 2.0 * length / 3.0, length]):
            scene.frame_set(bc.frame_for_time(comp, t))
            bpy.context.view_layer.update()
            # 3/4 view (the camera set up by setup_character_camera)
            cam.location, cam.rotation_euler = cam_34[0].copy(), cam_34[1].copy()
            render(scene, os.path.join(OUT_DIR, f"{name}_{i}_34.png"))
            # side view
            side_camera(scene, cam)
            render(scene, os.path.join(OUT_DIR, f"{name}_{i}_side.png"))
            # front view (from the rider's front, the sight line)
            front_camera(scene, cam)
            render(scene, os.path.join(OUT_DIR, f"{name}_{i}_front.png"))
        print(f"Preview done: {name}")


if __name__ == "__main__":
    main()
