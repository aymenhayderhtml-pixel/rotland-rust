"""Builds the R46a subway models (R46a-02): kiosk, stairs, sign, hall pieces, platform, track, train.

Run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46a_models.py`
Prints `FAILED <name>` and exits 1 if a model is over budget, missing, or does not re-import.
Ends with `R46A BUILD OK` when everything passes.
"""
import os
import sys

import bpy

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "subway"))

import common  # noqa: E402
import subway_hall  # noqa: E402
import subway_kiosk  # noqa: E402
import subway_platform  # noqa: E402
import subway_props  # noqa: E402
import subway_shell  # noqa: E402
import subway_train  # noqa: E402

GROUPS = (
    ("kiosk", subway_kiosk.build_all),
    ("hall", subway_hall.build_all),
    ("props", subway_props.build_all),
    ("platform", subway_platform.build_all),
    ("shell", subway_shell.build_all),
    ("train", subway_train.build_all),
)
NAMES = (
    "subway_kiosk_entrance", "subway_stair_flight", "subway_station_sign",
    "subway_turnstile", "subway_ticket_booth", "subway_bench_row", "subway_poster_board",
    "subway_ceiling_tile_collapsed", "subway_pillar", "subway_wall_tile_panel",
    "subway_wall_segment", "subway_ceiling_segment",
    "subway_hall_light_dead", "subway_litter_pile", "subway_rubble_plug", "subway_grating_fallen",
    "subway_platform_slab", "subway_platform_edge_post", "subway_track_bed",
    "subway_train_car", "subway_train_door_open",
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
            print(f"R46a {group}: {name} {'OK' if ok else 'FAILED'}")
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
    print("R46A BUILD OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
