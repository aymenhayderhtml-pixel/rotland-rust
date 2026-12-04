"""camp_stable: horse pen at camp (11 x 9 m yard, open-fronted wood barn with one stall).

Features:
- Yard fence on all four sides, 2.4 m gate gap in the middle of the +Y (front) side.
- Barn shell at the back-left corner: board walls, corner posts, plates, two-slope roof, open front.
- One stall (partition, half-door, bedding, hay bales), hay stack, feed trough, water bucket,
  lantern on a hook post, two tyres and sacks as clutter.
- Colliders: barn walls, stall boards, fence runs (not the hay, trough or clutter).
Budget: 4500 triangles.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import camp_pen_common as pc  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_stable", "buildings", 4500
HALF_X, HALF_Y = 5.5, 4.5  # data: camp_layout.json stableHalf (the pen zone)
GATE_GAP = 2.4  # gate gap on the +Y side
FENCE_H = 1.3
WALL_H = 2.45
BARN_X0, BARN_X1 = -5.0, 0.6
BARN_Y0, BARN_Y1 = -4.4, -1.6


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


def hay_bale(name, x0, y0, z0, length=0.9, depth=0.5, h=0.45):
    """Square hay bale along X with two binding straps."""
    parts = [pc.part(name, (x0, y0, z0), (x0 + length, y0 + depth, z0 + h), "wheat_gold")]
    for j, fx in enumerate((0.2, 0.7)):
        parts.append(pc.part(f"{name}_strap{j}", (x0 + fx - 0.03, y0 - 0.01, z0),
                             (x0 + fx + 0.03, y0 + depth + 0.01, z0 + h), "bark_dark"))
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
    parts.append(pc.part("barn_ridge_cap", (BARN_X0 - 0.1, -3.05, 3.0),
                         (BARN_X1 + 0.1, -2.85, 3.15), "bark_light"))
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
    parts += hay_bale("stall_bale_a", -4.4, -4.0, 0.2)
    parts += hay_bale("stall_bale_b", -4.4, -3.3, 0.2)
    parts += hay_bale("stall_bale_c", -4.0, -4.0, 0.65)
    return parts


def yard_parts():
    parts = [pc.part("yard_dirt", (-5.4, -4.4, 0.0), (5.4, 4.4, 0.03), "dirt")]
    parts += [  # hay stack by the barn door
        *hay_bale("stack_a", -0.3, -3.9, 0.03),
        *hay_bale("stack_b", -0.3, -3.3, 0.03),
        *hay_bale("stack_c", -0.25, -3.6, 0.48),
    ]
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
    # sacks and a tarp
    parts += [
        pc.part("sack_a", (-3.9, 2.0, 0.0), (-3.2, 2.6, 0.5), "canvas_khaki"),
        pc.part("sack_b", (-3.2, 2.2, 0.0), (-2.5, 2.8, 0.4), "canvas_khaki"),
        pc.part("sack_c", (-3.5, 2.1, 0.5), (-2.9, 2.5, 0.85), "cloth_olive"),
    ]
    # saddle rack on the barn front, with a saddle and a bridle hanging from it
    parts += [
        pc.part("rack_post_l", (-0.95, -1.78, 0.03), (-0.85, -1.68, 1.9), "bark_dark"),
        pc.part("rack_post_r", (-0.35, -1.78, 0.03), (-0.25, -1.68, 1.9), "bark_dark"),
        pc.part("rack_bar", (-0.95, -1.8, 1.85), (-0.25, -1.66, 1.95), "bark_light"),
        pc.part("saddle_seat", (-0.85, -1.82, 1.5), (-0.35, -1.66, 1.7), "leather"),
        pc.part("saddle_horn", (-0.7, -1.9, 1.7), (-0.5, -1.82, 1.8), "leather"),
        pc.part("bridle_strap", (-0.22, -1.8, 1.2), (-0.18, -1.72, 1.85), "leather"),
    ]
    # wheelbarrow tub and legs by the fence
    parts += [
        pc.part("barrow_tub", (-1.8, 1.1, 0.35), (-0.9, 1.9, 0.6), "rust"),
        pc.part("barrow_handle_l", (-1.85, 0.6, 0.3), (-1.75, 0.7, 0.45), "bark_dark"),
        pc.part("barrow_handle_r", (-1.85, 1.0, 0.3), (-1.75, 1.1, 0.45), "bark_dark"),
        pc.part("barrow_wheel", (-1.1, 0.95, 0.0), (-0.95, 1.05, 0.3), "tire_black"),
    ]
    # eave boards and loose straw on the yard
    parts += [
        pc.part("eave_front", (BARN_X0 - 0.1, -1.5, 2.36), (BARN_X1 + 0.1, -1.42, 2.46), "bark_light"),
        pc.part("eave_back", (BARN_X0 - 0.1, -4.5, 2.36), (BARN_X1 + 0.1, -4.42, 2.46), "bark_light"),
    ]
    for i, (x, y) in enumerate(((-2.2, 0.3), (-1.7, -0.5), (0.4, 0.9), (2.1, 0.2),
                                (3.0, 1.4), (-3.1, -0.8), (1.0, 2.6), (-0.6, 3.4))):
        parts.append(pc.part(f"straw{i}", (x, y, 0.03), (x + 0.45, y + 0.12, 0.07), "wheat_gold"))
    return parts


def build(model):
    pc.build_parts(model, barn_parts() + stall_parts() + yard_parts())
    pc.build_parts(model, pc.pen_fence("stable_fence", HALF_X, HALF_Y, FENCE_H, GATE_GAP))
    # roof: two slopes, ridge along X, eaves front and back
    ridge_y, ridge_z = -2.95, 3.0
    for eave_y in (-4.45, -1.45):
        pc.add_roof(model, (-2.2, ridge_y, ridge_z), (-2.2, eave_y, WALL_H),
                    (1.0, 0.0, 0.0), BARN_X1 - BARN_X0 + 0.2, "bark_dark")
    # water bucket with water in it
    model.add(common.make_frustum(0.16, 0.2, 0.0, 0.4, segments=8, center=(3.3, -2.0), color="metal"))
    model.add(common.make_frustum(0.18, 0.18, 0.3, 0.33, segments=8, center=(3.3, -2.0), color="water_blue"))
    # two tyres with dark centres
    for cx, cy, z in ((3.8, -3.2, 0.0), (3.8, -3.2, 0.22), (4.25, -3.6, 0.0)):
        model.add(common.make_frustum(0.38, 0.38, z, z + 0.22, segments=8, center=(cx, cy), color="tire_black"))
        model.add(common.make_frustum(0.2, 0.2, z + 0.222, z + 0.23, segments=8, center=(cx, cy), color="soot"))


def main():
    view = pc.preview_view((1.0, 1.0, 0.8))
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, top_preview=True, view=view) else 1


if __name__ == "__main__":
    sys.exit(main())
