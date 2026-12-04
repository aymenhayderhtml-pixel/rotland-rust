"""camp_kennel: dog pen at camp (7 x 6 m run with a wooden doghouse).

Features:
- Chain-link run on all four sides (posts, rails, wire mesh), 2 m gate gap on the +Y side.
- Wooden doghouse at the back-left: trimmed corners, board walls, doorway with step and flap,
  plank-row roof with ridge beam and rafter ends, bedding inside.
- Raised bed with a striped blanket, big food and water bowls, a rubber ring toy, a ball,
  a chew stick, a rope toy and a bone, a chain post with chain links, and paw marks.
- Colliders: doghouse walls, raised bed, one collider per fence run. Bowls and toys are
  small and light, so they are visual only. Wire mesh is visual only.
Budget: 6000 triangles (the yard ground detail and the wire mesh use most of it).
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import camp_pen_common as pc  # noqa: E402
from camp_stable import board_wall  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_kennel", "buildings", 6000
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
RIDGE = (-1.3, -1.8, 1.6)
EAVE_LEFT_X, EAVE_RIGHT_X = -2.7, 0.1
EAVE_Z = 1.1
ROOF_WIDTH = 2.0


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
    # corner trims (proud of the walls)
    for i, (x, y) in enumerate(((DOG_X0, DOG_Y0), (DOG_X1, DOG_Y0), (DOG_X0, DOG_Y1), (DOG_X1, DOG_Y1))):
        parts.append(pc.part(f"dog_trim{i}", (x - 0.05, y - 0.05, 0.03), (x + 0.05, y + 0.05, DOG_H + 0.02),
                             "bark_light"))
    # doorway: lintel, posts, step, and a canvas flap hanging in the opening
    parts.append(pc.part("dog_lintel", (DOOR_X0, DOG_Y1 - 0.075, DOOR_H), (DOOR_X1, DOG_Y1 + 0.075, DOG_H),
                         "bark_dark"))
    parts.append(pc.part("dog_door_post_l", (DOOR_X0 - 0.06, DOG_Y1 - 0.02, 0.03),
                         (DOOR_X0, DOG_Y1 + 0.06, DOOR_H), "bark_dark"))
    parts.append(pc.part("dog_door_post_r", (DOOR_X1, DOG_Y1 - 0.02, 0.03),
                         (DOOR_X1 + 0.06, DOG_Y1 + 0.06, DOOR_H), "bark_dark"))
    parts.append(pc.part("dog_step", (DOOR_X0, DOG_Y1 + 0.05, 0.03), (DOOR_X1, DOG_Y1 + 0.2, 0.09),
                         "wood_crate"))
    parts.append(pc.part("dog_flap", (DOOR_X0 + 0.05, DOG_Y1 - 0.05, 0.1), (DOOR_X1 - 0.05, DOG_Y1 - 0.03,
                                                                          DOOR_H - 0.05), "canvas_khaki"))
    parts.append(pc.part("dog_bed_in", (-2.2, -2.4, 0.1), (-0.4, -1.2, 0.16), "cloth_olive"))
    return parts


def raised_bed_parts():
    """Raised dog bed on four legs. The platform is solid (collider); the legs and blanket are visual."""
    x0, x1, y0, y1 = 1.2, 2.9, -2.4, -0.8
    parts = [
        pc.part("bed_top", (x0, y0, 0.35), (x1, y1, 0.42), "wood_crate", "both"),
        pc.part("bed_blanket", (x0 + 0.05, y0 + 0.05, 0.42), (x1 - 0.05, y1 - 0.05, 0.5), "cloth_olive"),
    ]
    for i, (lx, ly) in enumerate(((x0, y0), (x1 - 0.1, y0), (x0, y1 - 0.1), (x1 - 0.1, y1 - 0.1))):
        parts.append(pc.part(f"bed_leg{i}", (lx, ly, 0.03), (lx + 0.1, ly + 0.1, 0.35), "bark_dark"))
    for i in range(3):  # blanket stripes
        y = y0 + 0.25 + i * 0.5
        parts.append(pc.part(f"bed_stripe{i}", (x0 + 0.05, y, 0.5), (x1 - 0.05, y + 0.1, 0.52), "bark_light"))
    return parts


def yard_parts():
    parts = [pc.part("run_dirt", (-3.4, -2.9, 0.0), (3.4, 2.9, 0.03), "dirt")]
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
    pc.build_parts(model, doghouse_parts() + raised_bed_parts() + yard_parts() + run_parts())
    # doghouse roof: plank rows on two slopes, ridge along Y, rafter ends under each eave
    for eave_x in (EAVE_LEFT_X, EAVE_RIGHT_X):
        pc.roof_rows(model, RIDGE, (eave_x, RIDGE[1], EAVE_Z), (0.0, 1.0, 0.0), ROOF_WIDTH, ["rust", "soot"])
    pc.build_parts(model, [pc.ridge_beam("dog_ridge_beam", RIDGE, 1, ROOF_WIDTH, "bark_dark")]
                   + [p for e in (EAVE_LEFT_X, EAVE_RIGHT_X)
                      for p in pc.rafter_tails(f"dog_{e:.0f}", (e, RIDGE[1], EAVE_Z), 1, ROOF_WIDTH, step=0.5)])
    # food and water bowls, big enough to read: metal bowl with a dark kibble top or a blue water top
    for x, color in ((0.5, "dog_tan"), (1.0, "water_blue")):
        model.add(common.make_frustum(0.24, 0.2, 0.0, 0.14, segments=10, center=(x, 1.3), color="metal"))
        model.add(common.make_frustum(0.2, 0.2, 0.1, 0.12, segments=10, center=(x, 1.3), color=color))
    # rubber ring toy with a dirt-filled hole, a ball, and a chew stick
    model.add(common.make_frustum(0.14, 0.14, 0.0, 0.06, segments=10, center=(-1.6, 1.2), color="red_paint"))
    model.add(common.make_frustum(0.05, 0.05, 0.058, 0.064, segments=8, center=(-1.6, 1.2), color="dirt"))
    model.add(common.make_icosphere(subdiv=0, jitter=0.0, radius=(0.1, 0.1, 0.1), loc=(-2.2, 1.8, 0.1),
                                    color="shirt_blue"))
    stick = common.make_box((0.22, 0.04, 0.04), color="bark_light")
    common.transform(stick, loc=(-0.4, -0.2, 0.03), rot=(0.0, 0.0, 0.5))
    model.add(stick)
    pc.ground_detail(model, HALF_X, HALF_Y, GATE_GAP, marks="paw")


def main():
    view = pc.preview_view((1.0, 1.0, 0.8))
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, top_preview=True, view=view) else 1


if __name__ == "__main__":
    sys.exit(main())
