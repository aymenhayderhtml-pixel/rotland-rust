"""hollow_growth_a: spreading radial floor/surface vein cluster (~1.8 m wide, 2-6k tris)."""
import math
import os
import random
import sys

import bmesh
from mathutils import Vector

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "hollow_growth_a", "props", 6000


def _swept_vein(points, radii, segments, rib_amp=0.12, rib_count=3, base_color="blood_dark", ridge_color="soda_purple"):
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
            ang = 2.0 * math.pi * s / segments + 0.9 * t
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


def build(model):
    rng = random.Random(101)
    # Central knotted organic hub
    model.add(common.make_icosphere(
        subdiv=3, jitter=0.20, seed=11, radius=(0.30, 0.28, 0.17),
        loc=(0.0, 0.0, 0.10), color="blood_dark",
    ))
    for i in range(6):
        ang = 2.0 * math.pi * i / 6 + rng.uniform(-0.2, 0.2)
        dist = rng.uniform(0.14, 0.26)
        rad = rng.uniform(0.06, 0.11)
        col = ("soda_purple", "car_red", "shirt_red")[i % 3]
        model.add(common.make_icosphere(
            subdiv=2, jitter=0.16, seed=20 + i, radius=(rad, rad, rad * 0.85),
            loc=(dist * math.cos(ang), dist * math.sin(ang), 0.12 + rng.uniform(0.0, 0.08)), color=col,
        ))

    # 8 primary creeping veins + 10 forked branches
    for i in range(8):
        a0 = 2.0 * math.pi * i / 8 + rng.uniform(-0.14, 0.14)
        length = rng.uniform(0.75, 1.05)
        wiggle = rng.uniform(0.25, 0.50) * (1.0 if i % 2 == 0 else -1.0)
        pts = []
        radii = []
        for k in range(16):
            t = k / 15.0
            d = 0.16 + length * t
            ang = a0 + wiggle * math.sin(t * math.pi * 1.4)
            z = max(0.015, 0.14 * (1.0 - t) ** 1.4 + 0.045 * math.sin(t * math.pi * 2.5))
            pts.append(Vector((d * math.cos(ang), d * math.sin(ang), z)))
            radii.append(max(0.014, 0.075 * (1.0 - 0.80 * t)))
        model.add(_swept_vein(
            pts, radii, segments=10,
            base_color="blood_dark" if i % 2 == 0 else "soda_purple",
            ridge_color="soot",
        ))

        for fork_idx, side in ((5, 1.0), (10, -1.0)) if i % 4 < 2 else ((7, 1.0),):
            p_start = pts[fork_idx]
            f_ang = a0 + side * rng.uniform(0.35, 0.65)
            f_len = rng.uniform(0.35, 0.55)
            f_pts = []
            f_rad = []
            for k in range(10):
                ft = k / 9.0
                fd = f_len * ft
                fz = max(0.012, p_start.z * (1.0 - ft) + 0.025 * math.sin(ft * math.pi))
                f_pts.append(Vector((
                    p_start.x + fd * math.cos(f_ang + 0.15 * ft),
                    p_start.y + fd * math.sin(f_ang + 0.15 * ft),
                    fz,
                )))
                f_rad.append(max(0.010, 0.042 * (1.0 - 0.80 * ft)))
            model.add(_swept_vein(
                f_pts, f_rad, segments=8,
                base_color="car_red" if i % 3 == 0 else "blood_dark",
                ridge_color="soda_purple",
            ))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
