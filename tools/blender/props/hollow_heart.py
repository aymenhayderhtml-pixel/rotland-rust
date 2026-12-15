"""hollow_heart: ~4 m tall ribbed dark red-violet organic heart growth for The Hollow (15-40k tris)."""
import math
import os
import random
import sys

import bmesh
from mathutils import Vector

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "hollow_heart", "mine", 40000


def _swept_tube(points, radii, segments, rib_amp=0.0, rib_count=0, twist=0.0,
                base_color="blood_dark", ridge_color="soda_purple", cap_start=True, cap_end=True):
    """Build an organic ribbed tube along 3D `points` with matching `radii`."""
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
            ang = 2.0 * math.pi * s / segments + twist * t
            rib = 1.0 + rib_amp * math.cos(rib_count * (2.0 * math.pi * s / segments)) if rib_count > 0 else 1.0
            rad = r * rib
            pos = pt + (u_axis * math.cos(ang) + v_axis * math.sin(ang)) * rad
            ring.append(bm.verts.new(pos))
        rings.append(ring)

    for r_idx in range(len(rings) - 1):
        r0 = rings[r_idx]
        r1 = rings[r_idx + 1]
        for s in range(segments):
            ns = (s + 1) % segments
            face = bm.faces.new([r0[s], r0[ns], r1[ns], r1[s]])
            if rib_count > 0 and math.cos(rib_count * (2.0 * math.pi * (s + 0.5) / segments)) < -0.15:
                common.paint_faces(bm, [face], ridge_color)
            else:
                common.paint_faces(bm, [face], base_color)

    if cap_start and len(rings[0]) >= 3:
        f0 = bm.faces.new(list(reversed(rings[0])))
        common.paint_faces(bm, [f0], base_color)
    if cap_end and len(rings[-1]) >= 3:
        f1 = bm.faces.new(rings[-1])
        common.paint_faces(bm, [f1], base_color)

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def _core_chamber(rng):
    """Central ~4.0 m tall ribbed organic heart column with swollen chamber and flared base/crown."""
    bm = common.new_bm()
    n_z = 48
    n_seg = 32
    height = 4.05
    rings = []

    for iz in range(n_z):
        t = iz / (n_z - 1)
        z = t * height
        # Profile: wide root flare -> pinched waist -> swollen heart bulb -> tapered neck -> crown lip
        if t < 0.16:
            base_r = 1.15 - 0.55 * (t / 0.16)
        elif t < 0.62:
            u = (t - 0.16) / 0.46
            base_r = 0.60 + 0.48 * math.sin(u * math.pi) ** 0.8
        elif t < 0.88:
            u = (t - 0.62) / 0.26
            base_r = 0.62 - 0.28 * u
        else:
            u = (t - 0.88) / 0.12
            base_r = 0.34 + 0.14 * math.sin(u * math.pi) - 0.16 * u

        # Gentle organic sway along height
        cx = 0.12 * math.sin(t * math.pi * 1.4)
        cy = 0.08 * math.cos(t * math.pi * 1.1) - 0.08

        ring = []
        for s in range(n_seg):
            theta = 2.0 * math.pi * s / n_seg
            twist_theta = theta + 1.15 * t
            rib_primary = 0.16 * math.cos(9.0 * twist_theta)
            rib_secondary = 0.05 * math.sin(18.0 * twist_theta + t * 5.0)
            pulse = 0.05 * math.sin(t * 14.0 + theta * 2.0)
            r = max(0.10, base_r * (1.0 + rib_primary + rib_secondary + pulse))
            r += rng.uniform(-0.018, 0.018)
            ring.append(bm.verts.new((cx + r * math.cos(theta), cy + r * math.sin(theta), z)))
        rings.append(ring)

    for iz in range(n_z - 1):
        t = iz / (n_z - 1)
        r0 = rings[iz]
        r1 = rings[iz + 1]
        for s in range(n_seg):
            ns = (s + 1) % n_seg
            face = bm.faces.new([r0[s], r0[ns], r1[ns], r1[s]])
            theta = 2.0 * math.pi * (s + 0.5) / n_seg + 1.15 * t
            rib_val = math.cos(9.0 * theta)
            if t < 0.08:
                col = "soot" if rib_val < -0.2 else "soda_purple"
            elif rib_val < -0.25:
                col = "soda_purple"
            elif rib_val > 0.55 and 0.22 < t < 0.72:
                col = "car_red"
            else:
                col = "blood_dark"
            common.paint_faces(bm, [face], col)

    f_bot = bm.faces.new(list(reversed(rings[0])))
    common.paint_faces(bm, [f_bot], "soot")
    f_top = bm.faces.new(rings[-1])
    common.paint_faces(bm, [f_top], "soda_purple")
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    return bm


def _outer_ribs(rng):
    """12 thick arched external rib-arteries bowing around the swollen heart chamber."""
    parts = []
    n_ribs = 12
    for i in range(n_ribs):
        a0 = 2.0 * math.pi * i / n_ribs + rng.uniform(-0.08, 0.08)
        a_mid = a0 + rng.uniform(0.18, 0.35)
        a_top = a_mid + rng.uniform(0.15, 0.32)
        z_start = rng.uniform(0.05, 0.25)
        z_end = rng.uniform(3.25, 3.88)
        bow = rng.uniform(1.12, 1.48)
        n_pts = 28
        pts = []
        radii = []
        for k in range(n_pts):
            t = k / (n_pts - 1)
            ang = a0 * (1.0 - t) + a_top * t + 0.14 * math.sin(t * math.pi * 2.0)
            r_rad = (1.15 * (1.0 - t) + 0.36 * t) + bow * 0.55 * math.sin(t * math.pi) ** 1.1
            z = z_start * (1.0 - t) + z_end * t + 0.10 * math.sin(t * math.pi)
            pts.append(Vector((r_rad * math.cos(ang), r_rad * math.sin(ang), z)))
            radii.append(0.16 * (1.0 - 0.55 * t) * (0.75 + 0.45 * math.sin(t * math.pi)))
        parts.append(_swept_tube(
            pts, radii, segments=12, rib_amp=0.14, rib_count=4, twist=1.2,
            base_color="blood_dark" if i % 2 == 0 else "shirt_red",
            ridge_color="soda_purple",
        ))
    return parts


def _floor_roots(rng):
    """16 gnarled root tendrils snaking outward across the floor with forked branches."""
    parts = []
    n_roots = 16
    for i in range(n_roots):
        a0 = 2.0 * math.pi * i / n_roots + rng.uniform(-0.1, 0.1)
        length = rng.uniform(1.6, 2.5)
        wiggle = rng.uniform(0.25, 0.55) * (1 if i % 2 == 0 else -1)
        n_pts = 18
        pts = []
        radii = []
        for k in range(n_pts):
            t = k / (n_pts - 1)
            dist = 0.55 + length * t
            ang = a0 + wiggle * math.sin(t * math.pi * 1.5)
            z = max(0.02, 0.72 * (1.0 - t) ** 1.8 + 0.08 * math.sin(t * math.pi * 3.0))
            pts.append(Vector((dist * math.cos(ang), dist * math.sin(ang), z)))
            radii.append(max(0.025, 0.17 * (1.0 - 0.85 * t)))
        parts.append(_swept_tube(
            pts, radii, segments=10, rib_amp=0.12, rib_count=3, twist=0.8,
            base_color="soda_purple" if i % 3 == 0 else "blood_dark",
            ridge_color="soot",
        ))

        # Forked secondary offshoot from mid-root
        fork_idx = 7
        p_start = pts[fork_idx]
        fork_ang = a0 + wiggle * 0.6 + (0.45 if i % 2 == 0 else -0.45)
        f_pts = []
        f_rad = []
        for k in range(10):
            ft = k / 9.0
            fd = 0.85 * ft
            fz = max(0.015, p_start.z * (1.0 - ft) + 0.04 * math.sin(ft * math.pi))
            f_pts.append(Vector((
                p_start.x + fd * math.cos(fork_ang + 0.2 * ft),
                p_start.y + fd * math.sin(fork_ang + 0.2 * ft),
                fz,
            )))
            f_rad.append(max(0.018, 0.085 * (1.0 - 0.82 * ft)))
        parts.append(_swept_tube(
            f_pts, f_rad, segments=8, rib_amp=0.1, rib_count=3,
            base_color="blood_dark", ridge_color="soda_purple",
        ))
    return parts


def _wrapping_veins(rng):
    """24 thinner helical veins wrapping around the core and bridging the outer ribs."""
    parts = []
    for i in range(24):
        a0 = rng.uniform(0.0, math.tau)
        z0 = rng.uniform(0.25, 2.5)
        z1 = min(3.95, z0 + rng.uniform(0.85, 1.75))
        dir_sign = 1.0 if i % 2 == 0 else -1.0
        sweep = dir_sign * rng.uniform(0.9, 1.8)
        n_pts = 16
        pts = []
        radii = []
        for k in range(n_pts):
            t = k / (n_pts - 1)
            z = z0 + (z1 - z0) * t
            tn = z / 4.05
            base_r = 0.62 + 0.45 * math.sin(tn * math.pi)
            r_rad = base_r + 0.22 * math.sin(t * math.pi)
            ang = a0 + sweep * t
            pts.append(Vector((r_rad * math.cos(ang), r_rad * math.sin(ang), z)))
            radii.append(0.032 + 0.025 * math.sin(t * math.pi))
        col = "car_red" if i % 4 == 0 else ("soda_purple" if i % 3 == 0 else "blood_dark")
        parts.append(_swept_tube(pts, radii, segments=8, base_color=col, ridge_color="soot"))
    return parts


def _nodes_and_crown(rng):
    """Clustered organic spore nodes along the body and flared crown spikes at the apex."""
    parts = []
    # 54 bulbous organic nodes embedded in crevices & chamber walls
    for i in range(54):
        t = rng.uniform(0.10, 0.88)
        z = t * 3.9
        ang = rng.uniform(0.0, math.tau)
        radial = 0.52 + 0.55 * math.sin(t * math.pi) + rng.uniform(-0.08, 0.22)
        loc = (radial * math.cos(ang), radial * math.sin(ang), z)
        rad = rng.uniform(0.07, 0.17)
        scale = (rad * rng.uniform(0.8, 1.2), rad * rng.uniform(0.8, 1.2), rad * rng.uniform(1.0, 1.45))
        col = ("car_red", "soda_purple", "blood_dark", "shirt_red")[i % 4]
        parts.append(common.make_icosphere(
            subdiv=2, jitter=0.18, seed=100 + i, radius=scale, loc=loc,
            rot=(rng.uniform(0, 3), rng.uniform(0, 3), rng.uniform(0, 3)), color=col,
        ))

    # 8 jagged upper crown tendrils flaring around the apex (z ~ 3.6..4.15 m)
    for i in range(8):
        ang = 2.0 * math.pi * i / 8 + rng.uniform(-0.1, 0.1)
        pts = []
        radii = []
        for k in range(10):
            t = k / 9.0
            r_rad = 0.28 + 0.36 * (t ** 1.2)
            z = 3.55 + 0.60 * t - 0.12 * (t ** 2.2)
            pts.append(Vector((r_rad * math.cos(ang), r_rad * math.sin(ang), z)))
            radii.append(max(0.015, 0.085 * (1.0 - 0.82 * t)))
        parts.append(_swept_tube(
            pts, radii, segments=8, rib_amp=0.12, rib_count=3,
            base_color="soda_purple" if i % 2 == 0 else "blood_dark", ridge_color="car_red",
        ))
    return parts


def build(model):
    rng = random.Random(42)
    model.add(_core_chamber(rng))
    for bm in _outer_ribs(rng) + _floor_roots(rng) + _wrapping_veins(rng) + _nodes_and_crown(rng):
        model.add(bm)
    model.add_collider("core", common.make_frustum(1.05, 0.55, 0.0, 3.85, segments=10, color="white"))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
