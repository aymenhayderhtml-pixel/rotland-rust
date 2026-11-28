"""R46b tunnel props: crawl gap in a rubble wall, dead signal light, side rubble pile, dead wall lamp."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402
from subway_geom import CAT, block, blob, cyl, rod, add_all, scatter  # noqa: E402

BUDGET = 15000
GAP_W = 1.2
GAP_H = 1.0


def build_crawl_gap(m):
    """Rubble wall 3.0 m wide, 2.0 m high, 1.0 m thick, with a 1.2 x 1.0 m opening through it (not filled)."""
    m.add(block((0.9, 1.0, 2.0), loc=(-GAP_W / 2 - 0.45, 0.0, 1.0), color="rock_mid"))
    m.add(block((0.9, 1.0, 2.0), loc=(GAP_W / 2 + 0.45, 0.0, 1.0), color="concrete_grey"))
    m.add(block((GAP_W, 1.0, 1.0), loc=(0.0, 0.0, GAP_H + 0.5), color="rock_mid"))  # lintel over the gap
    for x in (-0.9, -0.3, 0.3, 0.9):  # cracked chunks on the wall face
        m.add(block((0.35, 0.05, 0.3), loc=(x, -0.52, 1.7), color="concrete_stain"))
    # Rebar frame at the opening edges
    for x in (-GAP_W / 2, GAP_W / 2):
        m.add(rod((x, -0.55, 0.0), (x, -0.55, GAP_H), 0.04, "rust"))
        m.add(rod((x, 0.55, 0.0), (x, 0.55, GAP_H), 0.04, "rust"))
    m.add(rod((-GAP_W / 2 - 0.2, -0.55, 2.3), (-GAP_W / 2 + 0.15, -0.55, 2.1), 0.04, "rust"))  # bent rods up top
    m.add(rod((GAP_W / 2 + 0.2, 0.55, 2.2), (GAP_W / 2 - 0.1, 0.55, 2.4), 0.04, "rust_dark"))
    add_all(m, scatter(1501, 20, (-2.0, 2.0), (-1.2, 1.2), 0.05, (0.12, 0.25),
                       ("rock_mid", "rock_dark", "concrete_stain", "dirt")))  # debris at the foot


def build_signal_light(m):
    """3.0 m signal post with a dead three-lens head on an arm, a ladder cage, origin at the post foot."""
    m.add(block((0.4, 0.4, 0.05), loc=(0.0, 0.0, 0.025), color="concrete_grey"))  # base plate
    m.add(cyl(0.06, 0.05, 3.0, 0.0, 0.0, seg=6, color="metal"))
    m.add(rod((0.0, 0.0, 2.8), (0.0, 0.5, 2.8), 0.06, "metal"))  # arm
    m.add(block((0.28, 0.25, 0.8), loc=(0.0, 0.5, 2.5), color="soot"))  # lamp head
    m.add(block((0.32, 0.04, 0.84), loc=(0.0, 0.5, 2.5), color="rust_dark"))  # visor
    for z in (2.7, 2.5, 2.3):  # three lenses, all dark
        bm = common.make_frustum(0.08, 0.08, -0.02, 0.02, segments=8, color="glass_dark")
        common.transform(bm, rot=(math.pi / 2, 0.0, 0.0), loc=(0.0, 0.64, z))
        m.add(bm)
    m.add(rod((-0.07, 0.66, 2.62), (0.06, 0.66, 2.5), 0.01, "soot"))  # cracked lens
    for x in (-0.12, 0.12):  # ladder cage on the post, front
        m.add(cyl(0.02, 0.3, 2.8, x, -0.12, seg=4, color="rust_dark"))
    for z in (0.5, 0.9, 1.3, 1.7, 2.1, 2.5):  # cage hoops and rungs
        m.add(rod((-0.12, -0.12, z), (0.12, -0.12, z), 0.02, "rust_dark"))
    m.add(blob(0.1, 0.1, 0.12, 0.1, 0.1, 0.1, "rust_dark", seed=1600))  # rust at the foot


def build_rubble_side_pile(m):
    """3 x 2 m pile of broken concrete, rebar, a fallen slab corner and dust. Origin at the bottom centre."""
    add_all(m, scatter(1701, 26, (-1.4, 1.4), (-0.8, 0.8), 0.15, (0.18, 0.35),
                       ("concrete_grey", "concrete_stain", "rock_mid", "limestone_dark")))
    m.add(block((1.6, 1.2, 0.5), loc=(0.2, 0.0, 0.25), color="concrete_grey"))  # fallen slab corner
    m.add(block((0.9, 0.9, 0.5), loc=(-0.9, 0.2, 0.25), color="rock_dark"))
    for k in range(4):  # rebar sticking out
        m.add(rod((-0.6 + 0.4 * k, -0.2, 0.2), (-0.3 + 0.4 * k, 0.4 + 0.1 * k, 0.9 - 0.1 * k), 0.03, "rust"))
    add_all(m, scatter(1702, 6, (-1.2, 1.2), (-0.6, 0.6), 0.05, (0.35, 0.5),
                       ("soot", "dirt")))  # dust and grime on top


def build_wall_lamp_dead(m):
    """Dead wall lamp on a bracket with a cracked cover. Origin at the wall contact, the lamp sticks out +Y."""
    m.add(block((0.2, 0.04, 0.3), loc=(0.0, -0.02, 0.0), color="metal"))  # wall plate
    m.add(rod((0.0, 0.0, 0.0), (0.0, 0.2, 0.0), 0.04, "metal"))  # bracket
    m.add(block((0.5, 0.18, 0.14), loc=(0.0, 0.28, 0.0), color="metal"))  # housing
    m.add(block((0.46, 0.02, 0.1), loc=(0.0, 0.38, 0.0), color="glass_dark"))  # dead cover
    for x in (-0.2, -0.07, 0.07, 0.2):  # cover guard bars
        m.add(rod((x, 0.36, -0.07), (x, 0.4, -0.07), 0.015, "metal"))
        m.add(rod((x, 0.36, 0.07), (x, 0.4, 0.07), 0.015, "metal"))
    m.add(block((0.14, 0.12, 0.03), loc=(0.0, 0.1, 0.09), color="rust_dark"))  # top mounting bracket
    m.add(rod((-0.15, 0.39, 0.03), (0.05, 0.39, -0.03), 0.015, "soot"))  # crack


def build_all():
    """Builds the four props; returns (name, ok) pairs."""
    specs = (
        ("subway_crawl_gap", build_crawl_gap, None),
        ("subway_signal_light", build_signal_light, (0.0, 0.0, 0.0)),
        ("subway_rubble_side_pile", build_rubble_side_pile, None),
        ("subway_tunnel_wall_lamp_dead", build_wall_lamp_dead, (0.0, 0.0, 0.0)),
    )
    return [(name, common.run_model(name, CAT, BUDGET, fn, grip=grip)) for name, fn, grip in specs]
