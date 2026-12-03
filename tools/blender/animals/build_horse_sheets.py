"""Picture sheets for build_horse.py (R54-04: moved unchanged from build_horse.py).

Also holds the scene and camera helpers the checks and sheets share, so there is no import cycle.
"""
import math
import os
import shutil
import subprocess
import tempfile

import bpy
from mathutils import Vector
import common  # noqa: E402
import horse_mesh  # noqa: E402
import horse_rig  # noqa: E402

FPS = 60


PIC_DIR = "/tmp/r51-pics"


FRAME_W = 480


FRAME_H = 440


def _setup_scene():
    scene = bpy.context.scene
    scene.render.fps = FPS
    scene.render.fps_base = 1.0
    scene.view_settings.view_transform = "Standard"
    cam_data = bpy.data.cameras.new("HorseCamera")
    cam_data.angle = math.radians(36)
    cam = bpy.data.objects.new("HorseCamera", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam

    sun_data = bpy.data.lights.new("HorseSun", "SUN")
    sun_data.energy = 3.0
    sun = bpy.data.objects.new("HorseSun", sun_data)
    scene.collection.objects.link(sun)
    sun.rotation_euler = (math.radians(52), 0.0, math.radians(135))

    fill_data = bpy.data.lights.new("HorseFill", "SUN")
    fill_data.energy = 1.3
    fill = bpy.data.objects.new("HorseFill", fill_data)
    scene.collection.objects.link(fill)
    fill.rotation_euler = (math.radians(40), 0.0, math.radians(-50))
    return scene


def _aim_camera(target, direction, distance, up_axis="Y"):
    cam = bpy.context.scene.camera
    dir_n = Vector(direction).normalized()
    cam.location = Vector(target) + dir_n * distance
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", up_axis).to_euler()


def _render_view(path, width, height):
    scene = bpy.context.scene
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    common._setup_workbench(scene)
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


def _rest_all(arm_obj):
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)


def _set_pose(arm_obj, pose):
    _rest_all(arm_obj)
    for pb in arm_obj.pose.bones:
        if pb.name in pose:
            pb.rotation_mode = "XYZ"
            pb.rotation_euler = tuple(math.radians(a) for a in pose[pb.name])
    bpy.context.view_layer.update()


def _render_views_sheet(arm_obj, center):
    """Render front, back, side, and top views of bay horse with full hooves in frame."""
    _set_pose(arm_obj, {})
    temp_dir = tempfile.mkdtemp(prefix="horse_views_")
    try:
        shots = [
            ("front", Vector((0.0, 0.35, 0.96)), (0.0, 1.0, 0.03), 4.05, "Y"),
            ("back", Vector((0.0, -0.35, 0.96)), (0.0, -1.0, 0.03), 4.05, "Y"),
            ("side", center, (1.0, 0.0, 0.03), 4.25, "Y"),
            ("top", Vector((0.0, 0.12, 1.15)), (0.0, -0.02, 1.0), 4.55, "Y"),
        ]
        paths = []
        for label, tgt, dir_v, dist, up_a in shots:
            _aim_camera(tgt, dir_v, dist, up_axis=up_a)
            sp = os.path.join(temp_dir, f"{label}.png")
            _render_view(sp, 520, 480)
            paths.append(sp)
        out_views = os.path.join(PIC_DIR, "horse_views.jpg")
        pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
        subprocess.run(
            ["python3", pic_sheet, out_views, *shots_paths(paths), "--cols", "2", "--width", "520"],
            check=True,
        )
    finally:
        shutil.rmtree(temp_dir, ignore_errors=True)


def shots_paths(paths):
    return paths


def _render_bend_sheet(arm_obj, mesh_obj):
    """Render bend poses (knees/hocks 60 deg + graze + turn, spine +/-15 deg) + join close-ups."""
    graze_bend = {
        "upper_FL": (22.0, 0.0, 0.0),
        "lower_FL": (-60.0, 0.0, 0.0),
        "paw_FL": (-15.0, 0.0, 0.0),
        "upper_FR": (22.0, 0.0, 0.0),
        "lower_FR": (-60.0, 0.0, 0.0),
        "paw_FR": (-15.0, 0.0, 0.0),
        "upper_BL": (-18.0, 0.0, 0.0),
        "lower_BL": (60.0, 0.0, 0.0),
        "paw_BL": (10.0, 0.0, 0.0),
        "upper_BR": (-18.0, 0.0, 0.0),
        "lower_BR": (60.0, 0.0, 0.0),
        "paw_BR": (10.0, 0.0, 0.0),
        "neck": (-92.0, 0.0, 0.0),
        "head": (48.0, 0.0, 26.0),
    }
    _set_pose(arm_obj, graze_bend)
    eval_obj = mesh_obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    eval_mesh = eval_obj.to_mesh()
    try:
        bend_min_z = min((mesh_obj.matrix_world @ v.co).z for v in eval_mesh.vertices)
    finally:
        eval_obj.to_mesh_clear()
    print(f"HORSE BEND lowest z: {bend_min_z:.3f} m")

    temp_dir = tempfile.mkdtemp(prefix="horse_bend_")
    try:
        shot_specs = [
            ("01_bend_side_R", graze_bend, Vector((0.0, 0.05, 0.90)), (1.0, 0.0, 0.04), 3.95),
            ("02_bend_3q_front", graze_bend, Vector((0.0, 0.10, 0.92)), (0.90, 1.05, 0.30), 3.85),
            ("03_spine_plus15", {"spine": (15.0, 0.0, 0.0), "chest": (15.0, 0.0, 0.0)}, Vector((0.0, 0.12, 1.18)), (0.95, 0.40, 0.10), 4.55),
            ("04_spine_minus15", {"spine": (-15.0, 0.0, 0.0), "chest": (-15.0, 0.0, 0.0)}, Vector((0.0, 0.05, 0.92)), (-0.95, 0.40, 0.10), 4.10),
            ("05_shoulder_R", graze_bend, Vector((0.0, 0.22, 1.18)), (1.0, 0.20, 0.12), 1.65),
            ("06_shoulder_L", graze_bend, Vector((0.0, 0.22, 1.18)), (-1.0, 0.20, 0.12), 1.65),
            ("07_belly_join", graze_bend, Vector((0.0, 0.05, 0.90)), (0.92, -0.10, -0.55), 1.75),
            ("08_withers_mane", graze_bend, Vector((0.05, 0.46, 1.38)), (0.85, 0.45, 0.50), 1.65),
            ("09_hip_join", graze_bend, Vector((0.0, -0.46, 1.12)), (-0.95, -0.35, 0.18), 1.85),
        ]
        paths = []
        for label, pose, tgt, dir_v, dist in shot_specs:
            _set_pose(arm_obj, pose)
            _aim_camera(tgt, dir_v, dist)
            sp = os.path.join(temp_dir, f"{label}.png")
            _render_view(sp, 500, 420)
            paths.append(sp)
        out_bend = os.path.join(PIC_DIR, "horse_bend.jpg")
        pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
        subprocess.run(
            ["python3", pic_sheet, out_bend, *paths, "--cols", "3", "--width", "500"],
            check=True,
        )
    finally:
        shutil.rmtree(temp_dir, ignore_errors=True)
        _set_pose(arm_obj, {})


def _render_spine_sheet(arm_obj):
    """Render the back from the side with hips/spine and spine/chest each bent +/-3, 6, 9 deg."""
    temp_dir = tempfile.mkdtemp(prefix="horse_spine_")
    try:
        paths = []
        for idx, deg in enumerate((-9, -6, -3, 3, 6, 9)):
            _set_pose(arm_obj, {"spine": (float(deg), 0.0, 0.0), "chest": (float(deg), 0.0, 0.0)})
            _aim_camera(Vector((0.0, 0.00, 1.24)), (1.0, 0.0, 0.06), 2.55)
            label = f"{idx:02d}_bend_{'plus' if deg > 0 else 'minus'}{abs(deg)}"
            sp = os.path.join(temp_dir, f"{label}.png")
            _render_view(sp, 540, 400)
            paths.append(sp)
        out_spine = os.path.join(PIC_DIR, "horse_spine.jpg")
        pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
        subprocess.run(
            ["python3", pic_sheet, out_spine, *paths, "--cols", "3", "--width", "540"],
            check=True,
        )
    finally:
        shutil.rmtree(temp_dir, ignore_errors=True)
        _set_pose(arm_obj, {})


def _render_close_sheet(bay_arm, dapple_arm):
    """Render close-ups: head side/front, chest side/front, dapple rump, and tail."""
    temp_dir = tempfile.mkdtemp(prefix="horse_close_")
    try:
        # Hide dapple while shooting bay close-ups
        for o in bpy.data.objects:
            if "dapple" in o.name:
                o.hide_render = True
        _set_pose(bay_arm, {})
        bay_shots = [
            ("01_head_side", Vector((0.0, 0.96, 1.56)), (1.0, 0.10, 0.05), 1.20),
            ("02_head_front", Vector((0.0, 0.98, 1.54)), (0.10, 1.0, 0.08), 1.10),
            ("03_chest_side", Vector((0.0, 0.42, 1.06)), (1.0, 0.12, 0.04), 1.45),
            ("04_chest_front", Vector((0.0, 0.46, 1.04)), (0.10, 1.0, 0.02), 1.35),
            ("06_tail_close", Vector((0.0, -0.95, 1.00)), (0.75, -0.85, 0.12), 1.45),
        ]
        paths = {}
        for label, tgt, dir_v, dist in bay_shots:
            _aim_camera(tgt, dir_v, dist)
            sp = os.path.join(temp_dir, f"{label}.png")
            _render_view(sp, 500, 440)
            paths[label] = sp

        # Swap visibility for dapple rump close-up
        for o in bpy.data.objects:
            if "bay" in o.name:
                o.hide_render = True
            elif "dapple" in o.name:
                o.hide_render = False
        _set_pose(dapple_arm, {})
        _aim_camera(Vector((0.0, -0.25, 1.20)), (1.0, -0.25, 0.18), 1.85)
        sp_dap = os.path.join(temp_dir, "05_dapple_rump.png")
        _render_view(sp_dap, 500, 440)
        paths["05_dapple_rump"] = sp_dap

        ordered = [paths[k] for k in sorted(paths)]
        out_close = os.path.join(PIC_DIR, "horse_close.jpg")
        pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
        subprocess.run(
            ["python3", pic_sheet, out_close, *ordered, "--cols", "3", "--width", "500"],
            check=True,
        )
    finally:
        shutil.rmtree(temp_dir, ignore_errors=True)


def _render_eye_sheet():
    """Per coat: right eye from the side, the front (both eyes) and 3/4; dapple body from both sides."""
    temp_dir = tempfile.mkdtemp(prefix="horse_eyes_")
    try:
        paths = []
        eye = Vector((0.080, 0.915, 1.662))
        centre_eyes = Vector((0.0, 0.915, 1.662))
        body_centre = Vector((0.0, 0.04, 0.94))
        for coat in horse_mesh.COATS:
            name = f"horse_{coat}"
            common.reset_scene()
            _setup_scene()
            arm_obj = horse_rig.create_armature(name)
            horse_mesh.build_mesh(arm_obj, name, coat)
            for label, tgt, dir_v, dist in (
                ("side", eye, (1.0, 0.0, 0.0), 0.26),
                ("front", centre_eyes, (0.25, 1.0, 0.10), 0.36),
                ("3q", eye, (0.7, 0.7, 0.1), 0.26),
            ):
                _aim_camera(tgt, dir_v, dist)
                sp = os.path.join(temp_dir, f"{coat}_eye_{label}.png")
                _render_view(sp, 420, 380)
                paths.append(sp)
            if coat == "dapple":
                for label, dir_v in (("body_right", (1.0, 0.0, 0.03)), ("body_left", (-1.0, 0.0, 0.03))):
                    _aim_camera(body_centre, dir_v, 4.25)
                    sp = os.path.join(temp_dir, f"dapple_{label}.png")
                    _render_view(sp, 420, 380)
                    paths.append(sp)
        out_eyes = os.path.join(PIC_DIR, "horse_eyes.jpg")
        pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
        subprocess.run(
            ["python3", pic_sheet, out_eyes, *paths, "--cols", "3", "--width", "420"],
            check=True,
        )
    finally:
        shutil.rmtree(temp_dir, ignore_errors=True)
