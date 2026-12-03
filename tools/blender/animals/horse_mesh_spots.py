"""Dapple spots for the horse coats (R54-04: moved unchanged from horse_mesh.py)."""
import math
import random

import bmesh
import common  # noqa: E402


DAPPLE_SEED = 5151  # fixed seed: every build gives the same dapples


def _bilinear(vs, u, v):
    """Point on a quad's surface at (u, v) in 0..1 (vs in ring order)."""
    a = vs[0].co.lerp(vs[1].co, u)
    b = vs[3].co.lerp(vs[2].co, u)
    return a.lerp(b, v)


def _band_tris(outer_uv, inner_uv):
    """Triangles (as ('o'|'i', index) triples) that fill the band between two ccw cycles."""
    n, m = len(outer_uv), len(inner_uv)

    def d2(p, q):
        return (p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2

    _, bi, bj = min((d2(outer_uv[a], inner_uv[b]), a, b) for a in range(n) for b in range(m))
    oo = [(bi + k) % n for k in range(n)]
    ii = [(bj + k) % m for k in range(m)]
    tris = []
    i = j = 0
    while i < n or j < m:
        if i < n and (j >= m or d2(outer_uv[oo[(i + 1) % n]], inner_uv[ii[j % m]])
                      <= d2(inner_uv[ii[(j + 1) % m]], outer_uv[oo[i % n]])):
            tris.append((("o", oo[i % n]), ("o", oo[(i + 1) % n]), ("i", ii[j % m])))
            i += 1
        else:
            tris.append((("o", oo[i % n]), ("i", ii[(j + 1) % m]), ("i", ii[j % m])))
            j += 1
    return tris


def _band_is_valid(outer_uv, inner_uv, tris):
    """Every band triangle must be real and the band must fill the square minus the spot exactly."""
    def coord(ref):
        return outer_uv[ref[1]] if ref[0] == "o" else inner_uv[ref[1]]

    def area(a, b, c):
        return 0.5 * abs((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))

    total = 0.0
    for tri in tris:
        ap = [coord(r) for r in tri]
        ar = area(*ap)
        if ar < 1e-9:
            return False
        total += ar
    poly = 0.5 * abs(sum(
        inner_uv[k][0] * inner_uv[(k + 1) % len(inner_uv)][1] - inner_uv[(k + 1) % len(inner_uv)][0] * inner_uv[k][1]
        for k in range(len(inner_uv))))
    return abs(total - (1.0 - poly)) < 1e-6


def _emit_band(bm, tris, outer, inner, normal, base_col, spot_col, layer):
    """Make the spot face (spot colour) and the band faces (base colour), all facing like the quad."""
    f_spot = bm.faces.new(inner)
    if f_spot.normal.dot(normal) < 0:
        f_spot.normal_flip()
    f_spot[layer] = spot_col
    for tri in tris:
        pts = [outer[ref[1]] if ref[0] == "o" else inner[ref[1]] for ref in tri]
        f = bm.faces.new(pts)
        if f.normal.dot(normal) < 0:
            f.normal_flip()
        f[layer] = base_col


def _place_spot(bm, vs, normal, base_col, rng, layer, spot_col):
    """Replace one quad by a 5- or 6-sided grey spot inside it (3-4 spot tris, never overlapping).

    Spot centre, size, angle and rounding are random (seeded), so the spots do not sit on a grid.
    Every spot point lies on the quad's own surface (bilinear), and the band between the quad
    border and the spot is checked in (u, v) space first, so nothing folds, overlaps or floats.
    Returns False (quad left unchanged) when the spot cannot be placed cleanly.
    """
    e_u = 0.5 * ((vs[1].co - vs[0].co).length + (vs[2].co - vs[3].co).length)
    e_v = 0.5 * ((vs[3].co - vs[0].co).length + (vs[2].co - vs[1].co).length)
    if min(e_u, e_v) < 0.05:
        return False
    radius_m = rng.uniform(0.022, 0.045)  # 4.4-9 cm across
    ru = min(0.28, radius_m / e_u)
    rv = min(0.28, radius_m / e_v)
    cu = 0.5 + rng.uniform(-0.06, 0.06)
    cv = 0.5 + rng.uniform(-0.06, 0.06)
    n = rng.choice((5, 6))
    step = 2.0 * math.pi / n
    theta0 = rng.uniform(0.0, 2.0 * math.pi)
    angles = sorted(theta0 + k * step + rng.uniform(-0.3, 0.3) * step for k in range(n))
    inner_uv = []
    for a in angles:
        r = rng.uniform(0.75, 1.0)
        inner_uv.append((cu + ru * r * math.cos(a), cv + rv * r * math.sin(a)))
    outer_uv = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
    tris = _band_tris(outer_uv, inner_uv)
    if not _band_is_valid(outer_uv, inner_uv, tris):
        return False

    inner = [bm.verts.new(_bilinear(vs, u, v)) for u, v in inner_uv]
    _emit_band(bm, tris, list(vs), inner, normal, base_col, spot_col, layer)
    return True


def _apply_dapple_spots(bm, z_min=0.96, y_min=-0.88, y_max=0.52, x_min=0.065, skip_rings=(), dense=True, tag="part"):
    """Replace some quads with 5-6 sided grey dapple spots (3-4 tris each, no white).

    Seeded random choice of quads and spot shapes, so every build is the same. Dense on rump
    and barrel, thinning toward shoulder, belly and neck. Returns the number of spots added.
    """
    import palette  # noqa: E402

    rng = random.Random(f"{DAPPLE_SEED}-{tag}")
    layer = bm.faces.layers.int[common.LAYER]
    col_mid = palette.key_of("rock_mid")
    col_concrete = palette.key_of("concrete_grey")
    col_light = palette.key_of("rock_light")

    # Base coat gradient: rock_mid in dense core fading to concrete_grey and rock_light near edges
    for f in bm.faces:
        c = f.calc_center_median()
        if c.z < z_min - 0.06:
            f[layer] = col_light if c.z < 0.80 else col_concrete
        elif c.z < z_min or c.y > 0.44 or c.y < -0.82 or abs(c.x) < x_min:
            f[layer] = col_concrete
        else:
            f[layer] = col_mid

    open_before = {tuple(sorted((e.verts[0].index, e.verts[1].index))) for e in bm.edges if not e.is_manifold}

    spot_count = 0
    for f in list(bm.faces):
        if len(f.verts) != 4:
            continue
        c = f.calc_center_median()
        if c.z < z_min or c.y < y_min or c.y > y_max or abs(c.x) < x_min:
            continue
        if any(abs(c.y - sy) < 0.04 for sy in skip_rings):
            continue
        in_core = (-0.82 <= c.y <= 0.14) and (c.z >= 1.02) and (abs(c.x) >= 0.11)
        if dense:
            take = 0.80 if in_core else 0.40
        else:
            take = 0.45
        if rng.random() > take:
            continue
        base_col = f[layer]
        vs = list(f.verts)
        normal = f.normal.copy()
        # Real dapples are LIGHTER than the coat around them; on the lighter edges they fade out.
        spot_col = col_light if rng.random() < 0.6 else col_concrete
        bm.faces.remove(f)
        if _place_spot(bm, vs, normal, base_col, rng, layer, spot_col):
            spot_count += 1
        else:
            bm.faces.new(vs)[layer] = base_col

    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.verts.index_update()
    open_after = {tuple(sorted((e.verts[0].index, e.verts[1].index))) for e in bm.edges if not e.is_manifold}
    if open_after != open_before:
        raise RuntimeError(f"Dapple split altered open boundary edges: {len(open_after)} != {len(open_before)}")
    return spot_count
