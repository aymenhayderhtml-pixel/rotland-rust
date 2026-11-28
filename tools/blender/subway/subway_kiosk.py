"""R46a street entrance parts: the stair kiosk, one stair flight, the dead station sign.

Kiosk: 4 m (X) x 8 m (Y) footprint, origin bottom centre, front (the entrance side) = +Y (Godot -Z).
The stair opening is 3.0 m (X) x 4.5 m (Y), centred. The flight model is placed by the game with its
origin at the top step (grip 0,0,0): the flight runs toward -Y from there, 4.5 m long, 4.0 m down.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, Y_DIR, block, blob, cyl, plank, rod  # noqa: E402

FRONT_VIEW = (0.5, 0.9, 0.6)
OPEN_X = 1.5  # half width of the stair opening
OPEN_Y = 2.25  # half length of the stair opening
STEP_RISE = 0.4
STEP_RUN = 0.45
STEP_COUNT = 10
FLIGHT_W = 2.4


def _slab_ring(m):
    """Street slab around the opening, cracked, with grime at the edges."""
    m.add(block((0.5, 8.0, 0.25), loc=(-1.75, 0.0, 0.125), color="concrete_stain"))
    m.add(block((0.5, 8.0, 0.25), loc=(1.75, 0.0, 0.125), color="concrete_stain"))
    m.add(block((3.0, 1.75, 0.25), loc=(0.0, 3.125, 0.125), color="concrete_stain"))
    m.add(block((3.0, 1.75, 0.25), loc=(0.0, -3.125, 0.125), color="concrete_stain"))
    for x in (-1.75, 1.75):  # white tile strips on the slab top
        for y in (-2.8, 2.8):
            m.add(block((0.42, 0.9, 0.02), loc=(x, y, 0.26), color="limestone"))
    m.add(block((0.04, 1.2, 0.02), loc=(-1.2, 3.2, 0.26), color="soot"))  # cracks
    m.add(block((0.9, 0.04, 0.02), loc=(0.6, 3.6, 0.26), color="soot"))
    for k, (x, y) in enumerate(((-1.8, -3.9), (1.9, 3.3), (1.7, -3.1), (-1.9, 3.8))):
        m.add(blob(x, y, 0.27, 0.22, 0.18, 0.05, "grime_green", seed=k))


def _railings(m):
    """Steel rails on both long sides of the stair opening, with posts."""
    for x in (-1.6, 1.6):
        for y in (-2.1, -1.0, 0.0, 1.0, 2.1):
            m.add(cyl(0.035, 0.25, 1.0, x, y, seg=6, color="metal"))
        m.add(rod((x, -OPEN_Y, 1.0), (x, OPEN_Y, 1.0), 0.05, "metal"))
        m.add(rod((x, -OPEN_Y, 0.55), (x, OPEN_Y, 0.55), 0.035, "rust"))
        m.add(rod((x, -OPEN_Y, 0.25), (x, OPEN_Y, 0.25), 0.03, "rust_dark"))


def _walls(m):
    """Tiled side and rear walls up to 2.4 m, seams, dirt and one missing tile patch."""
    for x in (-1.95, 1.95):
        m.add(block((0.1, 8.0, 2.15), loc=(x, 0.0, 0.25 + 1.075), color="limestone_dark"))
        for z in (0.9, 1.6, 2.2):
            m.add(block((0.02, 8.0, 0.02), loc=(x + math.copysign(0.052, x), 0.0, z), color="mortar"))
    m.add(block((4.0, 0.1, 2.15), loc=(0.0, -3.95, 0.25 + 1.075), color="limestone_dark"))
    for z in (0.9, 1.6, 2.2):
        m.add(block((4.0, 0.02, 0.02), loc=(0.0, -3.898, z), color="mortar"))
    for x in (-1.95, 1.95):  # cap trims and rusty corner strips
        m.add(block((0.14, 8.1, 0.06), loc=(x, 0.0, 2.43), color="concrete_stain"))
    m.add(block((4.1, 0.14, 0.06), loc=(0.0, -3.95, 2.43), color="concrete_stain"))
    for x in (-1.95, 1.95):
        for y in (-3.95, 3.95):
            m.add(block((0.12, 0.12, 2.4), loc=(x, y, 1.2), color="rust"))
    for k, (x, y, z) in enumerate(((-1.93, -1.0, 1.5), (1.93, 2.5, 1.1), (1.93, -2.2, 1.9), (-1.93, 3.0, 1.2))):
        m.add(blob(x, y, z, 0.05, 0.05, 0.45, "grime_green", seed=70 + k))  # grime streaks down the tiles
    m.add(block((0.5, 0.02, 0.6), loc=(-1.2, -3.896, 1.4), color="concrete_stain"))  # missing tiles
    for k, (x, y, z) in enumerate(((-1.93, -2.0, 0.8), (1.93, 1.5, 1.9), (-0.8, -3.9, 0.6))):
        m.add(blob(x, y, z, 0.08, 0.3, 0.2, "grime_green", seed=40 + k))


def _posts_and_canopy(m):
    """Four posts on the walls, a corrugated sagging canopy, a hanging corner sheet, a blue tarp."""
    tilt = math.radians(4.0)
    for x in (-1.9, 1.9):  # post tops meet the sloped roof plane
        for y in (-3.9, 3.9):
            m.add(cyl(0.09, 0.25, 3.25 + y * math.sin(tilt) - 0.03, x, y, seg=8, color="rust"))
    m.add(block((4.6, 8.6, 0.06), loc=(0.0, 0.0, 3.25), rot=(tilt, 0.0, 0.0), color="rust"))
    for i in range(-9, 10):  # corrugation ridges across the sheet
        m.add(block((0.1, 8.6, 0.06), loc=(i * 0.2, 0.0, 3.32), rot=(tilt, 0.0, 0.0), color="rust_dark"))
    m.add(block((1.0, 1.1, 0.05), loc=(1.5, 3.4, 2.95), rot=(math.radians(-18), 0.0, math.radians(10)),
                color="rust"))  # sagging corner sheet
    m.add(block((1.0, 0.03, 1.3), loc=(-1.4, 3.98, 2.3), color="tarp_blue"))  # tarp on the front left
    m.add(rod((-1.9, 3.98, 3.1), (-0.9, 3.98, 3.1), 0.03, "metal"))
    for k, (x, y, z) in enumerate(((0.0, 3.0, 3.36), (-1.2, -2.0, 3.36), (1.2, 1.0, 3.36))):
        m.add(blob(x, y, z, 0.25, 0.3, 0.05, "leaf_dark", seed=60 + k))  # moss on the canopy


def _sign(m):
    """Dead station sign on the canopy fascia: white board, blue band, stroke marks, one bent corner."""
    m.add(block((2.6, 0.08, 0.5), loc=(0.0, 4.12, 2.9), color="white"))
    m.add(block((2.6, 0.09, 0.1), loc=(0.0, 4.125, 2.66), color="car_blue"))
    m.add(block((2.6, 0.09, 0.05), loc=(0.0, 4.125, 3.14), color="car_blue"))
    for k in range(6):  # stroke marks stand in for letters (no text in the model)
        m.add(block((0.12, 0.1, 0.26), loc=(-1.1 + k * 0.44, 4.13, 2.9), color="soot"))
    m.add(block((0.25, 0.1, 0.2), loc=(1.3, 4.14, 3.05), rot=(0.0, 0.0, 0.35), color="rust"))
    m.add(rod((-0.9, 4.2, 2.6), (0.9, 4.2, 2.6), 0.05, "soot"))  # dead tube


def build_kiosk(m):
    """Stair kiosk: street slab ring, rails, tiled walls, canopy on posts, station sign, vines."""
    _slab_ring(m)
    _railings(m)
    _walls(m)
    _posts_and_canopy(m)
    _sign(m)
    for k, (x, y) in enumerate(((-2.0, -1.0), (2.0, -3.0), (0.0, -4.0))):
        m.add(blob(x, y, 0.45, 0.14, 0.12, 0.1, "leaf_mid", seed=80 + k))  # dirty vine clumps at the base


def _step(m, k):
    """One step: a solid body under a tread, a worn yellow nosing strip on the edge."""
    y0 = -STEP_RUN * k
    top = -STEP_RISE * k
    m.add(block((FLIGHT_W - 0.1, STEP_RUN, 0.35), loc=(0.0, y0 - STEP_RUN / 2, top - 0.175),
                color="concrete_grey"))
    m.add(block((FLIGHT_W, STEP_RUN, 0.05), loc=(0.0, y0 - STEP_RUN / 2, top + 0.025), color="concrete_stain"))
    m.add(block((FLIGHT_W - 0.1, 0.05, 0.02), loc=(0.0, y0 - 0.03, top + 0.06), color="wheat_gold"))


def build_stair_flight(m):
    """10 steps down 4.0 m (origin at the top step), two steel handrails with posts, a landing."""
    for k in range(STEP_COUNT):
        _step(m, k)
    end_y = -STEP_RUN * STEP_COUNT
    end_z = -STEP_RISE * STEP_COUNT
    m.add(block((FLIGHT_W, 0.9, 0.3), loc=(0.0, end_y - 0.45, end_z - 0.15), color="concrete_stain"))
    for x in (-1.25, 1.25):
        m.add(plank((x, 0.0, 0.05), (x, end_y, end_z + 0.05), Y_DIR, 0.08, 0.1, "concrete_grey"))
        m.add(rod((x, 0.0, 0.9), (x, end_y, end_z + 0.9), 0.05, "metal"))  # handrail follows the tread slope
        for f in (0.0, 0.35, 0.7, 1.0):
            y = end_y * f
            z_tread = end_z * f
            m.add(cyl(0.03, z_tread, z_tread + 0.9, x, y, seg=6, color="rust"))
    m.add(rod((-1.25, end_y, end_z + 0.9), (1.25, end_y, end_z + 0.9), 0.04, "rust"))


def build_station_sign(m):
    """Free-standing dead station sign on two legs: white board, blue bands, stroke marks, a bent corner."""
    m.add(cyl(0.05, 0.0, 2.05, -0.8, 0.0, seg=6, color="metal"))
    m.add(cyl(0.05, 0.0, 2.05, 0.8, 0.0, seg=6, color="metal"))
    m.add(block((0.6, 0.1, 0.15), loc=(-0.8, 0.0, 0.08), color="concrete_grey"))
    m.add(block((0.6, 0.1, 0.15), loc=(0.8, 0.0, 0.08), color="concrete_grey"))
    m.add(block((1.9, 0.08, 0.5), loc=(0.0, 0.0, 2.3), color="white"))
    m.add(block((1.9, 0.09, 0.1), loc=(0.0, 0.0, 2.06), color="car_blue"))
    m.add(block((1.9, 0.09, 0.05), loc=(0.0, 0.0, 2.52), color="car_blue"))
    for k in range(5):
        m.add(block((0.1, 0.1, 0.25), loc=(-0.8 + k * 0.4, 0.0, 2.3), color="soot"))
    m.add(block((0.22, 0.1, 0.18), loc=(0.9, 0.0, 2.5), rot=(0.0, 0.0, 0.4), color="rust"))
    m.add(rod((-0.7, -0.08, 2.0), (0.7, -0.08, 2.0), 0.04, "soot"))  # dark tube under the board


def build_all():
    """Builds the kiosk, stair flight and station sign; returns (name, ok) pairs."""
    specs = (
        ("subway_kiosk_entrance", build_kiosk, 15000, None, FRONT_VIEW),
        ("subway_stair_flight", build_stair_flight, 15000, (0.0, 0.0, 0.0), None),
        ("subway_station_sign", build_station_sign, 15000, None, FRONT_VIEW),
    )
    results = []
    for name, build_fn, budget, grip, view in specs:
        ok = common.run_model(name, CAT, budget, build_fn, grip=grip, view=view)
        results.append((name, ok))
    return results
