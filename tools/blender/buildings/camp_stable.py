"""camp_stable: horse pen at camp (11 x 9 m yard, open-fronted wood barn with one stall).

Features:
- Yard fence on all four sides, 2.4 m gate gap in the middle of the +Y (front) side.
- Barn shell at the back-left corner: board walls, corner posts, plates, plank-row roof with a
  ridge beam and rafter ends, open front, hanging name board.
- One stall: partition, half-door, bedding, hay rack with hay, round bales with straps.
- Yard: round bales stacked by the barn, feed trough, water bucket, lantern, saddle rack with
  saddle, bridle and halter, wheelbarrow, sacks, tyres, and ground detail (see camp_pen_common).
- Colliders: barn walls, stall boards and partition, hay rack frame, round bales, fence runs.
  Hay in the rack, straw, pebbles, grass and the trough (visual only) have no collider.
Budget: 6000 triangles.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import camp_pen_common as pc  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_stable", "buildings", 6000
HALF_X, HALF_Y = 5.5, 4.5  # data: camp_layout.json stableHalf (the pen zone)
GATE_GAP = 2.4  # gate gap on the +Y side
FENCE_H = 1.3
WALL_H = 2.45
BARN_X0, BARN_X1 = -5.0, 0.6
BARN_Y0, BARN_Y1 = -4.4, -1.6
RIDGE_Y, RIDGE_Z = -2.95, 3.0
EAVE_BACK_Y, EAVE_FRONT_Y = -4.45, -1.45
ROOF_CENTRE_X = -2.2

# Round bales: (name, centre, radius, length, axis). Each entry makes the visual and the collider.
BALES = [
    ("yard_bale_a", (0.0, -3.7, 0.4), 0.4, 0.9, 0),
    ("yard_bale_b", (0.0, -2.8, 0.4), 0.4, 0.9, 0),
    ("yard_bale_c", (0.0, -3.25, 1.2), 0.4, 0.9, 0),
    ("stall_bale_a", (-3.6, -3.4, 0.65), 0.45, 0.9, 0),
    ("stall_bale_b", (-3.6, -3.4, 1.55), 0.45, 0.9, 0),
]


def board_wall(prefix, a, b, h, colors, thick=0.15, step=0.4, z0=0.03):
    """Vertical board wall from a to b (x, y): visual boards in alternating colours, one collider."""
    axis = 0 if a[1] == b[1] else 1
    fixed = a[1] if axis == 0 else a[0]
    lo_v, hi_v = sorted([a[axis], b[axis]])
    n = max(1, round((hi_v - lo_v) / step))
    s = (hi_v - lo_v) / n
    parts = []
    for i in range(n):
        t0 = lo_v + i * s
        lo, hi = pc._span(axis, fixed, t0, t0 + s - 0.02, z0, h, thick)
        parts.append(pc.part(f"{prefix}_b{i}", lo, hi, colors[i % len(colors)]))
    lo, hi = pc._span(axis, fixed, lo_v, hi_v, z0, h, thick)
    parts.append(pc.part(f"{prefix}_col", lo, hi, colors[0], "col"))
    return parts


def barn_parts():
    parts = [pc.part("barn_floor", (BARN_X0, BARN_Y0, 0.03), (BARN_X1, BARN_Y1, 0.1), "wood_crate")]
    parts += board_wall("barn_back", (BARN_X0, BARN_Y0), (BARN_X1, BARN_Y0), WALL_H,
                        ["bark_light", "bark_dark"])
    parts += board_wall("barn_left", (BARN_X0, BARN_Y0), (BARN_X0, BARN_Y1), WALL_H,
                        ["bark_dark", "bark_light"])
    parts += board_wall("barn_right", (BARN_X1, BARN_Y0), (BARN_X1, BARN_Y1), WALL_H,
                        ["bark_light", "bark_dark"])
    corners = [(BARN_X0, BARN_Y0), (BARN_X1, BARN_Y0), (BARN_X0, BARN_Y1), (BARN_X1, BARN_Y1)]
    for i, (x, y) in enumerate(corners):
        parts.append(pc.part(f"barn_post{i}", (x - 0.09, y - 0.09, 0.03), (x + 0.09, y + 0.09, 2.7),
                             "bark_dark"))
    parts.append(pc.part("barn_plate_back", (BARN_X0 - 0.1, BARN_Y0 - 0.02, WALL_H),
                         (BARN_X1 + 0.1, BARN_Y0 + 0.14, WALL_H + 0.15), "bark_dark"))
    parts.append(pc.part("barn_plate_front", (BARN_X0 - 0.1, BARN_Y1 - 0.14, WALL_H),
                         (BARN_X1 + 0.1, BARN_Y1 + 0.02, WALL_H + 0.15), "bark_dark"))
    parts.append(pc.ridge_beam("barn_ridge_beam", (ROOF_CENTRE_X, RIDGE_Y, RIDGE_Z), 0, BARN_X1 - BARN_X0 + 0.2))
    parts.append(pc.part("eave_front", (BARN_X0 - 0.1, EAVE_FRONT_Y - 0.04, 2.36),
                         (BARN_X1 + 0.1, EAVE_FRONT_Y + 0.04, 2.46), "bark_light"))
    parts.append(pc.part("eave_back", (BARN_X0 - 0.1, EAVE_BACK_Y - 0.04, 2.36),
                         (BARN_X1 + 0.1, EAVE_BACK_Y + 0.04, 2.46), "bark_light"))
    for eave_y in (EAVE_BACK_Y, EAVE_FRONT_Y):
        parts += pc.rafter_tails(f"barn_{eave_y:.0f}", (ROOF_CENTRE_X, eave_y, WALL_H), 0,
                                 BARN_X1 - BARN_X0)
    return parts


def name_board_parts():
    """Name board hung from the front plate on two chains, with a white panel and letter strokes."""
    parts = [
        pc.part("name_chain_l", (-3.4, -1.69, 2.3), (-3.36, -1.67, 2.45), "metal"),
        pc.part("name_chain_r", (-1.8, -1.69, 2.3), (-1.76, -1.67, 2.45), "metal"),
        pc.part("name_board", (-3.6, -1.72, 1.95), (-1.6, -1.66, 2.3), "wood_crate"),
        pc.part("name_panel", (-3.45, -1.66, 2.0), (-1.75, -1.65, 2.25), "white"),
    ]
    for i in range(6):  # letter strokes
        x = -3.3 + i * 0.25
        parts.append(pc.part(f"name_letter{i}", (x, -1.65, 2.06), (x + 0.04, -1.64, 2.19), "bark_dark"))
    return parts


def stall_parts():
    parts = [
        pc.part("stall_bedding", (-4.7, -4.1, 0.1), (-1.3, -2.1, 0.2), "wheat_gold"),
        pc.part("stall_side", (-1.25, -4.2, 0.03), (-1.15, -2.0, 1.6), "bark_light", "both"),
        pc.part("stall_side_top", (-1.25, -4.2, 1.6), (-1.15, -2.0, 1.7), "bark_dark"),
        pc.part("stall_door_l", (-4.8, -2.05, 0.03), (-3.7, -1.95, 1.6), "bark_light", "both"),
        pc.part("stall_door_r", (-2.3, -2.05, 0.03), (-1.2, -1.95, 1.6), "bark_light", "both"),
        pc.part("stall_door_rail", (-3.7, -2.05, 1.4), (-2.3, -1.95, 1.5), "bark_dark"),
        pc.part("stall_door_hinge", (-3.75, -2.08, 0.6), (-3.65, -1.92, 0.7), "metal"),
    ]
    for i in range(4):  # slats above the half-door
        x = -3.6 + i * 0.35
        parts.append(pc.part(f"stall_slat{i}", (x, -2.05, 1.5), (x + 0.1, -1.95, 1.6), "bark_dark"))
    parts += hay_rack_parts()
    return parts


def hay_rack_parts():
    """Hay rack against the stall partition: frame, slats, and hay in the rack. The frame is solid."""
    parts = [
        pc.part("rack_frame", (-1.75, -3.9, 0.03), (-1.35, -2.5, 1.5), "bark_dark", "col"),
        pc.part("rack_top", (-1.75, -3.9, 1.5), (-1.35, -2.5, 1.56), "bark_light"),
        pc.part("rack_base", (-1.75, -3.9, 0.03), (-1.35, -2.5, 0.1), "bark_light"),
        pc.part("rack_hay", (-1.7, -3.85, 0.95), (-1.42, -2.55, 1.45), "wheat_gold"),
    ]
    y = -3.9
    for i in range(7):  # vertical slats on the front of the rack
        parts.append(pc.part(f"rack_slat{i}", (-1.66, y + 0.04, 0.8), (-1.54, y + 0.1, 1.5), "bark_light"))
        y += 0.2
    return parts


def yard_parts():
    parts = [pc.part("yard_dirt", (-5.4, -4.4, 0.0), (5.4, 4.4, 0.03), "dirt")]
    # feed trough: hollow box with water inside
    tx0, tx1, ty0, ty1 = 1.2, 2.6, -2.2, -1.6
    parts += [
        pc.part("trough_back", (tx0, ty0, 0.03), (tx1, ty0 + 0.1, 0.45), "wood_crate"),
        pc.part("trough_front", (tx0, ty1 - 0.1, 0.03), (tx1, ty1, 0.45), "wood_crate"),
        pc.part("trough_left", (tx0, ty0, 0.03), (tx0 + 0.1, ty1, 0.45), "wood_crate"),
        pc.part("trough_right", (tx1 - 0.1, ty0, 0.03), (tx1, ty1, 0.45), "wood_crate"),
        pc.part("trough_bottom", (tx0, ty0, 0.03), (tx1, ty1, 0.08), "bark_dark"),
        pc.part("trough_water", (tx0 + 0.1, ty0 + 0.1, 0.2), (tx1 - 0.1, ty1 - 0.1, 0.36), "water_blue"),
    ]
    # lantern on a hook post by the barn
    parts += [
        pc.part("lamp_post", (0.95, -1.75, 0.03), (1.05, -1.65, 2.2), "bark_dark"),
        pc.part("lamp_hook", (0.9, -1.9, 2.15), (1.1, -1.6, 2.25), "metal"),
        pc.part("lantern_body", (0.9, -1.95, 1.85), (1.1, -1.75, 2.05), "brass"),
        pc.part("lantern_cap", (0.88, -1.97, 2.05), (1.12, -1.73, 2.09), "rust"),
    ]
    # sacks
    parts += [
        pc.part("sack_a", (-3.9, 2.0, 0.0), (-3.2, 2.6, 0.5), "canvas_khaki"),
        pc.part("sack_b", (-3.2, 2.2, 0.0), (-2.5, 2.8, 0.4), "canvas_khaki"),
        pc.part("sack_c", (-3.5, 2.1, 0.5), (-2.9, 2.5, 0.85), "cloth_olive"),
    ]
    # saddle rack on the barn front, with saddle, bridle and halter
    parts += [
        pc.part("rack_post_l", (-0.95, -1.78, 0.03), (-0.85, -1.68, 1.9), "bark_dark"),
        pc.part("rack_post_r", (-0.35, -1.78, 0.03), (-0.25, -1.68, 1.9), "bark_dark"),
        pc.part("rack_bar", (-0.95, -1.8, 1.85), (-0.25, -1.66, 1.95), "bark_light"),
        pc.part("saddle_seat", (-0.85, -1.82, 1.5), (-0.35, -1.66, 1.7), "leather"),
        pc.part("saddle_horn", (-0.7, -1.9, 1.7), (-0.5, -1.82, 1.8), "leather"),
        pc.part("bridle_strap", (-0.22, -1.8, 1.2), (-0.18, -1.72, 1.85), "leather"),
        pc.part("halter_strap", (-0.62, -1.84, 1.05), (-0.52, -1.78, 1.4), "leather"),
        pc.part("halter_noseband", (-0.66, -1.84, 1.25), (-0.48, -1.8, 1.31), "leather"),
    ]
    # wheelbarrow by the fence
    parts += [
        pc.part("barrow_tub", (-1.8, 1.1, 0.35), (-0.9, 1.9, 0.6), "rust"),
        pc.part("barrow_handle_l", (-1.85, 0.6, 0.3), (-1.75, 0.7, 0.45), "bark_dark"),
        pc.part("barrow_handle_r", (-1.85, 1.0, 0.3), (-1.75, 1.1, 0.45), "bark_dark"),
        pc.part("barrow_wheel", (-1.1, 0.95, 0.0), (-0.95, 1.05, 0.3), "tire_black"),
    ]
    return parts


def build(model):
    pc.build_parts(model, barn_parts() + stall_parts() + yard_parts() + name_board_parts())
    pc.build_parts(model, pc.pen_fence("stable_fence", HALF_X, HALF_Y, FENCE_H, GATE_GAP))
    for name, centre, radius, length, axis in BALES:
        pc.round_bale(model, name, centre, radius, length, axis)
    # roof: plank rows on two slopes, ridge along X, eaves front and back
    for eave_y in (EAVE_BACK_Y, EAVE_FRONT_Y):
        pc.roof_rows(model, (ROOF_CENTRE_X, RIDGE_Y, RIDGE_Z), (ROOF_CENTRE_X, eave_y, WALL_H),
                     (1.0, 0.0, 0.0), BARN_X1 - BARN_X0 + 0.2, ["bark_dark", "bark_light"])
    # water bucket with water in it
    model.add(common.make_frustum(0.16, 0.2, 0.0, 0.4, segments=8, center=(3.3, -2.0), color="metal"))
    model.add(common.make_frustum(0.18, 0.18, 0.3, 0.33, segments=8, center=(3.3, -2.0), color="water_blue"))
    # saddle ring on the halter
    model.add(common.make_frustum(0.05, 0.05, 0.95, 1.05, segments=8, center=(-0.57, -1.81), color="metal"))
    # two tyres with dark centres
    for cx, cy, z in ((3.8, -3.2, 0.0), (3.8, -3.2, 0.22), (4.25, -3.6, 0.0)):
        model.add(common.make_frustum(0.38, 0.38, z, z + 0.22, segments=8, center=(cx, cy), color="tire_black"))
        model.add(common.make_frustum(0.2, 0.2, z + 0.222, z + 0.23, segments=8, center=(cx, cy), color="soot"))
    pc.ground_detail(model, HALF_X, HALF_Y, GATE_GAP, marks="hoof")


def main():
    view = pc.preview_view((1.0, 1.0, 0.8))
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, top_preview=True, view=view) else 1


if __name__ == "__main__":
    sys.exit(main())
