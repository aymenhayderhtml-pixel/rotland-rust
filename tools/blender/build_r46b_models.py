"""Builds the R46b tunnel models (R46b-02): tube, track, walkway, puddle, service room and door, wreck,
crawl gap, signal light, rubble pile, dead wall lamp, and the train car fix (inside colours).

Run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46b_models.py`
Previews go to /tmp/r46b-preview (scratch, not the repo). Prints `FAILED <name>` and exits 1 if a model is
over budget, missing, or does not re-import. Ends with `R46B BUILD OK` when everything passes.
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "subway"))

import common  # noqa: E402
import subway_train  # noqa: E402
import tunnel_props  # noqa: E402
import tunnel_room  # noqa: E402
import tunnel_tube  # noqa: E402
import tunnel_wreck  # noqa: E402

PREVIEW_OUT = "/tmp/r46b-preview"

GROUPS = (
    ("tube", tunnel_tube.build_all),
    ("props", tunnel_props.build_all),
    ("room", tunnel_room.build_all),
    ("wreck", tunnel_wreck.build_all),
    ("train", subway_train.build_all),
)
NAMES = (
    "subway_tunnel_segment", "subway_tunnel_track_segment", "subway_tunnel_walkway_segment",
    "subway_tunnel_puddle", "subway_service_door", "subway_service_room", "subway_wreck_car",
    "subway_crawl_gap", "subway_signal_light", "subway_rubble_side_pile", "subway_tunnel_wall_lamp_dead",
    "subway_train_car", "subway_train_door_open",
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
    for group, build_all in GROUPS:
        for name, ok in build_all():
            print(f"R46b {group}: {name} {'OK' if ok else 'FAILED'}")
            if not ok:
                failures.append(name)
    for name in NAMES:
        path = os.path.join(common.MODELS_DIR, "props", name + ".glb")
        if not os.path.exists(path):
            failures.append(name + " (missing)")
        elif not _reimports(path):
            failures.append(name + " (re-import)")
    if failures:
        for name in failures:
            print(f"FAILED {name}")
        return 1
    print("R46B BUILD OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
