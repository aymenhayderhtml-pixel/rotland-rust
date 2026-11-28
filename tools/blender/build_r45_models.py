"""Builds the R45 wild park and stadium models (R45-01).

Run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r45_models.py`
Prints FAILED lines and exits 1 if a model is over budget, missing, or does not re-import.
Ends with `R45 BUILD OK` when everything passes.
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "park"))
sys.path.insert(0, os.path.join(HERE, "stadium"))

import common  # noqa: E402
import park_props  # noqa: E402
import stadium_props  # noqa: E402

GROUPS = (("park", park_props.build_all), ("stadium", stadium_props.build_all))
NAMES = (
    "park_fountain_dry", "park_bandstand", "park_playground", "park_statue", "park_cafe_kiosk",
    "park_pond", "park_path_slab", "stadium_stand", "stadium_floodlight", "stadium_gate",
    "stadium_pitch", "stadium_goal",
)


def _reimports(path):
    """Opens the exported .glb again in a clean scene; True if it brings in at least one mesh."""
    common.reset_scene()
    bpy.ops.import_scene.gltf(filepath=path)
    return any(obj.type == "MESH" for obj in bpy.data.objects)


def main():
    failures = []
    for group, build_all in GROUPS:
        for name, ok in build_all():
            print(f"R45 {group}: {name} {'OK' if ok else 'FAILED'}")
            if not ok:
                failures.append(name)
    for name in NAMES:
        path = os.path.join(common.MODELS_DIR, "props", name + ".glb")
        if not os.path.exists(path):
            failures.append(name + " (missing)")
        elif not _reimports(path):
            failures.append(name + " (re-import)")
    if failures:
        print("R45 BUILD FAILED:", ", ".join(failures))
        return 1
    print("R45 BUILD OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
