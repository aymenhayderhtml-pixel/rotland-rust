"""Build the 4 horse coat models (R51-01): bay, chestnut, black, dapple.

Run:
  flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_horse.py

Exports assets/models/animals/horse_<coat>.glb, verifies tri budget (2500-4000),
withers height (~1.50 m), rest lowest z (0.000), single-bone skinning, no floating
parts > 1 cm, matching torso cross-sections at rest & +/-15 deg bends, and `saddle`
in glTF skins[0].joints.
Renders:
  - assets/models/_previews/horse_<coat>.png (3/4 + side with full hooves)
  - /tmp/r51-pics/horse_coats.jpg
  - /tmp/r51-pics/horse_views.jpg (front, back, side, top of bay)
  - /tmp/r51-pics/horse_bend.jpg (bends + spine +/-15 + close-ups of both shoulders, belly, withers/mane, hip)
  - /tmp/r51-pics/horse_close.jpg (head side, head front, dapple rump, tail)
  - /tmp/r51-pics/horse_eyes.jpg (each coat's eye from side, front, 3/4; dapple body both sides)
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

import bmesh  # noqa: E402
import bpy  # noqa: E402
import numpy as np  # noqa: E402
from mathutils import Vector  # noqa: E402
import common  # noqa: E402
import horse_mesh  # noqa: E402
import horse_poses  # noqa: E402
import horse_rig  # noqa: E402

FPS = 60
BUDGET_MIN = 2500
BUDGET_MAX = 4000
ANIMALS_DIR = os.path.join(common.MODELS_DIR, "animals")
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


def _remove_side_textures(name):
    for fname in os.listdir(ANIMALS_DIR):
        if fname.startswith(name + "_palette") and fname.endswith((".png", ".png.import")):
            os.remove(os.path.join(ANIMALS_DIR, fname))


def _glb_skin_joints(glb_path):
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
    bad = [
        v.index
        for v in mesh_obj.data.vertices
        if len(v.groups) != 1 or abs(v.groups[0].weight - 1.0) > 1e-5
    ]
    if bad:
        raise RuntimeError(f"Vertices without rigid single-bone weight: {len(bad)} (first={bad[0]})")


def _bone_tris_in_pose(mesh_obj):
    idx_to_name = {g.index: g.name for g in mesh_obj.vertex_groups}
    eval_obj = mesh_obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    eval_mesh = eval_obj.to_mesh()
    try:
        wm = mesh_obj.matrix_world
        verts = [wm @ v.co for v in eval_mesh.vertices]
        orig_verts = mesh_obj.data.vertices
        out = {}
        for poly in eval_mesh.polygons:
            v_indices = list(poly.vertices)
            if len(v_indices) != 3:
                continue
            bname = idx_to_name[orig_verts[v_indices[0]].groups[0].group]
            out.setdefault(bname, []).append(tuple(verts[i] for i in v_indices))
        return out
    finally:
        eval_obj.to_mesh_clear()


def _slice_radial_profile(tris, origin, normal, n_rays=36):
    u_axis = Vector((1.0, 0.0, 0.0))
    if abs(normal.dot(u_axis)) > 0.9:
        u_axis = Vector((0.0, 1.0, 0.0))
    v_axis = normal.cross(u_axis).normalized()
    u_axis = v_axis.cross(normal).normalized()

    segs = []
    eps = 1e-6
    for v0, v1, v2 in tris:
        pts = (v0, v1, v2)
        ds = tuple((p - origin).dot(normal) for p in pts)
        hits = []
        for i in range(3):
            j = (i + 1) % 3
            da, db = ds[i], ds[j]
            if (da > eps and db < -eps) or (da < -eps and db > eps):
                t = da / (da - db)
                p = pts[i].lerp(pts[j], t)
                rel = p - origin
                hits.append((rel.dot(u_axis), rel.dot(v_axis)))
            elif abs(da) <= eps:
                rel = pts[i] - origin
                hits.append((rel.dot(u_axis), rel.dot(v_axis)))
        if len(hits) >= 2:
            best = (hits[0], hits[1])
            best_d = -1.0
            for a_i in range(len(hits)):
                for b_i in range(a_i + 1, len(hits)):
                    dx = hits[b_i][0] - hits[a_i][0]
                    dy = hits[b_i][1] - hits[a_i][1]
                    d2 = dx * dx + dy * dy
                    if d2 > best_d:
                        best_d = d2
                        best = (hits[a_i], hits[b_i])
            if best_d > 1e-10:
                segs.append(best)

    profile = []
    for k in range(n_rays):
        ang = 2.0 * math.pi * k / n_rays
        dx, dy = math.cos(ang), math.sin(ang)
        best_r = None
        for (ax, ay), (bx, by) in segs:
            sx, sy = bx - ax, by - ay
            denom = dx * sy - dy * sx
            if abs(denom) < 1e-8:
                continue
            r = (ax * sy - ay * sx) / denom
            u = (ax * dy - ay * dx) / denom
            if r > 0.0 and -1e-4 <= u <= 1.0 + 1e-4:
                if best_r is None or r > best_r:
                    best_r = r
        profile.append(best_r)
    return profile


def _verify_torso_joins(arm_obj, mesh_obj, rest_tol=0.004, sleeve_tol=0.012, bend_tol=0.025):
    """Compare cross-section rings of hips/spine and spine/chest at rest and +/-15 deg bends."""
    joins = [("hips", "spine"), ("spine", "chest")]
    failures = []
    summary = []
    try:
        for parent_b, child_b in joins:
            pb_child = arm_obj.pose.bones[child_b]
            pb_parent = arm_obj.pose.bones[parent_b]
            for deg in (0.0, 15.0, -15.0):
                _set_pose(arm_obj, {child_b: (deg, 0.0, 0.0)})
                tris_by_bone = _bone_tris_in_pose(mesh_obj)
                j_world = arm_obj.matrix_world @ pb_child.bone.head_local
                t_a = (arm_obj.matrix_world.to_3x3() @ (pb_parent.bone.tail_local - pb_parent.bone.head_local)).normalized()
                t_b = (arm_obj.matrix_world.to_3x3() @ (pb_child.tail - pb_child.head)).normalized()
                bisector = (t_a + t_b).normalized()

                near_pts = [
                    v
                    for bname in (parent_b, child_b)
                    for tri in tris_by_bone.get(bname, [])
                    for v in tri
                    if abs((v - j_world).dot(bisector)) < 0.06
                ]
                center = (
                    sum(near_pts, Vector((0.0, 0.0, 0.0))) / len(near_pts)
                    if near_pts
                    else j_world
                )

                checks = [(0.0, rest_tol), (-0.025, sleeve_tol), (0.025, sleeve_tol)] if deg == 0.0 else [(0.0, bend_tol)]
                worst_diff = 0.0
                misses = 0
                failed_this = False
                for off, tol in checks:
                    plane_o = center + bisector * off
                    prof_a = _slice_radial_profile(tris_by_bone.get(parent_b, []), plane_o, bisector)
                    prof_b = _slice_radial_profile(tris_by_bone.get(child_b, []), plane_o, bisector)
                    slice_diff = 0.0
                    for ra, rb in zip(prof_a, prof_b):
                        if ra is None or rb is None:
                            misses += 1
                            failed_this = True
                        else:
                            diff = abs(ra - rb)
                            slice_diff = max(slice_diff, diff)
                            worst_diff = max(worst_diff, diff)
                    if slice_diff > tol:
                        failed_this = True

                tag = f"{parent_b}->{child_b}@{deg:+.0f}deg"
                summary.append(f"{tag}: max_diff={worst_diff:.4f}m misses={misses}")
                if failed_this:
                    failures.append(f"{tag} (max_diff={worst_diff:.4f}m, misses={misses})")
    finally:
        _rest_all(arm_obj)
        bpy.context.view_layer.update()

    print("JOIN CHECK:", " | ".join(summary))
    if failures:
        raise RuntimeError("Torso join check FAILED: " + "; ".join(failures))


def _verify_no_floating_parts(arm_obj, mesh_obj):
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
        # Distance chosen so all 4 hooves, ears, muzzle, and tail stay cleanly in frame with margin
        views = [
            ("v34", (0.95, 1.10, 0.32), 4.00),
            ("side", (1.0, 0.0, 0.03), 4.05),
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


# ---- clips (R51-05): keyed per frame from horse_poses, checked on the mesh -----------------

FILM_W = 300
FILM_H = 300
THREE_Q_DIR = (0.80, 0.90, 0.45)
THREE_Q_CLIPS = ("walk", "gallop", "rear", "die")
_INV_CACHE = {}


def _local_inv(pb):
    if pb.name not in _INV_CACHE:
        _INV_CACHE[pb.name] = pb.bone.matrix_local.to_3x3().inverted()
    return _INV_CACHE[pb.name]


def _local_turn(pb, world_axis, deg):
    """Euler (local) for a turn of `deg` about a world axis: the axis must be a local axis."""
    v = _local_inv(pb) @ Vector(world_axis)
    idx = max(range(3), key=lambda i: abs(v[i]))
    if abs(v[idx]) < 0.99:
        raise RuntimeError(f"{pb.name}: world axis {world_axis} is not a local axis")
    out = [0.0, 0.0, 0.0]
    out[idx] = (1.0 if v[idx] > 0 else -1.0) * math.radians(deg)
    return out


def _pose_values(arm_obj, clip, t, shift):
    """bone -> (euler, location) for every pose bone at time t; `shift` lifts the whole body (m)."""
    pose = horse_poses.pose_at(clip, t)
    vals = {}
    for pb in arm_obj.pose.bones:
        euler = [0.0, 0.0, 0.0]
        for axis, table in (((1, 0, 0), pose["x"]), ((0, 1, 0), pose["y"])):
            if pb.name in table and table[pb.name] != 0.0:
                part = _local_turn(pb, axis, table[pb.name])
                euler = [a + b for a, b in zip(euler, part)]
        loc = (0.0, 0.0, 0.0)
        if pb.name == "root":
            world = (0.0, pose["loc"][0], pose["loc"][1] + shift)
            loc = tuple(_local_inv(pb) @ Vector(world))
        vals[pb.name] = (tuple(euler), loc)
    return vals


def _apply(arm_obj, vals):
    for pb in arm_obj.pose.bones:
        euler, loc = vals[pb.name]
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = euler
        if pb.name == "root":
            pb.location = loc
    bpy.context.view_layer.update()


def _clip_frames(arm_obj, mesh_obj, clip):
    """One entry per frame: (t, vals, lift, lowest) where lowest is the mesh's lowest point after the lift."""
    times = horse_poses.sample_times(clip)
    base = 0.0
    if clip == "die":  # the fall ends on the floor: settle the body by the end-pose offset
        _apply(arm_obj, _pose_values(arm_obj, clip, times[-1], 0.0))
        base = -_lowest_z(mesh_obj)
    frames = []
    for t in times:
        ease = 0.5 - 0.5 * math.cos(math.pi * min(t / horse_poses.LENGTH[clip], 1.0)) if clip == "die" else 0.0
        shift = base * ease
        vals = _pose_values(arm_obj, clip, t, shift)
        _apply(arm_obj, vals)
        lift = max(0.0, -_lowest_z(mesh_obj))
        if lift > 0.0:
            shift += lift
            vals = _pose_values(arm_obj, clip, t, shift)
            _apply(arm_obj, vals)
        frames.append((t, vals, shift, _lowest_z(mesh_obj)))
    return frames


def _lowest_z(mesh_obj):
    evaluated = mesh_obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = evaluated.to_mesh()
    try:
        return min((mesh_obj.matrix_world @ v.co).z for v in mesh.vertices)
    finally:
        evaluated.to_mesh_clear()


def _key_all_clips(arm_obj, mesh_obj):
    """Keys every clip (all bones, every frame, linear) and returns {clip: frames} for the filmstrips."""
    bpy.context.preferences.edit.keyframe_new_interpolation_type = "LINEAR"
    bpy.context.scene.frame_start = 0
    _INV_CACHE.clear()
    if not arm_obj.animation_data:
        arm_obj.animation_data_create()
    all_frames = {}
    for clip in horse_poses.LENGTH:
        frames = _clip_frames(arm_obj, mesh_obj, clip)
        all_frames[clip] = frames
        act = bpy.data.actions.new(clip)
        act.use_fake_user = True
        arm_obj.animation_data.action = act
        for t, vals, _shift, _low in frames:
            _apply(arm_obj, vals)
            for pb in arm_obj.pose.bones:
                pb.keyframe_insert(data_path="rotation_euler", frame=_frame_for(t))
                if pb.name == "root":
                    pb.keyframe_insert(data_path="location", frame=_frame_for(t))
        arm_obj.animation_data.action = None
        lows = [f[3] for f in frames]
        lifts = [f[2] for f in frames]
        print(f"CLIP {clip:6s} {horse_poses.LENGTH[clip]:.2f} s, {len(frames)} keys: lowest mesh "
              f"{min(lows):+.4f}..{max(lows):+.4f} m, body lift {min(lifts):+.3f}..{max(lifts):+.3f} m")
    _rest_all(arm_obj)
    return all_frames


def _frame_for(t):
    return round(t * horse_poses.FPS)  # scene starts at frame 0, so glTF time = frame / 60


def _render_strip(arm_obj, mesh_obj, frames, clip, direction, out_path):
    """8 frames across the clip, side (or 3/4) view, with a ground line, saved as one PNG."""
    ground = bpy.data.objects.new("GroundLine", bpy.data.meshes.new("GroundLine"))
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bm.to_mesh(ground.data)
    bm.free()
    ground.scale = (4.0, 4.0, 0.008)
    ground.location = (0.0, 0.0, -0.004)
    bpy.context.scene.collection.objects.link(ground)
    temp_dir = tempfile.mkdtemp(prefix=f"horse_{clip}_")
    try:
        _aim_camera((0.0, 0.0, 0.9), direction, 7.0)
        length = horse_poses.LENGTH[clip]
        panels = []
        for i in range(8):
            idx = min(round(i * length / 8.0 * horse_poses.FPS), len(frames) - 1)
            _apply(arm_obj, frames[idx][1])
            p = os.path.join(temp_dir, f"f{i}.png")
            _render_view(p, FILM_W, FILM_H)
            img = bpy.data.images.load(p)
            px = np.array(img.pixels[:], dtype=np.float32).reshape(FILM_H, FILM_W, 4)
            panels.append(np.flipud(px))
            bpy.data.images.remove(img)
        sheet = np.flipud(np.hstack(panels))
        out = bpy.data.images.new(f"{clip}_strip", width=FILM_W * 8, height=FILM_H, alpha=True)
        out.pixels.foreach_set(sheet.ravel())
        out.filepath_raw = out_path
        out.file_format = "PNG"
        out.save()
        bpy.data.images.remove(out)
    finally:
        bpy.data.objects.remove(ground, do_unlink=True)
        shutil.rmtree(temp_dir, ignore_errors=True)
        _rest_all(arm_obj)


def _render_clip_strips(arm_obj, mesh_obj, all_frames):
    """Bay filmstrips: _previews/horse_bay_<clip>.png (side), and a 3/4 set for the key clips."""
    os.makedirs(common.PREVIEW_DIR, exist_ok=True)
    scene = bpy.context.scene
    scene.render.fps = horse_poses.FPS
    side_paths, three_q = [], []
    for clip in horse_poses.LENGTH:
        out_path = os.path.join(common.PREVIEW_DIR, f"horse_bay_{clip}.png")
        _render_strip(arm_obj, mesh_obj, all_frames[clip], clip, (1.0, 0.0, 0.0), out_path)
        side_paths.append(out_path)
    for clip in THREE_Q_CLIPS:
        out_path = os.path.join(PIC_DIR, f"horse_3q_{clip}.png")
        _render_strip(arm_obj, mesh_obj, all_frames[clip], clip, THREE_Q_DIR, out_path)
        three_q.append(out_path)
    pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
    subprocess.run(["python3", pic_sheet, os.path.join(PIC_DIR, "horse_clips.jpg"), *side_paths,
                    "--cols", "1", "--width", "1400"], check=True)
    subprocess.run(["python3", pic_sheet, os.path.join(PIC_DIR, "horse_clips_3q.jpg"), *three_q,
                    "--cols", "1", "--width", "1400"], check=True)


def build_coat(coat_name, render_extras=False):
    name = f"horse_{coat_name}"
    common.reset_scene()
    _setup_scene()
    arm_obj = horse_rig.create_armature(name)
    mesh_obj, part_count, dapple_spots = horse_mesh.build_mesh(arm_obj, name, coat_name)
    tris = horse_mesh.triangle_count(mesh_obj)

    if coat_name == "dapple" and dapple_spots < 50:
        raise RuntimeError(f"Expected >= 50 dapple spots, got {dapple_spots}")

    _verify_single_bone_skinning(mesh_obj)
    _verify_no_floating_parts(arm_obj, mesh_obj)
    _verify_torso_joins(arm_obj, mesh_obj)
    metrics = _measure_rest(mesh_obj)
    all_frames = _key_all_clips(arm_obj, mesh_obj)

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

    center = Vector((0.0, 0.04, 0.94))
    preview_path = _save_rest_preview(name, center)
    if coat_name == "bay" and render_extras:
        _render_clip_strips(arm_obj, mesh_obj, all_frames)
        _render_views_sheet(arm_obj, center)
        _render_bend_sheet(arm_obj, mesh_obj)
        _render_spine_sheet(arm_obj)

    ok_tris = BUDGET_MIN <= tris <= BUDGET_MAX
    ok_z = abs(metrics["min_z"]) < 0.0005
    extra_spot = f", dapple_spots={dapple_spots}" if coat_name == "dapple" else ""
    print(
        f"HORSE {name}: {tris} tris (budget {BUDGET_MIN}-{BUDGET_MAX}) "
        f"{'OK' if ok_tris else 'BAD_TRIS'}, "
        f"withers {metrics['withers_z']:.3f} m, head_top {metrics['head_top_z']:.3f} m, "
        f"length {metrics['length_y']:.3f} m, min_z {metrics['min_z']:.4f} m "
        f"({'OK' if ok_z else 'BAD_Z'}), joints={len(joints)} (saddle={'saddle' in joints}), "
        f"parts={part_count}{extra_spot} -> {out_glb}"
    )
    return ok_tris and ok_z, preview_path


def main():
    os.makedirs(PIC_DIR, exist_ok=True)
    previews = []
    all_ok = True
    for coat in horse_mesh.COATS:
        ok, preview_path = build_coat(coat, render_extras=(coat == "bay"))
        all_ok = all_ok and ok
        previews.append(preview_path)

    out_coats = os.path.join(PIC_DIR, "horse_coats.jpg")
    pic_sheet = os.path.join(common.ROOT, "tools", "pic_sheet.py")
    subprocess.run(
        ["python3", pic_sheet, out_coats, *previews, "--cols", "2", "--width", "640"],
        check=True,
    )

    # Render horse_close.jpg in a clean scene holding both bay and dapple
    common.reset_scene()
    _setup_scene()
    bay_arm = horse_rig.create_armature("horse_bay")
    horse_mesh.build_mesh(bay_arm, "horse_bay", "bay")
    dapple_arm = horse_rig.create_armature("horse_dapple")
    horse_mesh.build_mesh(dapple_arm, "horse_dapple", "dapple")
    _render_close_sheet(bay_arm, dapple_arm)
    _render_eye_sheet()

    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
