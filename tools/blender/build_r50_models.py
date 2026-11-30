"""Builds the R50 boat models: motor_boat, motor_boat_wrecked (props) and fishing_boat_wreck (props).

Run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r50_models.py`
Previews go to assets/models/_previews (the common default). Prints `FAILED <name>` and exits 1 if a model
is over budget, missing, or does not re-import. Ends with `R50 BUILD OK` when everything passes.
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "boats"))

import common  # noqa: E402
import fishing_boat_wreck  # noqa: E402
import motor_boat  # noqa: E402

MODELS = (
    ("motor_boat", motor_boat.make),
    ("motor_boat_wrecked", motor_boat.make),
    ("fishing_boat_wreck", fishing_boat_wreck.make),
)


def _reimports(path):
    """Opens the exported .glb again in a clean scene; True if it brings in at least one mesh."""
    common.reset_scene()
    bpy.ops.import_scene.gltf(filepath=path)
    return any(obj.type == "MESH" for obj in bpy.data.objects)


def main():
    failures = []
    built = set()
    for name, make in MODELS:
        if make in built:  # motor_boat.make builds both motor models; run it once
            continue
        built.add(make)
        ok = make()
        print(f"R50 {name}: {'OK' if ok else 'FAILED'}")
        if not ok:
            failures.append(name)
    for name, _ in MODELS:
        path = os.path.join(common.MODELS_DIR, "props", name + ".glb")
        if not os.path.exists(path):
            failures.append(name + " (missing)")
        elif not _reimports(path):
            failures.append(name + " (re-import)")
    if failures:
        for name in failures:
            print(f"FAILED {name}")
        return 1
    print("R50 BUILD OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
