"""Builds the Rotland motorbike: body variants (paint jobs), separate wheels and a wreck.

Run: blender -b --python tools/blender/vehicles/build_motorbike.py

Outputs (assets/models/vehicles/):
  motorbike_<livery>.glb        body + convex collider + markers, one per paint job
  motorbike_wheel_front.glb    front wheel, origin at the wheel centre, axle along X
  motorbike_wheel_rear.glb     rear wheel, origin at the wheel centre, axle along X
  motorbike_wreck.glb          rusted wreck lying on its side, flat front tyre
Previews: assets/models/_previews/motorbike_<livery>{,_side}.png and motorbike_wreck.png
Contract: docs/VEHICLE_CONTRACT.md (motorbike section).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import bmesh  # noqa: E402
import bpy  # noqa: E402
import common  # noqa: E402
import motorbike_geo as geo  # noqa: E402
import motorbike_parts  # noqa: E402
import motorbike_wheel  # noqa: E402

BUDGET = 14000  # assembled bike (body + both wheels); detail first, no FPS saving
OUT_DIR = os.path.join(common.MODELS_DIR, "vehicles")
common.PREVIEW_SIZE = 800       # big previews so the owner can compare with the reference
FRONT_VIEW = (0.95, 1.0, 0.32)   # 3/4 from the front right (+Y is forward)
SIDE_VIEW = (1.0, 0.02, 0.06)    # right profile, exhaust side
WRECK_VIEW = (1.1, -1.0, 0.75)   # 3/4 from the rear right, looking down at the wreck


def _export_single_part(filename, mesh_name, bm):
    common.reset_scene()
    tris = len(bm.faces)
    common.object_from_bm(bm, mesh_name)  # frees bm
    os.makedirs(OUT_DIR, exist_ok=True)
    out_path = os.path.join(OUT_DIR, filename + ".glb")
    common._export_glb(out_path)
    print(f"BIKE PART {filename}: {tris} tris -> {out_path}")
    return tris


def _assembled_preview(body_bm, front_bm, rear_bm):
    copies = [body_bm.copy()]
    front = front_bm.copy()
    bmesh.ops.translate(front, vec=(0.0, geo.FRONT_Y, geo.FRONT_RADIUS), verts=list(front.verts))
    copies.append(front)
    rear = rear_bm.copy()
    bmesh.ops.translate(rear, vec=(0.0, geo.REAR_Y, geo.REAR_RADIUS), verts=list(rear.verts))
    copies.append(rear)
    return common.combine(copies)


def _hide_meshes():
    for obj in bpy.context.scene.objects:
        if obj.type == "MESH":
            obj.hide_render = True


def build_variant(livery_key, colors, wheel_tris):
    body_bm = motorbike_parts.build_body(colors)
    front_bm = motorbike_wheel.build_wheel(geo.FRONT_RADIUS, geo.FRONT_HALF_WIDTH,
                                          lugs=16, disc="gun_black")
    rear_bm = motorbike_wheel.build_wheel(geo.REAR_RADIUS, geo.REAR_HALF_WIDTH, lugs=16,
                                         disc="gun_black")
    preview_bm = _assembled_preview(body_bm, front_bm, rear_bm)
    front_bm.free()
    rear_bm.free()

    # Export body + collider + markers
    common.reset_scene()
    body_tris = len(body_bm.faces)
    obj = common.object_from_bm(body_bm, "body")
    obj.location = (0.0, 0.0, 0.0)
    collider = motorbike_parts.build_collider()
    common.object_from_bm(collider, "collision-convcolonly")
    for label, loc in motorbike_parts.EMPTIES:
        empty = bpy.data.objects.new(label, None)
        empty.empty_display_type = "PLAIN_AXES"
        empty.empty_display_size = 0.05
        empty.location = loc
        bpy.context.scene.collection.objects.link(empty)

    os.makedirs(OUT_DIR, exist_ok=True)
    name = f"motorbike_{livery_key}"
    out_path = os.path.join(OUT_DIR, name + ".glb")
    common._export_glb(out_path)

    # Assembled preview renders (body is hidden; the preview mesh stands in for it)
    _hide_meshes()
    preview = common.object_from_bm(preview_bm, name + "_preview")
    common.render_preview(name, preview, view=FRONT_VIEW)
    common.render_preview(name + "_side", preview, view=SIDE_VIEW)

    total = body_tris + wheel_tris[0] + wheel_tris[1]
    ok = total <= BUDGET
    print(f"BIKE {name}: body={body_tris} wheels={wheel_tris[0]}+{wheel_tris[1]} "
          f"-> total={total} tris (budget {BUDGET}) {'OK' if ok else 'OVER BUDGET'} -> {out_path}")
    return ok


def build_wreck():
    """Rusted wreck: missing right panel, flat front tyre, lying on its right side."""
    common.reset_scene()
    body_bm = motorbike_parts.build_body(geo.WRECK_COLORS, wreck=True)
    front_bm = motorbike_wheel.build_wheel(geo.FRONT_RADIUS, geo.FRONT_HALF_WIDTH,
                                          lugs=16, disc="rust_dark", rivet="rust", hub="rock_dark")
    rear_bm = motorbike_wheel.build_wheel(geo.REAR_RADIUS, geo.REAR_HALF_WIDTH, lugs=16,
                                         disc="rust_dark", rivet="rust", hub="rock_dark")
    # Flat front tyre: squash vertically then sit the rim on the ground
    common.transform(front_bm, scale=(1.0, 1.0, 0.52))
    bmesh.ops.translate(front_bm, vec=(0.0, geo.FRONT_Y, geo.FRONT_RADIUS * 0.52),
                        verts=list(front_bm.verts))
    bmesh.ops.translate(rear_bm, vec=(0.0, geo.REAR_Y, geo.REAR_RADIUS),
                        verts=list(rear_bm.verts))
    combined = common.combine([body_bm, front_bm, rear_bm])
    # Kick the bike over onto its right side, then rest it on the ground
    common.transform(combined, rot=(0.0, -1.22, 0.06))
    zs = [v.co.z for v in combined.verts]
    bmesh.ops.translate(combined, vec=(0.0, 0.0, -min(zs)), verts=list(combined.verts))
    bmesh.ops.triangulate(combined, faces=list(combined.faces))
    tris = len(combined.faces)
    obj = common.object_from_bm(combined, "wreck")
    os.makedirs(OUT_DIR, exist_ok=True)
    out_path = os.path.join(OUT_DIR, "motorbike_wreck.glb")
    common._export_glb(out_path)
    _hide_meshes()
    obj.hide_render = False
    common.render_preview("motorbike_wreck", obj, view=WRECK_VIEW)
    print(f"BIKE motorbike_wreck: {tris} tris -> {out_path}")
    return tris


def main():
    results = []
    front_tris = _export_single_part(
        "motorbike_wheel_front", "wheel_front",
        motorbike_wheel.build_wheel(geo.FRONT_RADIUS, geo.FRONT_HALF_WIDTH, lugs=16,
                                    disc="gun_black"))
    rear_tris = _export_single_part(
        "motorbike_wheel_rear", "wheel_rear",
        motorbike_wheel.build_wheel(geo.REAR_RADIUS, geo.REAR_HALF_WIDTH, lugs=16,
                                    disc="gun_black"))
    for key, colors in geo.LIVERIES:
        results.append(build_variant(key, colors, (front_tris, rear_tris)))
    wreck_tris = build_wreck()
    ok = all(results) and wreck_tris <= BUDGET
    print(f"BIKE SUMMARY: {len(geo.LIVERIES)} paint jobs, wheels {front_tris}+{rear_tris}, "
          f"wreck {wreck_tris} -> {'OK' if ok else 'CHECK BUDGET'}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
