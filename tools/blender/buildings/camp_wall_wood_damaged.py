"""camp_wall_wood_damaged: 4 m damaged log palisade (3-log gap, snapped/splintered logs, fallen logs, loose rail, scorch, claws).

Wall SECTIONS that tile in a row along X: 4 m long (-2.0 to +2.0), centered on X, thickness along Y.
+Y is the outside face, -Y is the inside camp face (with walkway).
Colliders: SAME solid palisade wall and walkway deck as camp_wall_wood (damaged = still standing and solid).
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_wall_wood_damaged", "buildings", 1200
LENGTH = 4.0
HALF_L = LENGTH / 2.0  # 2.0 m
AVG_HEIGHT = 2.6
NUM_LOGS = 16
LOG_R = 0.13
LOG_DIAMETER = 0.25  # spacing between logs: 4.0 / 16 = 0.25 m

# Match camp_wall_wood origin/colliders even with fallen logs extending on +Y
WALL_GRIP = (0.0, -0.135, 0.0)


def _add_splintered_top(model, cx, cy, h, seed_idx):
    """Add fresh wood core and 3 jagged splinters atop a snapped log."""
    core = common.make_frustum(LOG_R * 0.78, LOG_R * 0.72, h - 0.01, h + 0.025, segments=6,
                               center=(cx, cy), rot_z=seed_idx * 0.5, color="wood_crate")
    model.add(core)
    offsets = [
        (-0.05, 0.03, 0.26, 0.16, -0.10),
        (0.05, -0.02, 0.32, -0.18, 0.12),
        (0.00, 0.05, 0.20, 0.10, 0.20),
    ]
    for idx, (ox, oy, sp_h, rx, ry) in enumerate(offsets):
        col = "wood_crate" if idx % 2 == 0 else "bark_light"
        splinter = common.make_frustum(0.036, 0.006, 0.0, sp_h, segments=4, color=col)
        common.transform(splinter, loc=(cx + ox, cy + oy, h - 0.02), rot=(rx, ry, seed_idx + idx))
        model.add(splinter)


def _add_fallen_log(model, loc, rot, length, r, color, scorch=False):
    """Horizontal fallen log lying on the ground with a splintered end."""
    log = common.make_frustum(r, r, -length * 0.5, length * 0.5, segments=6, color=color)
    common.transform(log, loc=loc, rot=rot)
    model.add(log)
    # Splintered tip at one end
    tip = common.make_frustum(r * 0.75, 0.015, length * 0.5 - 0.02, length * 0.5 + 0.18, segments=5, color="wood_crate")
    common.transform(tip, loc=loc, rot=rot)
    model.add(tip)
    if scorch:
        band = common.make_frustum(r + 0.025, r + 0.025, -0.16, 0.18, segments=6, color="rock_dark")
        common.transform(band, loc=loc, rot=rot)
        model.add(band)


def _add_claw_marks(model, cx, cy_front, z_center, tilt=0.38):
    """Three parallel diagonal gouge scratches proud of the log front face (+Y)."""
    for s in (-1, 0, 1):
        scratch = common.make_box((0.022, 0.025, 0.42), color="wood_crate")
        common.transform(scratch, loc=(cx + s * 0.045, cy_front + 0.022, z_center), rot=(0.0, tilt, 0.0))
        model.add(scratch)


def build(model):
    k = kit.Kit(model)

    heights = [
        2.58, 2.64, 1.32, 2.68, 1.05, 0.0, 0.0, 0.0,
        1.18, 2.59, 2.70, 2.54, 1.55, 2.58, 2.67, 2.56
    ]
    colors = ["bark_light", "bark_dark"]
    missing = {5, 6, 7}
    snapped = {2, 4, 8, 12}
    crooked = {3: (0.05, -0.06), 9: (-0.04, 0.07)}
    cy = 0.08

    # 1. Vertical logs along X (-2.0 to +2.0)
    for i in range(NUM_LOGS):
        if i in missing:
            continue
        cx = -HALF_L + 0.125 + i * LOG_DIAMETER
        h = heights[i]
        color = colors[i % 2]
        rot_z = (i * 0.72) % math.pi

        if i in snapped:
            body = common.make_frustum(LOG_R, LOG_R, 0.0, h, segments=6,
                                       center=(cx, cy), rot_z=rot_z, color=color)
            model.add(body)
            _add_splintered_top(model, cx, cy, h, i)
        else:
            tip_h = 0.45
            body_h = h - tip_h
            body = common.make_frustum(LOG_R, LOG_R, 0.0, body_h, segments=6,
                                       center=(0.0, 0.0), rot_z=rot_z, color=color)
            tip = common.make_frustum(LOG_R, 0.0, body_h, h, segments=6,
                                      center=(0.0, 0.0), rot_z=rot_z, color=color)
            tilt = crooked.get(i, (0.0, 0.0))
            # Lift tilted logs slightly so base edges never dip below z = 0
            common.transform(body, loc=(cx, cy, 0.015 if tilt != (0.0, 0.0) else 0.0), rot=(tilt[0], tilt[1], 0.0))
            common.transform(tip, loc=(cx, cy, 0.015 if tilt != (0.0, 0.0) else 0.0), rot=(tilt[0], tilt[1], 0.0))
            model.add(body)
            model.add(tip)

    # 2. Horizontal lashing cross-rails on inside face (-Y)
    rail_y0 = cy - LOG_R - 0.08
    rail_y1 = cy - LOG_R
    rail_yc = (rail_y0 + rail_y1) * 0.5
    # Lower rail broken at the 3-log gap
    k.box((-HALF_L + 0.01, rail_y0, 0.65), (-0.76, rail_y1, 0.77), "bark_dark")
    k.box((-0.02, rail_y0, 0.65), (HALF_L - 0.01, rail_y1, 0.77), "bark_dark")

    # Upper rail: left stub intact, right rail detached on its left end and hanging down at an angle
    k.box((-HALF_L + 0.01, rail_y0, 1.95), (-0.95, rail_y1, 2.07), "bark_dark")
    loose_len = 1.92
    loose_rail = common.make_box((loose_len, 0.08, 0.12), color="bark_dark")
    # Pivot near x = 1.95, z = 2.01; negative rot_y lowers the -X end down toward the gap
    angle = 0.44
    dx = loose_len * 0.5 * math.cos(angle)
    dz = loose_len * 0.5 * math.sin(angle)
    common.transform(loose_rail, loc=(1.95 - dx, rail_yc - 0.025, 2.01 - dz), rot=(0.0, -angle, 0.0))
    model.add(loose_rail)

    # 3. Outside ground sleeper / anchor log (+Y side), broken around the gap
    sill_y0 = cy + LOG_R
    sill_y1 = sill_y0 + 0.14
    k.box((-HALF_L + 0.01, sill_y0, 0.0), (-0.82, sill_y1, 0.22), "bark_dark")
    k.box((0.02, sill_y0, 0.0), (HALF_L - 0.01, sill_y1, 0.22), "bark_dark")

    # 4. Inside walkway plank (z = 1.30), missing plank section near gap
    walk_z = 1.30
    walk_th = 0.08
    walk_y0 = rail_y0 - 0.44
    k.box((-HALF_L + 0.01, walk_y0, walk_z - walk_th), (-0.75, rail_y0 + 0.02, walk_z), "wood_crate")
    k.box((-0.05, walk_y0, walk_z - walk_th), (HALF_L - 0.01, rail_y0 + 0.02, walk_z), "wood_crate")
    k.box((-HALF_L + 0.01, walk_y0, walk_z - walk_th - 0.08),
          (HALF_L - 0.01, walk_y0 + 0.10, walk_z - walk_th), "bark_dark")

    for px in (-1.5, 0.0, 1.5):
        k.box((px - 0.06, walk_y0 + 0.01, 0.0), (px + 0.06, walk_y0 + 0.09, walk_z - walk_th - 0.08), "bark_dark")
        k.box((px - 0.04, walk_y0 + 0.10, walk_z - walk_th - 0.15),
              (px + 0.04, rail_y0, 0.45), "bark_light")

    # Access ladder with a missing rung and crooked side
    k.ladder(-0.8, walk_y0 - 0.02, walk_z + 0.04, color="bark_light", half_w=0.22, rung_gap=0.35)

    # 5. Two fallen logs lying at the outside foot (+Y)
    _add_fallen_log(model, loc=(-0.42, 0.52, 0.14), rot=(0.0, math.pi * 0.5, 0.30),
                    length=1.45, r=0.12, color="bark_light", scorch=True)
    _add_fallen_log(model, loc=(0.72, 0.58, 0.13), rot=(0.0, math.pi * 0.5, -0.35),
                    length=1.22, r=0.115, color="bark_dark", scorch=False)

    # 6. Dark scorch patches (rock_dark), pushed 2.5 cm proud of log/sleeper faces
    for idx, z0, z1 in ((3, 0.55, 1.35), (4, 0.35, 1.00), (8, 0.25, 0.95), (9, 0.85, 1.55), (11, 0.40, 0.95)):
        cx = -HALF_L + 0.125 + idx * LOG_DIAMETER
        collar = common.make_frustum(LOG_R + 0.025, LOG_R + 0.025, z0, z1, segments=6,
                                     center=(cx, cy), rot_z=(idx * 0.72) % math.pi, color="rock_dark")
        model.add(collar)
    # Scorch blotch proud of ground sleeper front
    k.box((-1.35, sill_y1, 0.02), (-0.88, sill_y1 + 0.025, 0.19), "rock_dark")
    k.box((0.15, sill_y1, 0.02), (0.68, sill_y1 + 0.025, 0.20), "rock_dark")

    # 7. Claw-mark scratches on intact outside logs (+Y face, proud by ~2.5 cm)
    for idx, zc, tilt in ((1, 1.45, 0.36), (10, 1.55, -0.32), (13, 1.25, 0.40)):
        cx = -HALF_L + 0.125 + idx * LOG_DIAMETER
        _add_claw_marks(model, cx, cy + LOG_R, zc, tilt=tilt)

    # 8. Colliders: IDENTICAL to camp_wall_wood
    k.collider((-HALF_L, -0.08, 0.0), (HALF_L, 0.24, AVG_HEIGHT), base="palisade")
    k.collider((-HALF_L, walk_y0, 0.0), (HALF_L, rail_y1, walk_z), base="walkway")


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, grip=WALL_GRIP, view=kit.FRONT_VIEW) else 1


if __name__ == "__main__":
    sys.exit(main())
