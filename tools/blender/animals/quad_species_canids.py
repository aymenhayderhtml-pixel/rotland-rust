"""Canine anatomy for quad_build (ANIMALS-2): wolf, fox and the pet dogs share one body, scaled.

The base body has a 1.0 m shoulder; each animal scales it (wolf 0.80, dog 0.55, fox 0.40) and picks colours.
Canine proportions: deep barrel chest, belly at ~45% of shoulder height, sturdy legs with broad paws,
big skull with a wide blunt muzzle, broad triangular ears.
"""
import quad_build


def _canid(coat, pale, dark, paw, ear, tail_tip, tail_up=False, bushy=1.0, ear_len=1.0):
    if tail_up:  # dog: tail curves up and over
        tail = [((-0.56, 0.84), 0.04, 0.04, "tail_1", None), ((-0.66, 0.90), 0.045, 0.045, "tail_1", None),
                ((-0.72, 1.00), 0.04, 0.04, "tail_2", None), ((-0.72, 1.09), 0.03, 0.03, "tail_2", None),
                ((-0.68, 1.14), 0.01, 0.01, "tail_2", tail_tip)]
    else:  # wild: bushy tail hangs in a soft curve
        b = bushy
        tail = [((-0.56, 0.82), 0.045, 0.045, "tail_1", None), ((-0.66, 0.76), 0.075 * b, 0.075 * b, "tail_1", None),
                ((-0.74, 0.64), 0.09 * b, 0.09 * b, "tail_2", None), ((-0.79, 0.49), 0.075 * b, 0.075 * b, "tail_2", tail_tip),
                ((-0.805, 0.39), 0.02, 0.02, "tail_2", tail_tip)]
    e = ear_len
    return {
        "coat": coat, "belly": (pale, 0.52), "segs": 10, "tail_col": coat, "ear_col": ear,
        "torso": [
            (-0.58, 0.80, 0.64, 0.06, "hips"), (-0.55, 0.88, 0.56, 0.14, "hips"),
            (-0.45, 0.91, 0.54, 0.17, "hips"), (-0.30, 0.89, 0.60, 0.15, "spine"),
            (-0.12, 0.91, 0.55, 0.16, "spine"), (0.04, 0.95, 0.46, 0.19, "spine"),
            (0.18, 0.98, 0.42, 0.20, "chest"), (0.30, 0.97, 0.44, 0.19, "chest"),
            (0.40, 0.91, 0.50, 0.15, "chest"), (0.47, 0.80, 0.56, 0.08, "chest"),
        ],
        "neck": [((0.28, 0.84), 0.15, 0.17), ((0.41, 0.95), 0.125, 0.14), ((0.51, 1.04), 0.105, 0.11),
                 ((0.56, 1.09), 0.095, 0.095)],
        "head": [((0.53, 1.14), 0.07, 0.07, 0.07, None), ((0.59, 1.13), 0.13, 0.10, 0.10, None),
                 ((0.67, 1.10), 0.12, 0.085, 0.09, None), ((0.73, 1.07), 0.08, 0.062, 0.062, None),
                 ((0.80, 1.05), 0.066, 0.052, 0.05, None), ((0.86, 1.04), 0.058, 0.046, 0.045, None),
                 ((0.89, 1.04), 0.045, 0.036, 0.035, dark), ((0.905, 1.04), 0.02, 0.02, 0.02, dark)],
        "jaw": [((0.63, 1.02), 0.08, 0.035, 0.04, pale), ((0.75, 0.995), 0.055, 0.025, 0.025, pale),
                ((0.85, 1.0), 0.035, 0.015, 0.015, pale)],
        "ear": [((0.065, 0.60, 1.19), 0.07, 0.03), ((0.075, 0.595, 1.19 + 0.07 * e), 0.045, 0.02),
                ((0.085, 0.59, 1.19 + 0.13 * e), 0.005, 0.005)],
        "tail": tail,
        "front": {"x": 0.10, "y": 0.30, "st": [
            (0.03, 0.84, 0.09, 0.11, "upper", None), (-0.03, 0.60, 0.07, 0.08, "upper", None),
            (0.0, 0.40, 0.05, 0.055, "upper", None), (0.005, 0.25, 0.043, 0.045, "lower", None),
            (0.01, 0.17, 0.04, 0.042, "lower", None), (0.02, 0.08, 0.042, 0.044, "paw", None),
            (0.045, 0.035, 0.056, 0.05, "paw", paw), (0.08, 0.02, 0.048, 0.022, "paw", paw)]},
        "back": {"x": 0.11, "y": -0.44, "st": [
            (0.0, 0.84, 0.12, 0.14, "upper", None), (0.07, 0.60, 0.09, 0.11, "upper", None),
            (0.0, 0.42, 0.058, 0.065, "upper", None), (-0.08, 0.27, 0.04, 0.045, "lower", None),
            (-0.07, 0.21, 0.037, 0.04, "lower", None), (-0.04, 0.09, 0.039, 0.041, "paw", None),
            (-0.005, 0.035, 0.056, 0.05, "paw", paw), (0.03, 0.02, 0.048, 0.022, "paw", paw)]},
        "joints": {"hips": (-0.50, 0.78), "spine": (-0.20, 0.78), "chest": (0.10, 0.80),
                   "withers": (0.30, 0.88), "poll": (0.55, 1.14), "nose": (0.905, 1.04),
                   "jaw": ((0.63, 1.01), (0.86, 0.99))},
        "extras": [
            ("head", "ell_m", (0.016, 0.014, 0.014), (0.092, 0.70, 1.13), dark),  # eyes
            ("chest", "ell", (0.10, 0.07, 0.15), (0.0, 0.43, 0.70), pale),  # chest bib
            ("head", "ell_m", (0.05, 0.06, 0.06), (0.09, 0.63, 1.07), pale),  # cheek ruff
        ],
    }


def _short_neck(a):
    return quad_build.shift_head(a, -0.05, -0.06)


def _heavy_front(a, k):
    """Wolf: broader chest and shoulders than a pet dog."""
    a = dict(a)
    a["torso"] = [(y, t, b, w * (k if y > -0.05 else 1.0), bn) for y, t, b, w, bn in a["torso"]]
    f = dict(a["front"])
    f["x"] *= k
    f["st"] = [(dy, z, hw * k, hd * k, b, c) if b == "upper" else (dy, z, hw, hd, b, c)
               for dy, z, hw, hd, b, c in f["st"]]
    a["front"] = f
    return a


def wolf():
    base = _canid("rock_mid", "rock_light", "gun_black", "rock_dark", "rock_mid", "rock_dark", bushy=1.2)
    a = _heavy_front(quad_build.lower(_short_neck(base), 0.05), 1.15)
    a["extras"] = a["extras"] + [
        ("neck", "ell", (0.17, 0.15, 0.19), (0.0, 0.36, 0.86), "rock_mid"),  # neck ruff
    ]
    return quad_build.make_spec(quad_build.scaled(a, 0.80), "wolf", 8000)


def fox():
    base = _canid("leaf_orange", "white", "gun_black", "gun_black", "leaf_orange", "white", bushy=1.9, ear_len=1.35)
    a = quad_build.lower(_short_neck(base), 0.12)  # low, sleek stance
    return quad_build.make_spec(quad_build.scaled(a, 0.40), "fox", 8000)


def dog(coat, accent):
    """Pet dog (dog_tan / dog_dark): curled-up tail, cream bib, coloured ears."""
    base = _canid(coat, "dog_cream", "gun_black", accent, accent, coat, tail_up=True, ear_len=0.85)
    return quad_build.make_spec(quad_build.scaled(quad_build.lower(quad_build.shift_head(base, -0.04, -0.03), 0.10), 0.55), "dog", 8000)
