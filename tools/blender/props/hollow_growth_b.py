"""hollow_growth_b: vertical arching ribbed tendril cluster (~1.4 m tall, 2-6k tris)."""
import math
import os
import random
import sys

import bmesh
from mathutils import Vector

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "hollow_growth_b", "props", 6000


def _swept_vein(points, radii, segments, rib_amp=0.14, rib_count=4, base_color="blood_dark", ridge_color="soda_purple"):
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
            ang = 2.0 * math.pi * s / segments + 1.1 * t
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
    rng = random.Random(202)
    # Bulbous knotted base
    model.add(common.make_icosphere(
        subdiv=3, jitter=0.22, seed=31, radius=(0.36, 0.34, 0.24),
        loc=(0.0, 0.0, 0.14), color="soda_purple",
    ))
    for i in range(7):
        ang = 2.0 * math.pi * i / 7 + rng.uniform(-0.15, 0.15)
        d = rng.uniform(0.18, 0.34)
        r = rng.uniform(0.08, 0.14)
        model.add(common.make_icosphere(
            subdiv=2, jitter=0.18, seed=40 + i, radius=(r, r, r * 1.1),
            loc=(d * math.cos(ang), d * math.sin(ang), rng.uniform(0.08, 0.22)),
            color="blood_dark" if i % 2 == 0 else "shirt_red",
        ))

    # 6 tall arching/coiling ribbed tendrils
    tendril_pts = []
    for i in range(6):
        a0 = 2.0 * math.pi * i / 6 + rng.uniform(-0.18, 0.18)
        height = rng.uniform(0.95, 1.45)
        lean = rng.uniform(0.28, 0.52)
        twist_dir = 1.0 if i % 2 == 0 else -1.0
        pts = []
        radii = []
        for k in range(20):
            t = k / 19.0
            ang = a0 + twist_dir * 0.65 * t
            r_out = 0.14 + lean * math.sin(t * math.pi * 0.78)
            z = 0.08 + height * (t ** 0.9) - 0.14 * (t ** 2.4)
            pts.append(Vector((r_out * math.cos(ang), r_out * math.sin(ang), z)))
            radii.append(max(0.018, 0.11 * (1.0 - 0.84 * t)))
        tendril_pts.append(pts)
        model.add(_swept_vein(
            pts, radii, segments=10,
            base_color="blood_dark" if i % 2 == 0 else "shirt_red",
            ridge_color="soda_purple",
        ))

    # 8 wrapping cross-veins tying tendrils together
    for i in range(8):
        p_a = tendril_pts[i % 6][4 + (i % 6)]
        p_b = tendril_pts[(i + 1) % 6][8 + (i % 5)]
        pts = []
        radii = []
        for k in range(12):
            t = k / 11.0
            mid = p_a.lerp(p_b, t)
            bulge = 0.08 * math.sin(t * math.pi)
            mid.x += bulge * math.cos(i)
            mid.y += bulge * math.sin(i)
            pts.append(mid)
            radii.append(0.022 + 0.015 * math.sin(t * math.pi))
        model.add(_swept_vein(
            pts, radii, segments=6, rib_amp=0.0, rib_count=0,
            base_color="car_red" if i % 3 == 0 else "soda_purple",
            ridge_color="soot",
        ))

    # Spore bulbs nestled in upper forks
    for i in range(6):
        anchor = tendril_pts[i][7]
        r = rng.uniform(0.06, 0.095)
        model.add(common.make_icosphere(
            subdiv=2, jitter=0.14, seed=60 + i, radius=(r, r, r * 1.2),
            loc=(anchor.x * 0.82, anchor.y * 0.82, anchor.z),
            color="car_red" if i % 2 == 0 else "soda_purple",
        ))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
