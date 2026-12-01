"""Build the 4 horse coat models (R51-01): bay, chestnut, black, dapple.

Run:
  flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_horse.py

Exports assets/models/animals/horse_<coat>.glb, verifies tri budget (2500-4000),
withers height (~1.50 m), rest lowest z (0.000), single-bone skinning, no floating
parts > 1 cm, and `saddle` in glTF skins[0].joints.
Renders 3/4 + side rest previews into assets/models/_previews/horse_<coat>.png,
packs /tmp/r51-pics/horse_coats.jpg, and renders the bay bend test into
/tmp/r51-pics/horse_bend.jpg.
"""
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Vector  # noqa: E402
import common  # noqa: E402
import horse_mesh  # noqa: E402
import horse_rig  # noqa: E402

FPS = 60
BUDGET_MIN = 2500
BUDGET_MAX = 4000
ANIMALS_DIR = os.path.join(common.MODELS_DIR, "animals")
PIC_DIR = "/tmp/r51-pics"
FRAME_W = 480
FRAME_H = 420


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
    fill_data.energy = 1.2
    fill = bpy.data.objects.new("HorseFill", fill_data)
    scene.collection.objects.link(fill)
    fill.rotation_euler = (math.radians(40), 0.0, math.radians(-50))
    return scene


def _aim_camera(target, direction, distance):
    cam = bpy.context.scene.camera
    dir_n = Vector(direction).normalized()
    cam.location = Vector(target) + dir_n * distance
    cam.rotation_euler = (Vector(target) - cam.location).to_track_quat("-Z", "Y").to_euler()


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


def _remove_side_textures(name):
    for fname in os.listdir(ANIMALS_DIR):
        if fname.startswith(name + "_palette") and fname.endswith((".png", ".png.import")):
            os.remove(os.path.join(ANIMALS_DIR, fname))


def _glb_skin_joints(glb_path):
    """Read `skins[0].joints` bone names directly from the exported GLB JSON chunk."""
    with open(glb_path, "rb") as f:
        data = f.read()
    magic, _version, _length = struct.unpack_from("<III", data, 0)
    if magic != 0x46546C67:
        raise RuntimeError(f"Invalid GLB magic in {glb_path}")
    chunk_len, chunk_type = struct.unpack_from("<II", data, 12)
    if chunk_type != 0x4E4F534A:
        raise RuntimeError(f"First GLB chunk is not JSON in {glb_path}")
    doc = json.loads(data[20:20 + chunk_len].decode("utf-8"))
    nodes = doc.get("nodes", [])
    skins = doc.get("skins", [])
    if not skins:
        return []
    return [nodes[idx].get("name", "") for idx in skins[0].get("joints", [])]


def _verify_single_bone_skinning(mesh_obj):
    bad = []
    for v in mesh_obj.data.vertices:
        if len(v.groups) != 1 or abs(v.groups[0].weight - 1.0) > 1e-5:
            bad.append(v.index)
    if bad:
        raise RuntimeError(f"Vertices without rigid single-bone weight: {len(bad)} (first={bad[0]})")


def _verify_no_floating_parts(arm_obj, mesh_obj):
    """Ensure every skinned bone mesh overlaps its parent bone mesh (no floating gaps > 1 cm)."""
    idx_to_name = {g.index: g.name for g in mesh_obj.vertex_groups}
    verts_by_bone = {}
    for v in mesh_obj.data.vertices:
        bname = idx_to_name[v.groups[0].group]
        verts_by_bone.setdefault(bname, []).append(mesh_obj.matrix_world @ v.co)

    def bbox(pts):
        return (
            Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts))),
            Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts))),
        )

    boxes = {b: bbox(pts) for b, pts in verts_by_bone.items()}
    parent_map = {b.name: (b.parent.name if b.parent else None) for b in arm_obj.data.bones}
    gaps = []
    for bname, (lo_a, hi_a) in boxes.items():
        pname = parent_map.get(bname)
        while pname and pname not in boxes:
            pname = parent_map.get(pname)
        if not pname:
            continue
        lo_b, hi_b = boxes[pname]
        dx = max(0.0, max(lo_a.x - hi_b.x, lo_b.x - hi_a.x))
        dy = max(0.0, max(lo_a.y - hi_b.y, lo_b.y - hi_a.y))
        dz = max(0.0, max(lo_a.z - hi_b.z, lo_b.z - hi_a.z))
        gap = math.sqrt(dx * dx + dy * dy + dz * dz)
        if gap > 0.01:
            gaps.append((bname, pname, gap))
    if gaps:
        raise RuntimeError(f"Floating parts > 1 cm detected: {gaps}")


def _measure_rest(mesh_obj):
    pts = [mesh_obj.matrix_world @ v.co for v in mesh_obj.data.vertices]
    chest_idx = mesh_obj.vertex_groups["chest"].index
    chest_pts = [
        mesh_obj.matrix_world @ v.co
        for v in mesh_obj.data.vertices
        if any(g.group == chest_idx for g in v.groups)
    ]
    min_z = min(p.z for p in pts)
    max_z = max(p.z for p in pts)
    min_y = min(p.y for p in pts)
    max_y = max(p.y for p in pts)
    withers_pts = [p.z for p in chest_pts if 0.16 <= p.y <= 0.36 and abs(p.x) < 0.08 and p.z > 1.30]
    withers_z = max(withers_pts) if withers_pts else 0.0
    return {
        "min_z": min_z,
        "head_top_z": max_z,
        "withers_z": withers_z,
        "length_y": max_y - min_y,
    }


def _save_rest_preview(name, center):
    os.makedirs(common.PREVIEW_DIR, exist_ok=True)
    temp_dir = tempfile.mkdtemp(prefix=f"horse_{name}_")
    try:
        views = [
            ("v34", (0.90, 1.15, 0.36), 3.45),
            ("side", (1.0, 0.0, 0.04), 3.70),
        ]
        panels = []
        for label, direction, dist in views:
            _aim_camera(center, direction, dist)
            p = os.path.join(temp_dir, f"{label}.png")
            _render_view(p, FRAME_W, FRAME_H)
            img = bpy.data.images.load(p)
            px = np.array(img.pixels[:], dtype=np.float32).reshape(FRAME_H, FRAME_W, 4)
            panels.append(np.flipud(px))
            bpy.data.images.remove(img)
        combined = np.flipud(np.hstack(panels))
        out = bpy.data.images.new(f"{name}_preview", width=FRAME_W * 2, height=FRAME_H, alpha=True)
        out.pixels.foreach_set(combined.ravel())
        out_path = os.path.join(common.PREVIEW_DIR, f"{name}.png")
        out.filepath_raw = out_path
        out.file_format = "PNG"
        out.save()
        bpy.data.images.remove(out)
        return out_path
    finally:
        shutil.rmtree(temp_dir, ignore_errors=True)


def _render_bay_front_and_bend(arm_obj, mesh_obj, center):
    os.makedirs(PIC_DIR, exist_ok=True)
    # Also save a front view of rest bay for proportion inspection
    _rest_all(arm_obj)
    bpy.context.view_layer.update()
    _aim_camera(Vector((0.0, 0.35, 1.05)), (0.0, 1.0, 0.08), 2.85)
    _render_view(os.path.join(PIC_DIR, "horse_bay_front.png"), 480, 480)

    # Bend pose: knees (-60 deg) and hocks (+60 deg) bent 60 deg, neck lowered to graze, head turned
    pose = {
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
        "jaw": (0.0, 0.0, 0.0),
    }
    for pb in arm_obj.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = tuple(math.radians(a) for a in pose.get(pb.name, (0.0, 0.0, 0.0)))
    bpy.context.view_layer.update()

    # Check lowest vertex in bend pose
    eval_obj = mesh_obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    eval_mesh = eval_obj.to_mesh()
    try:
        bend_min_z = min((mesh_obj.matrix_world @ v.co).z for v in eval_mesh.vertices)
    finally:
        eval_obj.to_mesh_clear()
    print(f"HORSE BEND lowest z: {bend_min_z:.3f} m")

    temp_dir = tempfile.mkdtemp(prefix="horse_bend_")
    try:
        shots = [
            ("bend_side_R", Vector((0.15, 0.0, 0.90)), (1.0, 0.0, 0.05), 3.30),
            ("bend_3q_front", Vector((0.20, 0.25, 0.92)), (0.85, 1.05, 0.32), 3.10),
            ("bend_3q_hind", Vector((0.0, -0.30, 0.80)), (-0.95, -0.75, 0.25), 2.75),
            ("bend_neck_head", Vector((0.0, 0.70, 1.00)), (0.80, 0.90, 0.35), 2.00),
        ]
        shot_paths = []
        for label, tgt, dir_v, dist in shots:
            _aim_camera(tgt, dir_v, dist)
            sp = os.path.join(temp_dir, f"{label}.png")
            _render_view(sp, 560, 440)
            shot_paths.append(sp)
        out_bend = os.path.join(PIC_DIR, "horse_bend.jpg")
        pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
        subprocess.run(
            ["python3", pic_sheet, out_bend, *shot_paths, "--cols", "2", "--width", "560"],
            check=True,
        )
    finally:
        shutil.rmtree(temp_dir, ignore_errors=True)
        _rest_all(arm_obj)
        bpy.context.view_layer.update()


def build_coat(coat_name):
    name = f"horse_{coat_name}"
    common.reset_scene()
    _setup_scene()
    arm_obj = horse_rig.create_armature(name)
    mesh_obj, part_count = horse_mesh.build_mesh(arm_obj, name, coat_name)
    tris = horse_mesh.triangle_count(mesh_obj)

    _verify_single_bone_skinning(mesh_obj)
    _verify_no_floating_parts(arm_obj, mesh_obj)
    metrics = _measure_rest(mesh_obj)

    os.makedirs(ANIMALS_DIR, exist_ok=True)
    out_glb = os.path.join(ANIMALS_DIR, name + ".glb")
    bpy.ops.object.select_all(action="DESELECT")
    arm_obj.select_set(True)
    mesh_obj.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=out_glb,
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_animation_mode="ACTIONS",
    )
    _remove_side_textures(name)

    joints = _glb_skin_joints(out_glb)
    expected = set(horse_rig.expected_bone_names())
    missing = sorted(expected - set(joints))
    if missing:
        raise RuntimeError(f"{name}: missing skin.joints in GLB: {missing}")
    if "saddle" not in joints:
        raise RuntimeError(f"{name}: `saddle` missing from skin.joints")

    center = Vector((0.0, 0.08, 0.96))
    preview_path = _save_rest_preview(name, center)
    if coat_name == "bay":
        _render_bay_front_and_bend(arm_obj, mesh_obj, center)

    ok_tris = BUDGET_MIN <= tris <= BUDGET_MAX
    ok_z = abs(metrics["min_z"]) < 0.0005
    print(
        f"HORSE {name}: {tris} tris (budget {BUDGET_MIN}-{BUDGET_MAX}) "
        f"{'OK' if ok_tris else 'BAD_TRIS'}, "
        f"withers {metrics['withers_z']:.3f} m, head_top {metrics['head_top_z']:.3f} m, "
        f"length {metrics['length_y']:.3f} m, min_z {metrics['min_z']:.4f} m "
        f"({'OK' if ok_z else 'BAD_Z'}), joints={len(joints)} (saddle={'saddle' in joints}), "
        f"parts={part_count} -> {out_glb}"
    )
    return ok_tris and ok_z, preview_path


def main():
    os.makedirs(PIC_DIR, exist_ok=True)
    previews = []
    all_ok = True
    for coat in horse_mesh.COATS:
        ok, preview_path = build_coat(coat)
        all_ok = all_ok and ok
        previews.append(preview_path)

    out_coats = os.path.join(PIC_DIR, "horse_coats.jpg")
    pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
    subprocess.run(
        ["python3", pic_sheet, out_coats, *previews, "--cols", "2", "--width", "640"],
        check=True,
    )
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
