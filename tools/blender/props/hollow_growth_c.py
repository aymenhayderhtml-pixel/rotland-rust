"""hollow_growth_c: wall/corner organic vein fan with tiered spore shelves (~1.6 m wide, 2-6k tris)."""
import math
import os
import random
import sys

import bmesh
from mathutils import Vector

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "hollow_growth_c", "props", 6000


def _swept_vein(points, radii, segments, rib_amp=0.10, rib_count=3, base_color="blood_dark", ridge_color="soda_purple"):
    bm = common.new_bm()
    rings = []
    n_pts = len(points)
    for idx, (pt, r) in enumerate(zip(points, radii)):
        p_prev = points[max(0, idx - 1)]
        p_next = points[min(n_pts - 1, idx + 1)]
        tangent = (p_next - p_prev).normalized()
        ref = Vector((0.0, 0.0, 1.0)) if abs(tangent.z) < 0.92 else Vector((1.0, 0.0, 0.0))
        u_axis = ref.cross(tangent).normalized()
        v_axis = tangent.cross(u_axis).normalized()
        t = idx / max(1, n_pts - 1)
        ring = []
        for s in range(segments):
            ang = 2.0 * math.pi * s / segments + 0.7 * t
            rib = 1.0 + rib_amp * math.cos(rib_count * (2.0 * math.pi * s / segments))
            pos = pt + (u_axis * math.cos(ang) + v_axis * math.sin(ang)) * (r * rib)
            ring.append(bm.verts.new(pos))
        rings.append(ring)

    for r_idx in range(len(rings) - 1):
        r0, r1 = rings[r_idx], rings[r_idx + 1]
        for s in range(segments):
            ns = (s + 1) % segments
            face = bm.faces.new([r0[s], r0[ns], r1[ns], r1[s]])
            col = ridge_color if math.cos(rib_count * (2.0 * math.pi * (s + 0.5) / segments)) < -0.2 else base_color
            common.paint_faces(bm, [face], col)

    common.paint_faces(bm, [bm.faces.new(list(reversed(rings[0])))], base_color)
    common.paint_faces(bm, [bm.faces.new(rings[-1])], base_color)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def _shelf_fungus(center, width, depth, thickness, tilt_x, yaw, color="blood_dark", rim_color="car_red"):
    """Layered semicircular organic shelf/ridge plate."""
    bm = common.new_bm()
    n_arc = 14
    top_rim = []
    bot_rim = []
    top_mid = bm.verts.new((0.0, depth * 0.15, thickness * 0.45))
    bot_mid = bm.verts.new((0.0, depth * 0.15, -thickness * 0.45))

    for i in range(n_arc + 1):
        t = i / n_arc
        ang = -math.pi * 0.48 + math.pi * 0.96 * t
        ripple = 1.0 + 0.12 * math.sin(t * math.pi * 5.0)
        x = math.sin(ang) * width * 0.5 * ripple
        y = math.cos(ang) * depth * ripple
        z_wave = 0.03 * math.sin(t * math.pi * 4.0)
        top_rim.append(bm.verts.new((x, y, thickness * 0.3 + z_wave)))
        bot_rim.append(bm.verts.new((x, y, -thickness * 0.3 + z_wave)))

    for i in range(n_arc):
        f_top = bm.faces.new([top_mid, top_rim[i + 1], top_rim[i]])
        f_bot = bm.faces.new([bot_mid, bot_rim[i], bot_rim[i + 1]])
        f_rim = bm.faces.new([bot_rim[i], top_rim[i], top_rim[i + 1], bot_rim[i + 1]])
        common.paint_faces(bm, [f_top, f_bot], color)
        common.paint_faces(bm, [f_rim], rim_color)

    f_back = bm.faces.new([top_mid, top_rim[0], bot_rim[0], bot_mid])
    f_back2 = bm.faces.new([top_mid, bot_mid, bot_rim[-1], top_rim[-1]])
    common.paint_faces(bm, [f_back, f_back2], "soda_purple")
    common.transform(bm, loc=center, rot=(tilt_x, 0.0, yaw))
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def build(model):
    rng = random.Random(303)
    # Central ruptured node mass
    model.add(common.make_icosphere(
        subdiv=3, jitter=0.22, seed=71, radius=(0.34, 0.24, 0.32),
        loc=(0.0, 0.0, 0.34), color="soda_purple",
    ))
    for i in range(8):
        ang = rng.uniform(-1.3, 1.3)
        z = rng.uniform(0.14, 0.62)
        rad = rng.uniform(0.06, 0.11)
        model.add(common.make_icosphere(
            subdiv=2, jitter=0.16, seed=80 + i, radius=(rad, rad * 0.9, rad),
            loc=(0.24 * math.sin(ang), 0.14 + 0.08 * math.cos(ang), z),
            color="car_red" if i % 3 == 0 else "blood_dark",
        ))

    # 3 tiered organic shelves jutting forward (+Y)
    model.add(_shelf_fungus((0.0, 0.08, 0.26), 0.72, 0.40, 0.08, 0.18, 0.05, "blood_dark", "car_red"))
    model.add(_shelf_fungus((-0.18, 0.06, 0.48), 0.56, 0.34, 0.07, 0.22, 0.28, "soda_purple", "shirt_red"))
    model.add(_shelf_fungus((0.20, 0.05, 0.64), 0.48, 0.30, 0.06, 0.15, -0.25, "blood_dark", "car_red"))

    # 9 sweeping arterial veins fanning sideways and upward across a cluster
    for i in range(9):
        t_fan = (i / 8.0) - 0.5
        yaw = t_fan * 2.1 + rng.uniform(-0.1, 0.1)
        pitch = rng.uniform(-0.25, 0.65)
        length = rng.uniform(0.65, 1.05)
        pts = []
        radii = []
        for k in range(14):
            t = k / 13.0
            d = 0.12 + length * t
            wiggle = 0.08 * math.sin(t * math.pi * 2.0 + i)
            x = d * math.sin(yaw) + wiggle
            y = 0.08 + 0.18 * math.sin(t * math.pi) + 0.10 * t
            z = max(0.02, 0.34 + d * math.sin(pitch) - 0.18 * (t ** 2))
            pts.append(Vector((x, y, z)))
            radii.append(max(0.014, 0.068 * (1.0 - 0.80 * t)))
        model.add(_swept_vein(
            pts, radii, segments=8,
            base_color="blood_dark" if i % 2 == 0 else "shirt_red",
            ridge_color="soda_purple",
        ))

        if i % 2 == 0:
            p0 = pts[6]
            f_pts = []
            f_rad = []
            for k in range(9):
                ft = k / 8.0
                f_pts.append(Vector((
                    p0.x + 0.38 * ft * math.sin(yaw + 0.45),
                    p0.y + 0.08 * math.sin(ft * math.pi),
                    max(0.015, p0.z - 0.24 * ft),
                )))
                f_rad.append(max(0.010, 0.036 * (1.0 - 0.80 * ft)))
            model.add(_swept_vein(
                f_pts, f_rad, segments=6,
                base_color="car_red", ridge_color="soda_purple",
            ))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
