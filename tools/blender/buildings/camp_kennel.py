"""camp_kennel: dog pen at camp (7 x 6 m run with a wooden doghouse).

Features:
- Chain-link run on all four sides (posts, top and mid rails, wire mesh), 2 m gate gap on the +Y side.
- Wooden doghouse at the back-left: board walls, door on the +Y side, two-slope roof, bedding.
- Chain post with chain links, food and water bowls, a bone and a rope toy as clutter.
- Colliders: doghouse walls and one collider per fence run (the wire mesh is visual only).
Budget: 3500 triangles.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import camp_pen_common as pc  # noqa: E402
from camp_stable import board_wall  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_kennel", "buildings", 3500
HALF_X, HALF_Y = 3.5, 3.0  # data: camp_layout.json kennelHalf (the pen zone)
GATE_GAP = 2.0  # gate gap on the +Y side
FENCE_H = 1.2
WIRE_STEP = 0.25
WIRE_T = 0.03
DOG_X0, DOG_X1 = -2.4, -0.2
DOG_Y0, DOG_Y1 = -2.6, -1.0
DOG_H = 1.1
DOOR_X0, DOOR_X1 = -1.7, -0.9
DOOR_H = 0.9


def wire_run(prefix, a, b, height):
    """Chain-link mesh for one fence run: vertical wires every WIRE_STEP plus four horizontal wires."""
    axis = 0 if a[1] == b[1] else 1
    fixed = a[1] if axis == 0 else a[0]
    lo_v, hi_v = sorted([a[axis], b[axis]])
    parts = []
    n = int(round((hi_v - lo_v) / WIRE_STEP))
    for i in range(n + 1):
        p = lo_v + (hi_v - lo_v) * i / n
        lo, hi = pc._span(axis, fixed, p - WIRE_T / 2, p + WIRE_T / 2, 0.0, height, WIRE_T)
        parts.append(pc.part(f"{prefix}_v{i}", lo, hi, "metal"))
    for k, z in enumerate((0.3, 0.6, 0.9, height - 0.05)):
        lo, hi = pc._span(axis, fixed, lo_v, hi_v, z - WIRE_T / 2, z + WIRE_T / 2, WIRE_T)
        parts.append(pc.part(f"{prefix}_h{k}", lo, hi, "metal"))
    return parts


def run_parts():
    parts = []
    for name, a, b in pc.pen_segments(HALF_X, HALF_Y, GATE_GAP):
        parts += pc.fence_run(f"kennel_{name}", a, b, FENCE_H, rails=(0.3, FENCE_H - 0.05),
                              post_color="metal", rail_color="metal")
        parts += wire_run(f"kennel_{name}", a, b, FENCE_H)
    return parts


def doghouse_parts():
    parts = [pc.part("dog_floor", (DOG_X0 + 0.1, DOG_Y0 + 0.1, 0.03), (DOG_X1 - 0.1, DOG_Y1 - 0.1, 0.1),
                     "wood_crate")]
    parts += board_wall("dog_back", (DOG_X0, DOG_Y0), (DOG_X1, DOG_Y0), DOG_H, ["bark_light", "bark_dark"])
    parts += board_wall("dog_left", (DOG_X0, DOG_Y0), (DOG_X0, DOG_Y1), DOG_H, ["bark_dark", "bark_light"])
    parts += board_wall("dog_right", (DOG_X1, DOG_Y0), (DOG_X1, DOG_Y1), DOG_H, ["bark_light", "bark_dark"])
    parts += board_wall("dog_front_l", (DOG_X0, DOG_Y1), (DOOR_X0, DOG_Y1), DOG_H, ["bark_light", "bark_dark"])
    parts += board_wall("dog_front_r", (DOOR_X1, DOG_Y1), (DOG_X1, DOG_Y1), DOG_H, ["bark_dark", "bark_light"])
    parts.append(pc.part("dog_lintel", (DOOR_X0, DOG_Y1 - 0.075, DOOR_H), (DOOR_X1, DOG_Y1 + 0.075, DOG_H),
                         "bark_dark"))
    parts.append(pc.part("dog_door_post_l", (DOOR_X0 - 0.06, DOG_Y1 - 0.02, 0.03),
                         (DOOR_X0, DOG_Y1 + 0.06, DOOR_H), "bark_dark"))
    parts.append(pc.part("dog_door_post_r", (DOOR_X1, DOG_Y1 - 0.02, 0.03),
                         (DOOR_X1 + 0.06, DOG_Y1 + 0.06, DOOR_H), "bark_dark"))
    parts.append(pc.part("dog_bed", (-2.2, -2.4, 0.1), (-0.4, -1.2, 0.16), "cloth_olive"))
    return parts


def yard_parts():
    parts = [pc.part("run_dirt", (-3.4, -2.9, 0.0), (3.4, 2.9, 0.03), "dirt")]
    for i, (x, y, s) in enumerate(((1.5, 1.2, 0.2), (-1.0, 1.8, 0.16), (2.2, -1.9, 0.18))):
        parts.append(pc.part(f"stone{i}", (x, y, 0.03), (x + s, y + s, 0.03 + s * 0.6), "rock_mid"))
    parts.append(pc.part("chain_post", (1.25, 0.45, 0.03), (1.35, 0.55, 1.0), "metal"))
    for i in range(10):  # chain links from the post to the doghouse
        x = -0.1 + i * 0.13
        parts.append(pc.part(f"chain_link{i}", (x - 0.05, 0.48, 0.16), (x + 0.05, 0.52, 0.22), "gun_black"))
    parts += [
        pc.part("bone_shaft", (1.5, -0.6, 0.03), (1.85, -0.54, 0.08), "bone_white"),
        pc.part("bone_knob_a", (1.45, -0.64, 0.03), (1.55, -0.5, 0.08), "bone_white"),
        pc.part("bone_knob_b", (1.8, -0.64, 0.03), (1.9, -0.5, 0.08), "bone_white"),
        pc.part("rope_toy", (-1.0, 1.8, 0.03), (-0.7, 2.0, 0.1), "dog_tan"),
    ]
    return parts


def build(model):
    pc.build_parts(model, doghouse_parts() + yard_parts() + run_parts())
    # doghouse roof: two slopes, ridge along Y
    ridge_x, ridge_z = -1.3, 1.6
    for eave_x in (-2.7, 0.1):
        pc.add_roof(model, (ridge_x, -1.8, ridge_z), (eave_x, -1.8, 1.1), (0.0, 1.0, 0.0), 2.0, "rust")
    # bowls: food (dry metal) and water (blue top)
    model.add(common.make_frustum(0.16, 0.13, 0.0, 0.07, segments=8, center=(0.5, 1.3), color="metal"))
    model.add(common.make_frustum(0.14, 0.14, 0.05, 0.07, segments=8, center=(0.5, 1.3), color="soot"))
    model.add(common.make_frustum(0.16, 0.13, 0.0, 0.07, segments=8, center=(1.0, 1.3), color="metal"))
    model.add(common.make_frustum(0.14, 0.14, 0.05, 0.07, segments=8, center=(1.0, 1.3), color="water_blue"))


def main():
    view = pc.preview_view((1.0, 1.0, 0.8))
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, top_preview=True, view=view) else 1


if __name__ == "__main__":
    sys.exit(main())
