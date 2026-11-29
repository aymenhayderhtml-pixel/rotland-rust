"""Hull shell for the R49 rowing boat: clinker strakes, a hollow inside and closed ends.

Coordinates (metres): bow is +Y, Z is up, origin at the hull centre on the waterline.
Stations run along Y (13 of them, every 0.3 m). Each station has a 9-point ring:
keel, 4 strakes up the starboard side (ring 1-4, 4 = gunwale), then the port gunwale
(ring 5) back down to the port bilge (ring 8). Ring segment i joins ring i and i+1 (8 joins 0).
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402
from mathutils import Vector  # noqa: E402

HALF_LEN = 1.8
STATIONS = tuple(round(-1.8 + 0.3 * i, 2) for i in range(13))
# Outer side profile at full beam: (half width, height), keel to gunwale. The keel is x=0.
SIDE_PROFILE = ((0.00, -0.28), (0.40, -0.16), (0.60, 0.02), (0.68, 0.20), (0.70, 0.42))
INSET = 0.92  # the inside surface sits 8 % narrower and 5 cm higher (a thin planked wall)
INSET_UP = 0.05
CENTER_Z = 0.07  # the axis the outward direction is measured from (section middle)
# Colour of ring segment i (0-8). Strakes: A (keel) darkest, the rest the faded hull paint.
SEG_COLORS = ("pine_dark", "leaf_mid", "leaf_mid", "leaf_mid", "bark_light",
              "leaf_mid", "leaf_mid", "leaf_mid", "pine_dark")
GUNWALE_SEG = 4  # ring segment that would close the top (left open)
GUNWALE_RING_STAR = 4  # starboard rail point of the ring
GUNWALE_RING_PORT = 5  # port rail point of the ring


def beam_scale(y):
    """Fraction of the full beam at station y: a flat transom at the stern, a sharp stem at the bow."""
    t = abs(y) / HALF_LEN
    if y < 0:
        return 1.0 - 0.45 * t ** 3
    return max(0.05, 1.0 - t ** 1.6)


def _lift(y):
    """How much the gunwale rises towards the ends (the sheer)."""
    return 0.10 * (abs(y) / HALF_LEN) ** 2.5


def _keel_rise(y):
    """How much the keel rises towards the ends."""
    return 0.20 * (abs(y) / HALF_LEN) ** 2.5


def ring(y, inset=False):
    """The 9 (x, z) points of the section at station y, in ring order (see the module doc)."""
    s = beam_scale(y)
    base = []
    for hw, z in SIDE_PROFILE:
        frac = (z + 0.28) / 0.70  # 0 at the keel, 1 at the gunwale
        zz = z + _lift(y) * frac + _keel_rise(y) * (1.0 - frac)
        base.append((hw * s, zz))
    if inset:
        base = [(x * INSET, z + INSET_UP) for x, z in base]
    star = base[1:]
    port = [(-x, z) for x, z in reversed(base[1:])]
    return [base[0]] + star + port


def gunwale_point(y, side):
    """(x, z) of the top rail on one side (side +1 starboard, -1 port) at station y."""
    return ring(y)[4] if side > 0 else ring(y)[5]


def _quad(bm, verts, outward, color):
    """One quad whose normal points along `outward` (flipped if needed)."""
    face = bm.faces.new(verts)
    face.normal_update()
    if face.normal.dot(outward) < 0:
        face.normal_flip()
    common.paint_faces(bm, [face], color)
    return face


def _grid(bm, inset):
    rows = []
    for y in STATIONS:
        rows.append([bm.verts.new((x, y, z)) for x, z in ring(y, inset)])
    return rows


def _radial(co, sign):
    return Vector((co.x, 0.0, co.z - CENTER_Z)).normalized() * sign


def _shell(bm, grid, sign):
    """The side surface of one shell. sign +1 outer (faces out), -1 inner (faces into the cavity)."""
    n = len(grid[0])
    for s in range(len(grid) - 1):
        for i in range(n):
            if i == GUNWALE_SEG:
                continue  # the open top: the rim strips join the two walls instead
            j = (i + 1) % n
            corners = [grid[s][i], grid[s][j], grid[s + 1][j], grid[s + 1][i]]
            mid = sum((v.co for v in corners), Vector()) / 4.0
            color = SEG_COLORS[i] if sign > 0 else "bark_dark"  # the inside is dark old wood
            _quad(bm, corners, _radial(mid, sign), color)


def _rim(bm, outer, inner):
    """Top edge of each wall: a thin strip from the outer rail to the inner rail, both sides."""
    for k in (GUNWALE_RING_STAR, GUNWALE_RING_PORT):
        for s in range(len(outer) - 1):
            corners = [outer[s][k], inner[s][k], inner[s + 1][k], outer[s + 1][k]]
            _quad(bm, corners, Vector((0.0, 0.0, 1.0)), "bark_light")


def _ends(bm, outer, inner):
    """Flat caps at the stern and the bow, plus the wall that joins the outer and inner rings."""
    n = len(outer[0])
    for row, sign_y in ((outer[0], -1.0), (outer[-1], 1.0)):
        face = bm.faces.new(list(row))
        face.normal_update()
        if face.normal.dot(Vector((0.0, sign_y, 0.0))) < 0:
            face.normal_flip()
        common.paint_faces(bm, [face], "pine_dark")
    for row, sign_y in ((inner[0], 1.0), (inner[-1], -1.0)):
        face = bm.faces.new(list(row))
        face.normal_update()
        if face.normal.dot(Vector((0.0, sign_y, 0.0))) < 0:
            face.normal_flip()
        common.paint_faces(bm, [face], "bark_dark")
    for outer_row, inner_row, sign_y in ((outer[0], inner[0], -1.0), (outer[-1], inner[-1], 1.0)):
        for i in range(n):
            j = (i + 1) % n
            corners = [outer_row[i], outer_row[j], inner_row[j], inner_row[i]]
            _quad(bm, corners, Vector((0.0, sign_y, 0.0)), "bark_dark")


def hull_bm():
    """The whole hollow hull as one bmesh (outer and inner side, both ends closed)."""
    bm = common.new_bm()
    outer = _grid(bm, inset=False)
    inner = _grid(bm, inset=True)
    _shell(bm, outer, +1)
    _shell(bm, inner, -1)
    _rim(bm, outer, inner)
    _ends(bm, outer, inner)
    return bm


RAIL_HALF = 0.035  # the rail is a 7 cm square section, its bottom sitting on the gunwale
RAIL_WORN = {3, 4, 5}  # station gaps painted darker (old wear), the rest bark_light
KEEL_HALF_W, KEEL_HALF_H = 0.03, 0.02  # keel strip: 6 cm wide, 4 cm deep, centred 2 cm under the keel line


def _sweep(bm, rows, color_of):
    """Closed square-section tube through `rows` (4 verts per station), with end caps.
    color_of(s) gives the colour of the station gap s."""
    for s in range(len(rows) - 1):
        centre = (sum((v.co for v in rows[s] + rows[s + 1]), Vector()) / 8.0)
        for k in range(4):
            j = (k + 1) % 4
            corners = [rows[s][k], rows[s][j], rows[s + 1][j], rows[s + 1][k]]
            mid = sum((v.co for v in corners), Vector()) / 4.0
            _quad(bm, corners, mid - centre, color_of(s))
    _quad(bm, list(rows[0]), Vector((0.0, -1.0, 0.0)), color_of(0))
    _quad(bm, list(rows[-1]), Vector((0.0, 1.0, 0.0)), color_of(len(rows) - 2))


def rail_bm(side):
    """One continuous gunwale rail on one side (side +1 starboard, -1 port): a square section swept
    along the rail line from stern to bow, with end caps. Smooth, no gaps."""
    bm = common.new_bm()
    offsets = ((1, 1), (-1, 1), (-1, -1), (1, -1))  # (outward, up) corners of the section
    rows = []
    for y in STATIONS:
        x, z = gunwale_point(y, side)
        rows.append([bm.verts.new((x + side * ox * RAIL_HALF, y, z + RAIL_HALF + oz * RAIL_HALF))
                     for ox, oz in offsets])
    _sweep(bm, rows, lambda s: "bark_dark" if s in RAIL_WORN else "bark_light")
    return bm


def keel_bm():
    """The keel as one continuous strip under the hull, from stern to bow, following the rising ends.
    Its lowest point sits 4 cm under the hull's keel line."""
    bm = common.new_bm()
    offsets = ((1, 1), (-1, 1), (-1, -1), (1, -1))
    rows = []
    for y in STATIONS:
        zk = ring(y)[0][1] - KEEL_HALF_H
        rows.append([bm.verts.new((ox * KEEL_HALF_W, y, zk + oz * KEEL_HALF_H)) for ox, oz in offsets])
    _sweep(bm, rows, lambda s: "bark_dark")
    return bm
