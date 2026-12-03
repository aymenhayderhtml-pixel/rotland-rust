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
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402
import common  # noqa: E402
import horse_mesh  # noqa: E402
import horse_clip_keys  # noqa: E402
import horse_rig  # noqa: E402
from build_horse_checks import (  # noqa: E402
    _glb_skin_joints,
    _measure_rest,
    _save_rest_preview,
    _verify_no_floating_parts,
    _verify_single_bone_skinning,
    _verify_torso_joins,
)
from build_horse_sheets import (  # noqa: E402
    PIC_DIR,
    _render_bend_sheet,
    _render_close_sheet,
    _render_eye_sheet,
    _render_spine_sheet,
    _render_views_sheet,
    _setup_scene,
)


BUDGET_MIN = 2500


BUDGET_MAX = 4000


ANIMALS_DIR = os.path.join(common.MODELS_DIR, "animals")


def _remove_side_textures(name):
    for fname in os.listdir(ANIMALS_DIR):
        if fname.startswith(name + "_palette") and fname.endswith((".png", ".png.import")):
            os.remove(os.path.join(ANIMALS_DIR, fname))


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
    all_frames = horse_clip_keys.key_all_clips(arm_obj, mesh_obj)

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
        horse_clip_keys.render_pictures(arm_obj, mesh_obj, all_frames)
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
