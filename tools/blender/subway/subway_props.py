"""R46a small underground props: collapsed ceiling tile, pillar, wall tile panel, dead light, litter pile,
tunnel rubble plug, fallen grating. Origins bottom centre. No colliders (03 owns the collision boxes).
"""
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob, cyl, rod, scatter, add_all  # noqa: E402

FRONT_VIEW = (0.5, 0.9, 0.6)


def build_ceiling_tile(m):
    """Ceiling panel 1.2 x 0.6 m, half fallen (tilted), metal grid edge, a hole, dangling cable, dirt."""
    m.add(block((1.2, 0.6, 0.03), loc=(0.0, 0.0, 0.5), rot=(0.35, 0.0, 0.0), color="limestone"))
    m.add(block((0.4, 0.3, 0.012), loc=(0.3, 0.05, 0.7), rot=(0.35, 0.0, 0.0), color="soot"))  # hole
    for x in (-0.6, 0.6):  # grid edges
        m.add(rod((x, -0.3, 0.4), (x, 0.3, 0.9), 0.025, "chrome"))
    for z_off in (-0.3, 0.3):
        m.add(rod((-0.6, z_off * 0.85, 0.5), (0.6, z_off * 0.85, 0.95), 0.025, "chrome"))
    m.add(rod((0.1, 0.0, 0.68), (0.1, 0.0, -0.15), 0.012, "tire_black"))  # dangling cable
    m.add(blob(0.1, 0.0, -0.17, 0.03, 0.03, 0.03, "metal", seed=5))
    m.add(block((1.0, 0.03, 0.02), loc=(0.0, -0.25, 0.42), color="grime_green"))  # water stain


def build_pillar(m):
    """Square tiled pillar 0.9 m x 3.2 m: plinth, cap, tile seams on four faces, cracks, chipped corner,
    grime and moss at the base."""
    m.add(block((1.0, 1.0, 0.15), loc=(0.0, 0.0, 0.075), color="concrete_grey"))
    m.add(block((0.9, 0.9, 3.05), loc=(0.0, 0.0, 1.675), color="limestone_dark"))
    m.add(block((1.04, 1.04, 0.1), loc=(0.0, 0.0, 0.2), color="concrete_stain"))  # moulding over the plinth
    m.add(block((1.0, 1.0, 0.12), loc=(0.0, 0.0, 3.26), color="concrete_grey"))
    m.add(block((0.94, 0.94, 0.05), loc=(0.0, 0.0, 3.15), color="concrete_stain"))  # cap moulding
    m.add(rod((0.45, 0.45, 0.8), (0.52, 0.5, 1.05), 0.03, "rust"))  # rebar at the chipped corner
    m.add(blob(-0.46, 0.0, 2.0, 0.04, 0.12, 0.5, "rust", seed=21))  # rust stain down one face
    for z in (0.6, 1.2, 1.8, 2.4, 3.0):  # seams: a thin band on each face
        m.add(block((0.92, 0.012, 0.02), loc=(0.0, -0.456, z), color="mortar"))
        m.add(block((0.92, 0.012, 0.02), loc=(0.0, 0.456, z), color="mortar"))
        m.add(block((0.012, 0.92, 0.02), loc=(-0.456, 0.0, z), color="mortar"))
        m.add(block((0.012, 0.92, 0.02), loc=(0.456, 0.0, z), color="mortar"))
    m.add(block((0.02, 0.012, 0.8), loc=(0.2, -0.456, 1.9), rot=(0.0, 0.0, 0.2), color="soot"))  # crack
    m.add(block((0.2, 0.2, 0.2), loc=(0.45, 0.45, 0.1), color="concrete_stain"))  # chipped corner
    for k, (x, y) in enumerate(((-0.45, -0.46), (0.3, 0.46), (0.46, -0.2))):
        m.add(blob(x, y, 0.3, 0.05, 0.05, 0.3, "grime_green", seed=20 + k))  # stains down the tiles
    m.add(blob(-0.5, -0.5, 0.2, 0.12, 0.12, 0.08, "leaf_dark", seed=30))
    m.add(blob(0.5, -0.5, 0.2, 0.1, 0.1, 0.07, "swamp_moss", seed=31))


def build_wall_tile_panel(m):
    """Wall panel 2 m x 2.4 m x 0.1 m of white tiles, one missing row (dark mortar), cracks, grime."""
    m.add(block((2.0, 0.1, 1.2), loc=(0.0, 0.0, 0.6), color="limestone"))
    m.add(block((2.0, 0.1, 0.9), loc=(0.0, 0.0, 1.95), color="limestone"))
    m.add(block((2.0, 0.1, 0.3), loc=(0.0, 0.0, 1.35), color="mortar"))  # missing row: bare wall
    for z in (0.3, 0.6, 0.9, 1.2, 1.5, 1.8, 2.1):
        m.add(block((2.0, 0.012, 0.015), loc=(0.0, 0.051, z), color="mortar"))
    for x in (-0.75, -0.25, 0.25, 0.75):
        m.add(block((0.015, 0.012, 2.4), loc=(x, 0.051, 1.2), color="mortar"))
    m.add(block((0.4, 0.012, 0.012), loc=(0.3, 0.052, 2.2), color="soot"))  # crack
    m.add(block((0.04, 0.012, 0.5), loc=(-0.6, 0.052, 2.0), rot=(0.0, 0.0, 0.2), color="soot"))
    for k, (x, z) in enumerate(((-0.8, 0.2), (0.9, 0.7), (0.2, 2.3))):
        m.add(blob(x, 0.055, z, 0.12, 0.01, 0.1, "grime_green", seed=50 + k))


def build_hall_light_dead(m):
    """Dead strip light on two chains: metal shade, cracked tube (no glow), a hanging wire."""
    m.add(block((1.2, 0.3, 0.04), loc=(0.0, 0.0, 0.12), color="metal"))
    m.add(block((1.25, 0.04, 0.08), loc=(0.0, -0.17, 0.12), color="rust"))
    m.add(block((1.25, 0.04, 0.08), loc=(0.0, 0.17, 0.12), color="rust"))
    m.add(rod((-0.5, 0.0, 0.05), (0.5, 0.0, 0.05), 0.05, "glass_tint"))  # tube, dead
    m.add(block((0.02, 0.03, 0.02), loc=(0.15, 0.0, 0.05), color="soot"))  # crack in the tube
    for x in (-0.45, 0.45):
        for k in range(5):
            m.add(blob(x, 0.0, 0.2 + k * 0.2, 0.02, 0.02, 0.03, "metal", seed=int(x * 10) + k))
        m.add(rod((x, 0.0, 1.2), (x, 0.0, 1.5), 0.02, "metal"))
    m.add(rod((0.6, 0.1, 0.14), (0.62, 0.1, 0.9), 0.01, "tire_black"))  # loose wire


def build_litter_pile(m):
    """Small pile of cups, bags, paper and a shoe: dirty, many small parts."""
    rng = random.Random(123)
    for k in range(7):  # paper cups, some crushed
        x, y = rng.uniform(-0.4, 0.4), rng.uniform(-0.3, 0.3)
        m.add(cyl(0.05, 0.0, 0.1, x, y, seg=6, color="bone_white"))
    for k in range(4):  # plastic bags
        x, y = rng.uniform(-0.35, 0.35), rng.uniform(-0.3, 0.3)
        m.add(blob(x, y, 0.06, 0.12, 0.1, 0.05, "tarp_blue", seed=200 + k))
    for k in range(6):  # paper scraps
        x, y = rng.uniform(-0.45, 0.45), rng.uniform(-0.35, 0.35)
        m.add(block((0.12, 0.09, 0.01), loc=(x, y, 0.02 + k * 0.004), rot=(0.0, 0.0, rng.uniform(0, 3)),
                    color="bone_white"))
    m.add(block((0.26, 0.1, 0.08), loc=(0.2, -0.15, 0.04), rot=(0.0, 0.0, 0.5), color="shoe_dark"))
    m.add(block((0.1, 0.06, 0.04), loc=(-0.3, 0.2, 0.02), color="carrot_orange"))  # food box scrap
    add_all(m, scatter(44, 6, (-0.4, 0.4), (-0.3, 0.3), 0.03, (0.03, 0.05), ("grime_green", "soot")))


def _arch(m, radius, z_mid, half_w, t_count):
    """Tunnel mouth arch: two straight sides and a half ring of blocks, 3 m wide, 3 m high."""
    for x in (-half_w, half_w):
        m.add(block((0.45, 0.6, 1.5), loc=(x, 0.0, 0.75), color="concrete_stain"))
    for k in range(t_count):
        t = math.pi * (k + 0.5) / t_count
        x, z = radius * math.cos(t), z_mid + radius * math.sin(t)
        m.add(block((0.36, 0.6, 0.35), loc=(x, 0.0, z), rot=(0.0, -(t + math.pi / 2), 0.0),
                    color="concrete_stain" if k % 2 else "concrete_grey"))


def build_rubble_plug(m):
    """Tunnel mouth plugged with broken concrete: arch, rubble pile, rebar, fallen slab. No tunnel behind."""
    _arch(m, radius=1.5, z_mid=1.5, half_w=1.6, t_count=14)
    rng = random.Random(71)
    for k in range(26):  # rubble pile inside the mouth
        x = rng.uniform(-1.3, 1.3)
        z = rng.uniform(0.15, 1.7)
        s = rng.uniform(0.2, 0.4)
        m.add(block((s, 0.5, s * 0.8), loc=(x, 0.0, z), rot=(rng.uniform(0, 1), rng.uniform(0, 1), 0.3),
                    color=("limestone_dark", "concrete_stain", "rock_mid")[k % 3]))
    for k in range(5):  # rebar sticking out
        x = rng.uniform(-1.0, 1.0)
        m.add(rod((x, 0.0, 1.5), (x + rng.uniform(-0.3, 0.3), 0.0, 2.1 + k * 0.1), 0.03, "rust"))
    m.add(block((2.4, 0.8, 0.3), loc=(0.2, 0.0, 1.9), rot=(0.3, 0.1, 0.2), color="concrete_grey"))  # slab


def build_grating_fallen(m):
    """Fallen steel grating 1 m x 2 m: frame, bars, one bent corner lifted off the floor."""
    parts = [block((1.0, 0.04, 0.05), loc=(0.0, s * 1.0, 0.025), color="rust") for s in (-1, 1)]
    parts += [block((0.04, 2.0, 0.05), loc=(s * 0.5, 0.0, 0.025), color="rust") for s in (-1, 1)]
    for k in range(-4, 5):  # bars
        parts.append(block((0.02, 2.0, 0.03), loc=(k * 0.1, 0.0, 0.02), color="metal"))
    for k in range(-9, 10):
        parts.append(block((1.0, 0.02, 0.03), loc=(0.0, k * 0.1, 0.02), color="metal"))
    add_all(m, parts)
    m.add(block((0.15, 0.15, 0.1), loc=(0.45, 0.95, 0.12), rot=(0.0, 0.0, 0.6), color="rust_dark"))  # bent lip


def build_all():
    """Builds the small underground props; returns (name, ok) pairs."""
    specs = (
        ("subway_ceiling_tile_collapsed", build_ceiling_tile, 15000, None, FRONT_VIEW),
        ("subway_pillar", build_pillar, 15000, None, FRONT_VIEW),
        ("subway_wall_tile_panel", build_wall_tile_panel, 15000, None, FRONT_VIEW),
        ("subway_hall_light_dead", build_hall_light_dead, 15000, None, FRONT_VIEW),
        ("subway_litter_pile", build_litter_pile, 15000, None, FRONT_VIEW),
        ("subway_rubble_plug", build_rubble_plug, 15000, None, FRONT_VIEW),
        ("subway_grating_fallen", build_grating_fallen, 15000, None, FRONT_VIEW),
    )
    results = []
    for name, build_fn, budget, grip, view in specs:
        ok = common.run_model(name, CAT, budget, build_fn, grip=grip, view=view)
        results.append((name, ok))
    return results
