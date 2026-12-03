"""Measurement and verification helpers for build_horse.py (R54-04: moved unchanged)."""
import json
import math
import os
import shutil
import struct
import tempfile

import bpy
import numpy as np  # noqa: E402
from mathutils import Vector
import common  # noqa: E402
from build_horse_sheets import FRAME_H, FRAME_W, _aim_camera, _render_view, _rest_all, _set_pose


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
