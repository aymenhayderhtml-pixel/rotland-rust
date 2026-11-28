"""R46b service room (6 x 4 x 2.8 m, door in the front wall) and its steel service door.

Room frame: origin at the floor centre of the FRONT wall (the wall with the door). X runs along the tunnel
(-3..3), the room goes 4 m into -Y (the far side of the bore). Its front wall is at Y 0..0.3, and the floor
top is at Z 0.03 (a small sill, so it never z-fights with the bore floor). The opening is X -0.5..0.5,
Z 0..2.2.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob, cyl, rod, add_all, scatter  # noqa: E402

ORIGIN = (0.0, 0.0, 0.0)
BUDGET = 15000
ROOM_W = 6.0  # X
ROOM_D = 4.0  # depth into -Y
ROOM_H = 2.8
WALL_T = 0.3
OPEN_W = 1.0
OPEN_H = 2.2
SILL = 0.03
TILE_H = 1.2


def _walls(m):
    """Side, back, front (with the opening) and ceiling walls. Bare concrete, stains, cracks."""
    half = ROOM_W / 2
    m.add(block((WALL_T, ROOM_D + WALL_T, ROOM_H), loc=(-half - WALL_T / 2, -ROOM_D / 2 + WALL_T / 2, ROOM_H / 2),
                color="concrete_grey"))
    m.add(block((WALL_T, ROOM_D + WALL_T, ROOM_H), loc=(half + WALL_T / 2, -ROOM_D / 2 + WALL_T / 2, ROOM_H / 2),
                color="concrete_grey"))
    m.add(block((ROOM_W + 2 * WALL_T, WALL_T, ROOM_H), loc=(0.0, -ROOM_D - WALL_T / 2, ROOM_H / 2),
                color="concrete_grey"))  # back wall
    side = (half - OPEN_W / 2)  # front wall pieces either side of the opening
    m.add(block((side, WALL_T, ROOM_H), loc=(-(half + OPEN_W / 2) / 2 - 0.0, WALL_T / 2, ROOM_H / 2),
                color="concrete_grey"))
    m.add(block((side, WALL_T, ROOM_H), loc=((half + OPEN_W / 2) / 2, WALL_T / 2, ROOM_H / 2),
                color="concrete_grey"))
    m.add(block((OPEN_W, WALL_T, ROOM_H - OPEN_H), loc=(0.0, WALL_T / 2, OPEN_H + (ROOM_H - OPEN_H) / 2),
                color="concrete_grey"))  # lintel
    m.add(block((ROOM_W + 2 * WALL_T, ROOM_D + WALL_T, 0.2), loc=(0.0, -ROOM_D / 2 + WALL_T / 2, ROOM_H + 0.1),
                color="concrete_stain"))  # ceiling slab
    m.add(block((ROOM_W, ROOM_D, 0.1), loc=(0.0, -ROOM_D / 2, SILL - 0.05), color="concrete_stain"))  # floor
    for x, y in ((-half + 0.4, -0.6), (half - 0.4, -3.6), (-half + 0.4, -3.6)):  # wall cracks
        m.add(rod((x, y, 1.2), (x + 0.3, y, 2.4), 0.03, "soot"))
    m.add(block((1.6, 0.02, 0.9), loc=(1.4, -ROOM_D + 0.01, 1.8), color="concrete_stain"))  # damp patch
    # Ceiling light, dead
    m.add(block((0.5, 0.25, 0.05), loc=(0.0, -2.0, ROOM_H - 0.03), color="glass_dark"))


def _exterior(m):
    """Outside of the room: roof vent and pipes, a cable conduit down the side, rust runs, base rubble."""
    half = ROOM_W / 2
    m.add(block((1.0, 0.8, 0.5), loc=(1.5, -1.5, ROOM_H + 0.45), color="metal"))  # roof vent housing
    for k in range(4):  # grille slats on the vent's front face (+Y)
        m.add(block((0.8, 0.02, 0.04), loc=(1.5, -1.11, ROOM_H + 0.28 + 0.1 * k), color="rust_dark"))
    m.add(cyl(0.12, ROOM_H + 0.2, ROOM_H + 0.8, -1.8, -2.5, seg=8, color="rust"))  # roof pipe
    m.add(cyl(0.08, ROOM_H + 0.2, ROOM_H + 0.7, 2.3, -3.2, seg=8, color="metal"))
    m.add(rod((-half - WALL_T / 2, -0.4, 2.5), (-half - WALL_T / 2, -3.6, 2.5), 0.08, "rust_dark"))  # conduit
    for y in (-0.8, -2.0, -3.2):  # conduit clips
        m.add(block((0.1, 0.1, 0.14), loc=(-half - WALL_T / 2, y, 2.5), color="metal"))
    for x in (-2.2, 0.8, 2.6):  # rust runs under the roof edge
        m.add(block((0.06, 0.02, 0.9), loc=(x, 0.01, ROOM_H - 0.45), color="rust_dark"))
    m.add(block((0.8, 0.02, 0.6), loc=(-1.6, 0.01, 0.9), color="concrete_stain"))  # cracked patch
    # Front face (+Y, the tunnel side): warning plate, conduit with junction box, dead lamp over the door
    m.add(block((0.5, 0.02, 0.4), loc=(-1.2, 0.31, 1.9), color="red_paint"))
    m.add(block((0.4, 0.025, 0.06), loc=(-1.2, 0.315, 1.9), color="white"))
    m.add(rod((0.85, 0.33, 0.0), (0.85, 0.33, 2.6), 0.06, "rust_dark"))
    m.add(block((0.2, 0.1, 0.25), loc=(0.85, 0.36, 1.5), color="metal"))
    m.add(block((0.4, 0.12, 0.14), loc=(0.0, 0.37, 2.5), color="metal"))
    m.add(block((0.36, 0.01, 0.1), loc=(0.0, 0.44, 2.5), color="glass_dark"))
    m.add(block((1.2, 0.01, 0.5), loc=(1.8, 0.305, 1.2), color="concrete_stain"))  # wet streak
    add_all(m, scatter(1601, 14, (-3.6, 3.6), (0.5, 1.6), 0.08, (0.12, 0.25),
                       ("concrete_stain", "rock_mid", "soot")))  # rubble at the front base
    add_all(m, scatter(1602, 6, (-3.6, 3.6), (-4.8, -4.2), 0.08, (0.12, 0.2),
                       ("rock_mid", "soot")))  # and at the back base


def _tile(m):
    """Glazed tile skin on the lower 1.2 m of the inside walls (2 cm thick, just inside the wall faces)."""
    half = ROOM_W / 2
    m.add(block((0.02, ROOM_D, TILE_H), loc=(-half + 0.01, -ROOM_D / 2, TILE_H / 2), color="limestone_dark"))
    m.add(block((0.02, ROOM_D, TILE_H), loc=(half - 0.01, -ROOM_D / 2, TILE_H / 2), color="limestone_dark"))
    m.add(block((ROOM_W, 0.02, TILE_H), loc=(0.0, -ROOM_D + 0.01, TILE_H / 2), color="limestone_dark"))
    side = half - OPEN_W / 2
    for x in (-(half + OPEN_W / 2) / 2, (half + OPEN_W / 2) / 2):  # front wall, either side of the door
        m.add(block((side, 0.02, TILE_H), loc=(x, -0.01, TILE_H / 2), color="limestone_dark"))


def _furniture(m):
    """Shelves with boxes and cans, two lockers (one open), fuse box, camp cot, bucket, cables, dead phone box."""
    half = ROOM_W / 2
    for z in (0.7, 1.4, 2.1):  # shelf unit on the left side wall
        m.add(block((0.5, 1.5, 0.05), loc=(-half + 0.3, -2.4, z), color="rust_dark"))
    for y in (-3.1, -1.7):
        m.add(rod((-half + 0.3, y, 0.0), (-half + 0.3, y, 2.3), 0.05, "metal"))
    m.add(block((0.35, 0.4, 0.3), loc=(-half + 0.3, -2.8, 0.85), color="wood_crate"))
    m.add(block((0.3, 0.35, 0.28), loc=(-half + 0.3, -2.0, 0.84), color="wood_crate"))
    m.add(block((0.3, 0.4, 0.3), loc=(-half + 0.3, -2.4, 1.55), color="wood_crate"))
    for k in range(6):  # cans on the top shelf
        m.add(cyl(0.05, 2.15, 2.27, -half + 0.3, -3.0 + k * 0.25, seg=6, color="rust"))
    # Two lockers on the back-right corner: the left one is closed, the right one's door hangs open
    m.add(block((0.6, 0.5, 1.9), loc=(half - 0.5, -3.6, 0.95), color="metal"))
    m.add(block((0.02, 0.4, 1.6), loc=(half - 0.5, -3.87, 1.0), color="rust_dark"))  # door seam
    m.add(block((0.6, 0.5, 1.9), loc=(half - 1.2, -3.6, 0.95), color="metal"))
    m.add(block((0.03, 0.5, 1.8), loc=(half - 1.2 + 0.05, -4.05, 0.95), rot=(0.0, 0.0, 0.9), color="metal"))
    # Fuse box with cover hanging, on the right side wall
    m.add(block((0.08, 0.5, 0.6), loc=(half - 0.04, -1.2, 1.6), color="metal"))
    m.add(block((0.02, 0.45, 0.5), loc=(half - 0.1, -1.2, 1.25), color="rust_dark", rot=(0.0, 0.0, 0.0)))
    m.add(rod((half - 0.1, -1.2, 1.95), (half - 0.05, -1.2, 1.6), 0.02, "tire_black"))
    # Camp cot with a blanket and a pillow
    m.add(block((0.9, 2.0, 0.08), loc=(-1.0, -2.2, 0.45), color="wood_crate"))
    for x in (-1.4, -0.6):
        for y in (-3.1, -1.3):
            m.add(rod((x, y, 0.0), (x, y, 0.42), 0.05, "metal"))
    m.add(block((0.8, 1.8, 0.06), loc=(-1.0, -2.2, 0.52), color="cloth_olive"))
    m.add(block((0.3, 0.3, 0.1), loc=(-1.0, -3.0, 0.6), color="white"))
    # Bucket and cables
    bucket = common.make_frustum(0.16, 0.13, 0.0, 0.32, segments=8, center=(1.2, -0.8), color="tarp_blue")
    m.add(bucket)
    m.add(rod((-2.9, -1.0, 2.7), (-1.0, -0.2, 2.78), 0.04, "tire_black"))
    m.add(rod((-1.0, -0.2, 2.78), (-0.6, -0.6, 2.2), 0.04, "tire_black"))
    m.add(rod((2.9, -2.8, 2.7), (2.0, -3.3, 2.75), 0.04, "soot"))
    # Dead wall phone box on the front wall, left side (inside the room, Y < 0)
    m.add(block((0.25, 0.12, 0.4), loc=(-2.2, -0.1, 1.6), color="metal"))
    m.add(block((0.22, 0.04, 0.12), loc=(-2.2, -0.2, 1.9), color="glass_dark"))
    m.add(rod((-2.2, -0.16, 1.45), (-2.2, -0.22, 1.4), 0.03, "soot"))
    add_all(m, scatter(1201, 16, (-2.7, 2.7), (-3.7, -0.4), 0.03, (0.06, 0.12),
                       ("concrete_stain", "soot", "rock_mid", "bone_white")))  # floor debris


def _door_gap_frame(m):
    """Steel frame around the front opening, inside the wall line (the door model sits in it)."""
    m.add(block((0.06, 0.1, OPEN_H + 0.06), loc=(-OPEN_W / 2 - 0.03, 0.0, (OPEN_H + 0.06) / 2), color="metal"))
    m.add(block((0.06, 0.1, OPEN_H + 0.06), loc=(OPEN_W / 2 + 0.03, 0.0, (OPEN_H + 0.06) / 2), color="metal"))


def build_service_room(m):
    """6 x 4 x 2.8 m room: walls, tile, shelves, lockers, fuse box, cot, bucket, cables, dead phone."""
    _walls(m)
    _exterior(m)
    _tile(m)
    _door_gap_frame(m)
    _furniture(m)
    m.add(blob(-1.4, -3.5, 0.06, 0.12, 0.12, 0.05, "tarp_blue", seed=1300))  # a rag


def build_service_door(m):
    """1.0 x 2.2 m steel door in a frame, origin at the floor centre of the opening; leaf closed."""
    leaf_y = -0.03
    m.add(block((OPEN_W - 0.08, 0.06, OPEN_H - 0.06), loc=(0.0, leaf_y, SILL + (OPEN_H - 0.06) / 2),
                color="metal"))
    m.add(block((0.3, 0.02, 0.25), loc=(0.1, leaf_y - 0.035, 1.6), color="glass_dark"))  # wired window
    m.add(block((0.34, 0.01, 0.29), loc=(0.1, leaf_y - 0.04, 1.6), color="metal"))
    m.add(block((OPEN_W, 0.1, 0.06), loc=(0.0, 0.0, OPEN_H + 0.03), color="rust_dark"))  # frame head
    m.add(block((0.06, 0.1, OPEN_H), loc=(-OPEN_W / 2 + 0.03, 0.0, OPEN_H / 2), color="rust_dark"))
    m.add(block((0.06, 0.1, OPEN_H), loc=(OPEN_W / 2 - 0.03, 0.0, OPEN_H / 2), color="rust_dark"))
    for z in (0.4, 1.2, 1.9):  # hinges on the left post
        m.add(block((0.04, 0.05, 0.18), loc=(-OPEN_W / 2 + 0.005, -0.06, z), color="soot"))
    m.add(rod((0.36, -0.07, 1.0), (0.36, -0.13, 1.0), 0.04, "chrome"))  # handle
    m.add(rod((0.3, -0.13, 1.0), (0.42, -0.13, 1.0), 0.03, "chrome"))
    m.add(block((0.1, 0.02, 0.1), loc=(-0.3, -0.05, 1.0), color="rust"))  # hasp
    m.add(block((0.12, 0.05, 0.14), loc=(-0.3, -0.09, 0.9), color="metal"))  # padlock
    add_all(m, scatter(1401, 12, (-0.4, 0.4), (-0.08, -0.04), 1.2, (0.03, 0.06),
                       ("rust_dark", "soot", "grime_green")))


def build_all():
    """Builds the room and the door; returns (name, ok) pairs."""
    specs = (
        ("subway_service_room", build_service_room),
        ("subway_service_door", build_service_door),
    )
    # The room's door faces +Y, so its preview is taken from the front
    views = {"subway_service_room": (0.6, 1.0, 0.55)}
    return [(name, common.run_model(name, CAT, BUDGET, fn, grip=ORIGIN, view=views.get(name)))
            for name, fn in specs]
