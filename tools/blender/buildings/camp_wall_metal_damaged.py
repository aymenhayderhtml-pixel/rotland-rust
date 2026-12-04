"""camp_wall_metal_damaged: 4 m damaged corrugated metal wall (bent/torn sheets, jagged hole, leaning post, dangling wire, rust, dropped sheet).

Tiling along X (-2.0 to +2.0), centered on X, thickness along Y.
+Y is outside, -Y is inside.
Colliders: SAME solid metal wall as camp_wall_metal.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import bmesh  # noqa: E402
import common  # noqa: E402
import kit  # noqa: E402

NAME, CATEGORY, BUDGET = "camp_wall_metal_damaged", "buildings", 1200
LENGTH = 4.0
HALF_L = LENGTH / 2.0  # 2.0 m
HEIGHT = 3.0

# Match camp_wall_metal origin/collider alignment
WALL_GRIP = (0.0, -0.0775, 0.0)


def _build_corrugated_sheet(lo_x, hi_x, z0, z1, waves=8, rows=3):
    """Build a corrugated metal sheet with zigzag profile."""
    bm = common.new_bm()
    n_pts = waves * 2 + 1
    dx = (hi_x - lo_x) / (n_pts - 1)

    z_rows = [z0 + (z1 - z0) * (r / rows) for r in range(rows + 1)]
    verts_grid = []

    for z in z_rows:
        row = []
        for i in range(n_pts):
            x = lo_x + i * dx
            y = 0.02 if (i % 2 == 1) else -0.015
            row.append(bm.verts.new((x, y, z)))
        verts_grid.append(row)

    bm.verts.ensure_lookup_table()
    for r in range(len(z_rows) - 1):
        for i in range(n_pts - 1):
            v0 = verts_grid[r][i]
            v1 = verts_grid[r][i + 1]
            v2 = verts_grid[r + 1][i + 1]
            v3 = verts_grid[r + 1][i]
            face = bm.faces.new((v0, v1, v2, v3))
            col = "metal" if (r + i) % 4 != 0 else "rock_dark"
            common.paint_faces(bm, [face], col)

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def _add_tilted_box(model, size, pivot, offset_from_pivot, rot, color):
    """Box rotated around `pivot`."""
    bm = common.make_box(size, loc=offset_from_pivot, color=color)
    common.transform(bm, loc=pivot, rot=rot)
    model.add(bm)


def build(model):
    k = kit.Kit(model)

    # 1. Corrugated panels leaving a jagged hole at x = -0.55..0.55, z = 0.85..2.05
    # Left panel (-2.0..-0.55, full height)
    model.add(_build_corrugated_sheet(-HALF_L, -0.55, 0.05, HEIGHT, waves=7, rows=3))
    # Lower-right panel (0.55..2.0, z = 0.05..1.65)
    model.add(_build_corrugated_sheet(0.55, HALF_L, 0.05, 1.65, waves=7, rows=2))
    # Lower-center under hole (-0.55..0.55, z = 0.05..0.85), buckled slightly outward
    low_c = _build_corrugated_sheet(-0.55, 0.55, 0.0, 0.80, waves=5, rows=1)
    common.transform(low_c, loc=(0.0, 0.03, 0.05), rot=(0.14, 0.0, 0.0))
    model.add(low_c)

    # Bent-outward sheet #1: upper center above hole (-0.55..0.55, z = 2.05..3.0), folded forward
    bent_top = _build_corrugated_sheet(-0.55, 0.55, -0.95, 0.0, waves=5, rows=1)
    common.transform(bent_top, loc=(0.0, 0.02, 3.0), rot=(-0.38, 0.06, 0.04))
    model.add(bent_top)

    # Bent/torn-half-off sheet #2: upper right (0.55..2.0, z = 1.65..3.0), hanging outward at an angle
    torn_r = _build_corrugated_sheet(-1.40, 0.0, -1.35, 0.0, waves=6, rows=2)
    common.transform(torn_r, loc=(1.95, 0.02, 2.95), rot=(-0.28, 0.14, -0.45))
    model.add(torn_r)

    # Jagged metal teeth/shards rimming the hole (-0.55..0.55, z = 0.85..2.05)
    shards = [
        ((-0.55, 0.02, 1.15), (0.24, 0.03, 0.14), (0.1, 0.25, 0.38), "metal"),
        ((-0.52, 0.02, 1.55), (0.28, 0.03, 0.18), (-0.15, -0.20, 0.45), "rust_dark"),
        ((-0.55, 0.02, 1.88), (0.20, 0.03, 0.12), (0.2, 0.15, 0.25), "metal"),
        ((0.48, 0.02, 1.05), (0.26, 0.03, 0.16), (0.15, -0.25, -0.42), "rust_dark"),
        ((0.46, 0.02, 1.48), (0.30, 0.03, 0.15), (-0.2, 0.20, -0.35), "metal"),
        ((0.50, 0.02, 1.92), (0.22, 0.03, 0.14), (0.1, -0.15, -0.30), "gun_black"),
        ((-0.22, 0.04, 0.86), (0.18, 0.03, 0.20), (-0.42, 0.15, 0.05), "rust_dark"),
        ((0.20, 0.04, 0.86), (0.16, 0.03, 0.22), (-0.35, -0.20, -0.10), "metal"),
        ((-0.18, 0.08, 2.02), (0.16, 0.03, 0.20), (0.40, 0.18, 0.0), "rust_dark"),
        ((0.25, 0.06, 2.00), (0.18, 0.03, 0.18), (0.35, -0.22, 0.05), "metal"),
    ]
    for loc, size, rot, col in shards:
        s = common.make_box(size, color=col)
        common.transform(s, loc=loc, rot=rot)
        model.add(s)

    # 2. Structural steel posts: left & right upright, center post leaning
    post_h = 3.12
    k.box((-HALF_L, -0.08, 0.03), (-HALF_L + 0.07, 0.08, post_h), "gun_black")
    k.box((-HALF_L, -0.11, 0.0), (-HALF_L + 0.11, 0.11, 0.03), "rock_dark")
    k.box((HALF_L - 0.07, -0.08, 0.03), (HALF_L, 0.08, post_h), "gun_black")
    k.box((HALF_L - 0.11, -0.11, 0.0), (HALF_L, 0.11, 0.03), "rock_dark")

    # Leaning center post (x = 0.0)
    lean_rot = (0.18, 0.12, 0.0)
    _add_tilted_box(model, (0.14, 0.16, post_h), (0.0, 0.0, 0.03), (0.0, 0.0, post_h * 0.5), lean_rot, "gun_black")
    _add_tilted_box(model, (0.22, 0.22, 0.03), (0.0, 0.0, 0.0), (0.0, 0.0, 0.015), (0.05, 0.08, 0.0), "rock_dark")

    # 3. Horizontal steel cross-girts on inside face (-Y), middle girt broken at hole
    k.box((-HALF_L + 0.01, -0.07, 0.45), (HALF_L - 0.01, -0.03, 0.53), "gun_black")
    k.box((-HALF_L + 0.01, -0.07, 1.50), (-0.52, -0.03, 1.58), "gun_black")
    k.box((0.52, -0.07, 1.50), (HALF_L - 0.01, -0.03, 1.58), "gun_black")
    k.box((-HALF_L + 0.01, -0.07, 2.65), (0.65, -0.03, 2.73), "gun_black")

    # 4. Heavy rust patches (rust_dark + rust) pushed 2.5 cm proud of corrugation crests (+0.02)
    k.box((-1.55, 0.045, 0.45), (-0.75, 0.065, 1.55), "rust_dark")
    k.box((-1.45, 0.065, 0.70), (-0.95, 0.085, 1.35), "rust")
    k.box((-1.57, 0.065, 0.43), (-1.53, 0.088, 1.57), "gun_black")
    k.box((0.72, 0.045, 0.30), (1.75, 0.065, 1.25), "rust_dark")
    k.box((1.05, 0.065, 0.50), (1.65, 0.085, 1.05), "rust")
    k.box((-1.80, 0.045, 2.00), (-0.95, 0.065, 2.75), "red_paint")
    k.box((-1.65, 0.065, 2.15), (-1.15, 0.085, 2.55), "rust_dark")
    k.box((-1.90, 0.045, 0.06), (-0.65, 0.065, 0.32), "rust_dark")

    # 5. Outriggers & barbed wire hanging down
    # Left outrigger (intact)
    px = -HALF_L + 0.035
    k.box((px - 0.02, 0.0, 3.05), (px + 0.02, 0.06, 3.15), "gun_black")
    k.box((px - 0.017, 0.05, 3.15), (px + 0.017, 0.14, 3.27), "gun_black")
    k.box((px - 0.02, 0.12, 3.27), (px + 0.02, 0.22, 3.42), "gun_black")

    # Center outrigger leaning with center post
    _add_tilted_box(model, (0.04, 0.20, 0.34), (0.0, 0.0, 0.03), (0.0, 0.10, 3.22), lean_rot, "gun_black")

    # Right outrigger bent forward/down
    rx = HALF_L - 0.035
    _add_tilted_box(model, (0.04, 0.08, 0.28), (rx, 0.0, 3.08), (0.0, 0.04, 0.12), (0.65, 0.0, 0.0), "gun_black")

    # Left taut upper wire + sagging/hanging snapped wires
    k.box((-HALF_L + 0.01, 0.13, 3.29), (-0.15, 0.145, 3.305), "metal")
    # Hanging barbed wire strands drooping down front of wall
    dangling = [
        ((-1.25, 0.15, 2.65), (0.014, 0.014, 1.35), (0.12, 0.22, 0.0)),
        ((-0.45, 0.22, 2.55), (0.014, 0.014, 1.15), (-0.15, -0.35, 0.0)),
        ((0.40, 0.20, 2.45), (0.014, 0.014, 1.30), (0.18, 0.28, 0.0)),
        ((1.45, 0.18, 2.25), (0.014, 0.014, 1.45), (-0.10, -0.25, 0.0)),
    ]
    for loc, sz, rot in dangling:
        w = common.make_box(sz, color="metal")
        common.transform(w, loc=loc, rot=rot)
        model.add(w)
        # Barb points along dangling wire
        for bz in (-0.35, 0.0, 0.35):
            barb = common.make_box((0.035, 0.045, 0.035), color="gun_black")
            common.transform(barb, loc=(loc[0], loc[1], loc[2] + bz), rot=rot)
            model.add(barb)

    # 6. Inside diagonal kicker braces (-Y side)
    k.box((-1.98, -0.40, 0.035), (-1.92, -0.09, 1.40), "gun_black")
    _add_tilted_box(model, (0.06, 0.31, 1.36), (0.0, 0.0, 0.06), (0.0, -0.24, 0.72), lean_rot, "gun_black")
    k.box((1.92, -0.40, 0.035), (1.98, -0.09, 1.40), "gun_black")

    # 7. Dropped corrugated sheet lying on the outside ground (+Y)
    dropped = _build_corrugated_sheet(-0.65, 0.65, -0.42, 0.42, waves=6, rows=2)
    common.transform(dropped, loc=(0.35, 0.64, 0.11), rot=(-1.42, 0.06, 0.32))
    model.add(dropped)
    # Rust patch lying flat on top of the dropped sheet (built in XZ plane so -1.42 X rotation lays it flat)
    dropped_rust = common.make_box((0.48, 0.025, 0.32), loc=(0.0, 0.035, 0.0), color="rust_dark")
    common.transform(dropped_rust, loc=(0.32, 0.62, 0.12), rot=(-1.42, 0.06, 0.32))
    model.add(dropped_rust)

    # 8. Collider: IDENTICAL to camp_wall_metal
    k.collider((-HALF_L, -0.15, 0.0), (HALF_L, 0.15, HEIGHT), base="metal_wall")


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build, grip=WALL_GRIP, view=kit.FRONT_VIEW) else 1


if __name__ == "__main__":
    sys.exit(main())
