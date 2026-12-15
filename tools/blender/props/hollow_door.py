"""hollow_door: round sealed stone door ~3 m wide in a rough frame, three carved rings (one open),
cracks and faint growth at the edges (4-10k tris)."""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import common  # noqa: E402

NAME, CATEGORY, BUDGET = "hollow_door", "props", 10000

DOOR_Y = 0.20    # centre of the round slab (+Y is the front; Godot -Z)
FACE_Y = 0.35    # front face of the slab: carvings stand on it
DOOR_Z = 1.60    # centre height of the door (m)
RIM_R = 1.50     # slab radius (m): about 3 m across


def _carved_ring(model, radius, segments, gap_from=None, gap_to=None, bar=0.05):
    """Ring of raised bars standing in the XZ plane on the slab face.
    Bars between gap_from..gap_to (radians) are left out, so the ring looks open."""
    for i in range(segments):
        a = math.tau * i / segments
        if gap_from is not None and gap_from <= a <= gap_to:
            continue
        arc = math.tau * radius / segments * 1.15
        mark = common.make_box((arc, bar, bar), color="rock_light")
        common.transform(mark, loc=(radius * math.cos(a), FACE_Y + bar / 2, DOOR_Z + radius * math.sin(a)),
                         rot=(0.0, a + math.pi / 2, 0.0))
        model.add(mark)


def _crack(model, cx, cz, length, angle):
    """Dark thin seam on the slab face, from (cx, cz) at `angle` (radians, in the XZ plane)."""
    seam = common.make_box((length, 0.02, 0.025), color="rock_dark")
    common.transform(seam, loc=(cx, FACE_Y + 0.01, cz), rot=(0.0, angle, 0.0))
    model.add(seam)


def build(model):
    # Round sealed slab: a 24-sided disc, 0.30 m thick, standing in the XZ plane (faces +Y)
    slab = common.make_frustum(RIM_R, RIM_R, -0.15, 0.15, segments=24, color="rock_mid")
    common.transform(slab, loc=(0.0, DOOR_Y, DOOR_Z), rot=(math.pi / 2, 0.0, 0.0))
    model.add(slab)
    # Rough rim: 36 uneven stone blocks (small jittered spheres) around the slab edge, behind the face
    for i in range(36):
        a = math.tau * i / 36
        model.add(common.make_icosphere(subdiv=2, jitter=0.18, seed=100 + i, radius=(0.13, 0.12, 0.10),
                                        loc=((RIM_R + 0.05) * math.cos(a), 0.18,
                                             DOOR_Z + (RIM_R + 0.05) * math.sin(a)),
                                        color="rock_dark"))
    # Three carved rings on the face, one open (the middle ring has a gap down-right)
    _carved_ring(model, radius=1.20, segments=40)
    _carved_ring(model, radius=0.82, segments=32, gap_from=math.pi * 1.6, gap_to=math.pi * 1.95)
    _carved_ring(model, radius=0.44, segments=24)
    # Cracks: four seams radiating from the inner ring, one running out to the rim
    _crack(model, 0.60, DOOR_Z + 0.30, 0.55, 0.6)
    _crack(model, -0.30, DOOR_Z - 0.55, 0.70, -0.9)
    _crack(model, -0.80, DOOR_Z + 0.25, 0.40, 2.3)
    _crack(model, 0.95, DOOR_Z - 0.40, 0.50, -2.1)
    # Rough frame: two rounded pillars and a lintel, all icospheres stretched to shape
    for sx in (-1.90, 1.90):
        model.add(common.make_icosphere(subdiv=4, jitter=0.10, seed=int(3 + sx * 10) % 97,
                                        radius=(0.38, 0.45, 1.60), loc=(sx, 0.0, 1.60),
                                        color="rock_mid"))
    model.add(common.make_icosphere(subdiv=3, jitter=0.10, seed=21, radius=(2.20, 0.45, 0.36),
                                    loc=(0.0, 0.0, 3.20), color="rock_dark"))
    # Faint growth at the edges: small moss clumps at the base and the rim
    for deg in (200, 222, 246, 312, 332):
        a = math.radians(deg)
        model.add(common.make_icosphere(subdiv=3, jitter=0.25, seed=deg,
                                        radius=(0.09, 0.05, 0.07),
                                        loc=((RIM_R + 0.02) * math.cos(a), 0.22,
                                             DOOR_Z + (RIM_R + 0.02) * math.sin(a)),
                                        color="swamp_moss"))
    # Two chipped pebbles at the foot
    model.add(common.make_icosphere(subdiv=1, jitter=0.2, seed=9, radius=(0.12, 0.10, 0.08),
                                    loc=(0.85, 0.40, 0.08), color="rock_dark"))
    model.add(common.make_icosphere(subdiv=1, jitter=0.2, seed=10, radius=(0.09, 0.08, 0.06),
                                    loc=(-0.95, 0.42, 0.06), color="rock_dark"))


def main():
    return 0 if common.run_model(NAME, CATEGORY, BUDGET, build) else 1


if __name__ == "__main__":
    sys.exit(main())
