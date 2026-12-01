"""Keys the eight horse clips on one coat's armature and renders the review sheets (R51-05).

Every frame is checked on the mesh: the lowest point is lifted to the ground when a clip dips
below it. The die settles on the floor at the end. Pictures go to /tmp/r51-pics (PIC_DIR):
clip_<name>.jpg (side, 8 frames in 2 rows of 4), clip3q_<name>.jpg (3/4) for graze, gallop, rear
and die, and clip_shoulder.jpg (shoulder close-ups at the furthest front reach, both sides).
"""
import math
import os
import shutil
import subprocess
import tempfile

import bmesh
import bpy
import numpy as np
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

import common
import horse_gaits
import horse_poses

PIC_DIR = "/tmp/r51-pics"
CELL_W = 480
CELL_H = 420
LENS_DEG = 36.0
SIDE_DIR = (1.0, 0.0, 0.0)  # camera on +X: looks at the horse's right side (forward = left of frame)
SIDE_DIST_M = 3.75  # new: DECISIONS 2026-12-01 (R51-05 pictures: horse fills about 70% of each cell)
THREE_Q_DIST_M = 3.9  # new: DECISIONS 2026-12-01 (R51-05 pictures: 3/4 cells)
THREE_Q_DIR = (0.80, 0.90, 0.45)
THREE_Q_CLIPS = ("graze", "gallop", "rear", "die")
SHOULDER_CLIPS = ("walk", "trot", "gallop")
SHOULDER_CENTRE = (0.0, 0.40, 0.80)  # on the shoulder, between the joints (Blender)
SHOULDER_DIST_M = 1.3
_INV = {}


def _inv(pb):
    if pb.name not in _INV:
        _INV[pb.name] = pb.bone.matrix_local.to_3x3().inverted()
    return _INV[pb.name]


def _local_turn(pb, world_axis, deg):
    """Local euler for a turn of `deg` about a world axis (the axis must be a local axis)."""
    v = _inv(pb) @ Vector(world_axis)
    idx = max(range(3), key=lambda i: abs(v[i]))
    if abs(v[idx]) < 0.99:
        raise RuntimeError(f"{pb.name}: world axis {world_axis} is not a local axis")
    out = [0.0, 0.0, 0.0]
    out[idx] = (1.0 if v[idx] > 0 else -1.0) * math.radians(deg)
    return out


def _lowest_z(mesh_obj):
    evaluated = mesh_obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = evaluated.to_mesh()
    try:
        return min((mesh_obj.matrix_world @ v.co).z for v in mesh.vertices)
    finally:
        evaluated.to_mesh_clear()


def pose_values(arm_obj, pose, lift):
    """bone -> (euler, location) for one pose. `lift` raises the whole body (metres)."""
    vals = {}
    for pb in arm_obj.pose.bones:
        euler = [0.0, 0.0, 0.0]
        for axis, table in (((1, 0, 0), pose["x"]), ((0, 1, 0), pose["y"])):
            if pb.name in table and table[pb.name] != 0.0:
                part = _local_turn(pb, axis, table[pb.name])
                euler = [a + b for a, b in zip(euler, part)]
        loc = (0.0, 0.0, 0.0)
        if pb.name == "root":
            loc = tuple(_inv(pb) @ Vector((pose["lateral"], pose["loc"][0], pose["loc"][1] + lift)))
        elif pb.name in pose["shift"]:
            dy, dz = pose["shift"][pb.name]
            loc = tuple(_inv(pb) @ Vector((0.0, dy, dz)))
        vals[pb.name] = (tuple(euler), loc)
    return vals


def apply(arm_obj, vals):
    for pb in arm_obj.pose.bones:
        euler, loc = vals[pb.name]
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = euler
        pb.location = loc
    bpy.context.view_layer.update()


def rest_all(arm_obj):
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)


def clip_frames(arm_obj, mesh_obj, clip):
    """One entry per frame: (t, vals, lift, lowest). `lowest` is the mesh's lowest point after the lift.

    Most clips only rise to the ground (lift >= 0). The die is different: it lies on the floor, so
    every frame is set down on the floor (the lowest point of the body is at z = 0).
    """
    frames = []
    for t in horse_poses.sample_times(clip):
        pose = horse_poses.pose_at(clip, t)
        lift = 0.0
        apply(arm_obj, pose_values(arm_obj, pose, lift))
        low = _lowest_z(mesh_obj)
        if clip == "die":
            lift = -low
        else:
            lift = max(0.0, -low)
        vals = pose_values(arm_obj, pose, lift)
        apply(arm_obj, vals)
        frames.append((t, vals, lift, _lowest_z(mesh_obj)))
    return frames


def _smooth(u):
    return u * u * (3.0 - 2.0 * u)


def frame_for(t):
    return round(t * horse_poses.FPS)  # the scene starts at frame 0: glTF time = frame / 60


def key_all_clips(arm_obj, mesh_obj):
    """Keys every clip (every bone, every frame, linear). Returns {clip: frames} for the pictures."""
    bpy.context.preferences.edit.keyframe_new_interpolation_type = "LINEAR"
    bpy.context.scene.frame_start = 0
    _INV.clear()
    if not arm_obj.animation_data:
        arm_obj.animation_data_create()
    all_frames = {}
    for clip in horse_poses.LENGTH:
        frames = clip_frames(arm_obj, mesh_obj, clip)
        all_frames[clip] = frames
        act = bpy.data.actions.new(clip)
        act.use_fake_user = True
        arm_obj.animation_data.action = act
        for t, vals, _lift, _low in frames:
            apply(arm_obj, vals)
            for pb in arm_obj.pose.bones:
                pb.keyframe_insert(data_path="rotation_euler", frame=frame_for(t))
                pb.keyframe_insert(data_path="location", frame=frame_for(t))
        arm_obj.animation_data.action = None
        lows = [f[3] for f in frames]
        lifts = [f[2] for f in frames]
        print(f"CLIP {clip:6s} {horse_poses.LENGTH[clip]:.2f} s, {len(frames)} keys: lowest mesh "
              f"{min(lows):+.4f}..{max(lows):+.4f} m, body lift {min(lifts):+.3f}..{max(lifts):+.3f} m")
    rest_all(arm_obj)
    return all_frames


def _camera(target, direction, distance):
    cam = bpy.context.scene.camera
    cam.data.angle = math.radians(LENS_DEG)
    d = Vector(direction).normalized()
    cam.location = Vector(target) + d * distance
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()


def _render(path, width, height):
    scene = bpy.context.scene
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    common._setup_workbench(scene)
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


def _ground_slab():
    slab = bpy.data.objects.new("GroundLine", bpy.data.meshes.new("GroundLine"))
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bm.to_mesh(slab.data)
    bm.free()
    slab.scale = (4.0, 4.0, 0.008)
    slab.location = (0.0, 0.0, -0.004)  # its top face is the ground, z = 0
    bpy.context.scene.collection.objects.link(slab)
    return slab


def _sheet(paths, out_name, cols):
    pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
    subprocess.run(["python3", pic_sheet, os.path.join(PIC_DIR, out_name), *paths,
                    "--cols", str(cols), "--width", str(CELL_W)], check=True)


def frame_count(clip):
    return 12 if clip == "gallop" else 8  # gallop: 3 rows of 4


def clip_bounds(arm_obj, mesh_obj, frames):
    """Lowest and highest corners of the whole mesh over the clip (every 3rd frame), scene units."""
    lo = [1e9, 1e9, 1e9]
    hi = [-1e9, -1e9, -1e9]
    for _t, vals, _l, _lo in frames[::3]:
        apply(arm_obj, vals)
        evaluated = mesh_obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
        mesh = evaluated.to_mesh()
        try:
            for v in mesh.vertices:
                w = mesh_obj.matrix_world @ v.co
                for k in range(3):
                    lo[k] = min(lo[k], w[k])
                    hi[k] = max(hi[k], w[k])
        finally:
            evaluated.to_mesh_clear()
    return lo, hi


def _eight_frames(arm_obj, frames, clip, target, direction, distance, temp_dir, tag, overlay=False):
    """Renders evenly spaced frames of one clip; returns their PNG paths. overlay=True draws the leg bones."""
    length = horse_poses.LENGTH[clip]
    _camera(target, direction, distance)
    out = []
    for i in range(frame_count(clip)):
        idx = min(round(i * length / frame_count(clip) * horse_poses.FPS), len(frames) - 1)
        apply(arm_obj, frames[idx][1])
        path = os.path.join(temp_dir, f"{tag}_{clip}_{i}.png")
        _render(path, CELL_W, CELL_H)
        if overlay:
            _draw_legs(arm_obj, path)
        out.append(path)
    return out


LEG_COLOURS = {"FL": (1.0, 0.1, 0.1), "FR": (1.0, 0.6, 0.0), "BL": (0.1, 0.4, 1.0), "BR": (0.1, 0.9, 0.3)}


def _leg_pixels(arm_obj):
    """Pixel positions (x, y from the bottom) of each leg's joints: upper, knee/hock, fetlock, hoof tip."""
    scene = bpy.context.scene
    cam = scene.camera
    width, height = scene.render.resolution_x, scene.render.resolution_y
    out = {}
    for leg in LEG_COLOURS:
        pts = []
        for name, use_tail in ((f"upper_{leg}", False), (f"lower_{leg}", False), (f"paw_{leg}", False), (f"paw_{leg}", True)):
            pb = arm_obj.pose.bones[name]
            world = arm_obj.matrix_world @ (pb.tail if use_tail else pb.head)
            co = world_to_camera_view(scene, cam, world)
            pts.append((co.x * width, co.y * height))
        out[leg] = pts
    return out


def _draw_legs(arm_obj, png_path):
    """Draws each leg as three lines (upper, cannon, hoof) in its colour over the rendered frame."""
    img = bpy.data.images.load(png_path)
    width, height = img.size
    px = np.array(img.pixels[:], dtype=np.float32).reshape(height, width, 4)
    for leg, pts in _leg_pixels(arm_obj).items():
        colour = np.array(LEG_COLOURS[leg] + (1.0,), dtype=np.float32)
        for (x0, y0), (x1, y1) in zip(pts[:-1], pts[1:]):
            n = int(max(abs(x1 - x0), abs(y1 - y0)) * 2) + 2
            for k in range(n + 1):
                x = int(round(x0 + (x1 - x0) * k / n))
                y = int(round(y0 + (y1 - y0) * k / n))
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        if 0 <= x + dx < width and 0 <= y + dy < height:
                            px[y + dy, x + dx] = colour
    img.pixels.foreach_set(px.ravel())
    img.filepath_raw = png_path
    img.file_format = "PNG"
    img.save()
    bpy.data.images.remove(img)


def render_pictures(arm_obj, mesh_obj, all_frames):
    """Writes the side, 3/4 and shoulder sheets to PIC_DIR (bay coat only)."""
    os.makedirs(PIC_DIR, exist_ok=True)
    slab = _ground_slab()
    temp_dir = tempfile.mkdtemp(prefix="horse_clip_pics_")
    try:
        for clip in horse_poses.LENGTH:
            target, half_w = _side_frame(arm_obj, mesh_obj, all_frames[clip])
            paths = _eight_frames(arm_obj, all_frames[clip], clip, target, SIDE_DIR, half_w / math.tan(math.radians(LENS_DEG / 2)), temp_dir, "side")
            _sheet(paths, f"clip_{clip}.jpg", 4)
        target, half_w = _side_frame(arm_obj, mesh_obj, all_frames["gallop"])
        bones = _eight_frames(arm_obj, all_frames["gallop"], "gallop", target, SIDE_DIR,
                              half_w / math.tan(math.radians(LENS_DEG / 2)), temp_dir, "bones", overlay=True)
        _sheet(bones, "gallop_bones.jpg", 4)
        for clip in THREE_Q_CLIPS:
            target, radius = _sphere_frame(arm_obj, mesh_obj, all_frames[clip])
            distance = radius * 1.12 / math.tan(math.radians(LENS_DEG / 2))
            paths = _eight_frames(arm_obj, all_frames[clip], clip, target, THREE_Q_DIR, distance, temp_dir, "q")
            _sheet(paths, f"clip3q_{clip}.jpg", 4)
        shoulder = []
        for clip in SHOULDER_CLIPS:
            idx = _furthest_front_frame(clip, all_frames[clip])
            for side, direction in (("L", (-1.0, 0.0, 0.05)), ("R", (1.0, 0.0, 0.05))):
                apply(arm_obj, all_frames[clip][idx][1])
                _camera(SHOULDER_CENTRE, direction, SHOULDER_DIST_M)
                path = os.path.join(temp_dir, f"sh_{clip}_{side}.png")
                _render(path, CELL_W, CELL_H)
                shoulder.append(path)
        _sheet(shoulder, "clip_shoulder.jpg", 2)
    finally:
        bpy.data.objects.remove(slab, do_unlink=True)
        shutil.rmtree(temp_dir, ignore_errors=True)
        rest_all(arm_obj)


def _side_frame(arm_obj, mesh_obj, frames):
    """Side view framing: target at the clip's centre; half width covers the whole motion with margin."""
    lo, hi = clip_bounds(arm_obj, mesh_obj, frames)
    centre = ((lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0)
    half_h = max((hi[1] - lo[1]) / 2.0, (hi[2] - lo[2]) / 2.0 * CELL_W / CELL_H)
    return (0.0, centre[0], centre[1]), half_h * 1.12


def _sphere_frame(arm_obj, mesh_obj, frames):
    """3/4 framing: a sphere around the clip's centre that holds every vertex, with margin."""
    lo, hi = clip_bounds(arm_obj, mesh_obj, frames)
    centre = tuple((lo[k] + hi[k]) / 2.0 for k in range(3))
    radius = max(hi[k] - lo[k] for k in range(3)) / 2.0  # the largest half-extent of the whole motion
    return centre, radius


def _furthest_front_frame(clip, frames):
    """Index of the frame where a front hoof is furthest forward."""
    best, best_i = -1e9, 0
    for i, (t, _vals, _lift, _low) in enumerate(frames):
        reach = max(horse_gaits._hoof(clip, leg, t)[0] for leg in ("FL", "FR"))
        if reach > best:
            best, best_i = reach, i
    return best_i
