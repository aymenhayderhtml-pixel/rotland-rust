"""Static (unrigged) lofted animals for pens and the wild (ANIMALS-2): goat, rabbit, chicken.

Run: blender -b --python tools/blender/animals/quad_static.py [-- goat rabbit]
Same lofted method as quad_build, merged into one mesh with no armature (the game moves these whole,
hop for rabbits). Origin at the feet, +Y forward. Writes assets/models/animals/<name>.glb + preview.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, HERE)

import common  # noqa: E402
import bird_build  # noqa: E402
import quad_build  # noqa: E402
import quad_species_deer  # noqa: E402
import wild_mesh  # noqa: E402

PALE = "rabbit_pale"


def _goat_anatomy():
    a = quad_build.scaled(quad_species_deer._deer_anatomy(), 0.72)
    a["coat"], a["belly"] = "white", None
    a["torso"] = [(y, t, b + 0.01, w * 1.25, bone) for y, t, b, w, bone in a["torso"]]
    for side in ("front", "back"):
        a[side] = dict(a[side])
        a[side]["x"] *= 1.15
        a[side]["st"] = [(dy, z, hw * 1.4, hd * 1.35, b, col) for dy, z, hw, hd, b, col in a[side]["st"]]
    # Shorter, blunter face; ears out to the side
    a["head"] = [(p, hw * 1.1, rt, rb, col) for p, hw, rt, rb, col in a["head"][:-2]] + [
        ((0.495, 0.885), 0.026, 0.022, 0.022, "rock_mid")]
    a["jaw"] = [(p, hw, rt, rb, "white") for p, hw, rt, rb, _ in a["jaw"][:-1]]
    a["ear"] = [((0.04, 0.355, 0.985), 0.016, 0.008), ((0.10, 0.345, 0.965), 0.026, 0.008),
                ((0.14, 0.34, 0.95), 0.004, 0.004)]
    a["tail"] = [((-0.42, 0.69), 0.02, 0.012, "tail_1", None), ((-0.45, 0.72), 0.022, 0.012, "tail_1", None),
                 ((-0.46, 0.76), 0.012, 0.008, "tail_2", None), ((-0.46, 0.78), 0.004, 0.004, "tail_2", None)]
    horn = [((0.025, 0.355, 1.005), 0.014, 0.016, 0.016), ((0.04, 0.33, 1.06), 0.012, 0.013, 0.013),
            ((0.055, 0.28, 1.10), 0.009, 0.01, 0.01), ((0.07, 0.22, 1.11), 0.006, 0.006, 0.006),
            ((0.08, 0.18, 1.09), 0.002, 0.002, 0.002)]
    beard = [((0.0, 0.43, 0.87), 0.012, 0.012, 0.012), ((0.0, 0.425, 0.82), 0.016, 0.014, 0.014),
             ((0.0, 0.415, 0.77), 0.004, 0.004, 0.004)]
    a["extras"] = [("head", "loft_m", horn, "rock_mid", 6), ("jaw", "loft", beard, "rock_light", 6),
                   ("head", "ell_m", (0.01, 0.011, 0.01), (0.04, 0.405, 0.965), "bark_dark")]
    a["neck"] = [(p, hw * 1.3, hd * 1.2) for p, hw, hd in a["neck"]]
    return quad_build.shift_head(a, -0.05, -0.10)  # goats carry the head lower than deer


def _rabbit_anatomy():
    return quad_build.shift_head(_rabbit_raw(), -0.012, -0.02)


def _rabbit_raw():
    return {
        "coat": "rabbit_fur", "belly": (PALE, 0.07), "segs": 10, "unit": 0.25, "tail_col": PALE,
        "torso": [(-0.13, 0.14, 0.05, 0.03, "hips"), (-0.11, 0.19, 0.035, 0.075, "hips"),
                  (-0.06, 0.215, 0.03, 0.09, "hips"), (0.0, 0.21, 0.05, 0.08, "spine"),
                  (0.05, 0.205, 0.065, 0.07, "chest"), (0.09, 0.20, 0.08, 0.06, "chest"),
                  (0.12, 0.195, 0.10, 0.045, "chest"), (0.14, 0.185, 0.125, 0.025, "chest")],
        "neck": [((0.07, 0.165), 0.045, 0.035), ((0.10, 0.20), 0.05, 0.046), ((0.125, 0.235), 0.042, 0.042)],
        "head": [((0.115, 0.255), 0.03, 0.03, 0.03, None), ((0.135, 0.26), 0.045, 0.04, 0.04, None),
                 ((0.165, 0.25), 0.04, 0.033, 0.035, None), ((0.19, 0.235), 0.028, 0.025, 0.026, None),
                 ((0.205, 0.228), 0.018, 0.016, 0.016, PALE), ((0.212, 0.226), 0.008, 0.008, 0.008, "skin_light")],
        "jaw": [((0.15, 0.225), 0.03, 0.012, 0.015, PALE), ((0.19, 0.215), 0.018, 0.008, 0.01, PALE)],
        "ear": [((0.02, 0.13, 0.285), 0.015, 0.014), ((0.03, 0.115, 0.34), 0.022, 0.012),
                ((0.037, 0.095, 0.40), 0.016, 0.009), ((0.04, 0.085, 0.43), 0.004, 0.004)],
        "tail": [((-0.125, 0.15), 0.02, 0.02, "tail_1", PALE), ((-0.145, 0.16), 0.03, 0.03, "tail_1", PALE),
                 ((-0.16, 0.17), 0.015, 0.015, "tail_2", PALE), ((-0.165, 0.175), 0.004, 0.004, "tail_2", PALE)],
        "front": {"x": 0.035, "y": 0.08, "st": [
            (0.0, 0.12, 0.03, 0.035, "upper", None), (0.005, 0.08, 0.018, 0.02, "upper", None),
            (0.01, 0.045, 0.014, 0.015, "lower", None), (0.012, 0.02, 0.013, 0.013, "paw", None),
            (0.03, 0.01, 0.014, 0.01, "paw", None), (0.045, 0.006, 0.01, 0.006, "paw", None)]},
        "back": {"x": 0.06, "y": -0.07, "st": [
            (0.0, 0.15, 0.055, 0.07, "upper", None), (0.03, 0.09, 0.05, 0.06, "upper", None),
            (0.01, 0.05, 0.03, 0.035, "upper", None), (-0.04, 0.03, 0.02, 0.02, "lower", None),
            (-0.045, 0.012, 0.018, 0.012, "paw", PALE), (0.0, 0.01, 0.02, 0.01, "paw", PALE),
            (0.05, 0.008, 0.016, 0.008, "paw", PALE)]},
        "joints": {"hips": (-0.08, 0.15), "spine": (-0.02, 0.16), "chest": (0.04, 0.16), "withers": (0.09, 0.18),
                   "poll": (0.12, 0.255), "nose": (0.212, 0.226), "jaw": ((0.15, 0.225), (0.19, 0.21))},
        "extras": [("head", "ell_m", (0.008, 0.008, 0.009), (0.035, 0.165, 0.262), "bark_dark")],
    }


ANIMALS = {"goat": (_goat_anatomy, 6000), "rabbit": (_rabbit_anatomy, 3000)}


def _chicken(model):
    body, legs = bird_build.body(bird_build.CHICKEN)
    for bm in body + legs:
        model.add(bm)


def _build(name):
    if name == "chicken":
        return common.run_model(name, "animals", 4000, _chicken)
    anatomy, budget = ANIMALS[name]
    spec = quad_build.make_spec(anatomy(), "static", budget)

    def fill(model):
        for part in wild_mesh.part_list(spec):
            model.add(wild_mesh._part_mesh(part, spec))
    return common.run_model(name, "animals", budget, fill)


def main():
    names = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else list(ANIMALS) + ["chicken"]
    return 0 if all(_build(n) for n in names) else 1


if __name__ == "__main__":
    sys.exit(main())
