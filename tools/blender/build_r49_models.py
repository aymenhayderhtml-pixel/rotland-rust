"""Builds the R49 rowing boat models (R49-03): rowing_boat (props) and rowing_oar (props).

Run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r49_models.py`
Previews go to /tmp/r49-preview (scratch, not the repo). Prints `FAILED <name>` and exits 1 if a model is
over budget, missing, or does not re-import. Ends with `R49 BUILD OK` when everything passes.
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "boats"))

import common  # noqa: E402
import rowing_boat  # noqa: E402
import rowing_oar  # noqa: E402

PREVIEW_OUT = "/tmp/r49-preview"

MODELS = (
    ("rowing_boat", rowing_boat.make),
    ("rowing_oar", rowing_oar.make),
)


def _reimports(path):
    """Opens the exported .glb again in a clean scene; True if it brings in at least one mesh."""
    common.reset_scene()
    bpy.ops.import_scene.gltf(filepath=path)
    return any(obj.type == "MESH" for obj in bpy.data.objects)


def main():
    os.makedirs(PREVIEW_OUT, exist_ok=True)
    common.PREVIEW_DIR = PREVIEW_OUT  # scratch previews, not assets/models/_previews
    failures = []
    for name, make in MODELS:
        ok = make()
        print(f"R49 {name}: {'OK' if ok else 'FAILED'}")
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
    print("R49 BUILD OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
