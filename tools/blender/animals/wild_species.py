"""Wild animal data (V12-01): deer, deer_buck, rabbit, boar, wolf, fox, bear, cougar.

Bone names and layout follow docs/ANIMAL_CONTRACT.md (the dog's bone list). Only the sizes differ.
Metres, Blender axes: +Y is forward (-Z in Godot), +Z is up. Each species lists its bones (name:
(parent, head, tail)), its legs and its mesh parts. A part is rigid: 100% on one bone.
Parts: ("seg", bone, p0, p1, width, depth, colour) runs along a bone; ("box", bone, size, loc, colour).
Deer, boar, bear, cougar, wolf and fox are lofted (quad_species_*.py via quad_build.py, ANIMALS-2).
"""

import quad_species_canids  # noqa: E402
import quad_species_deer  # noqa: E402
import quad_species_heavy  # noqa: E402

LEG_NAMES = ["FL", "FR", "BL", "BR"]

# Shared body bones for the quadruped rig (same names as the dog)
_BODY_BONES = ["root", "hips", "spine", "chest", "neck", "head", "jaw", "ear_L", "ear_R", "tail_1", "tail_2"]


def _rabbit():
    return {
        "style": "rabbit",
        "bones": {
            "root": (None, (0.0, 0.0, 0.0), (0.0, 0.0, 0.04)),
            "hips": ("root", (0.0, -0.09, 0.19), (0.0, -0.04, 0.19)),
            "spine": ("hips", (0.0, -0.04, 0.19), (0.0, 0.02, 0.20)),
            "chest": ("spine", (0.0, 0.02, 0.20), (0.0, 0.08, 0.21)),
            "neck": ("chest", (0.0, 0.08, 0.21), (0.0, 0.11, 0.25)),
            "head": ("neck", (0.0, 0.11, 0.25), (0.0, 0.19, 0.27)),
            "jaw": ("head", (0.0, 0.14, 0.23), (0.0, 0.19, 0.22)),
            "ear_L": ("head", (-0.025, 0.11, 0.29), (-0.035, 0.10, 0.41)),
            "ear_R": ("head", (0.025, 0.11, 0.29), (0.035, 0.10, 0.41)),
            "tail_1": ("hips", (0.0, -0.12, 0.19), (0.0, -0.15, 0.20)),
            "tail_2": ("tail_1", (0.0, -0.15, 0.20), (0.0, -0.16, 0.21)),
        },
        "legs": {
            "FL": ("chest", -0.045, 0.06, 0.19), "FR": ("chest", 0.045, 0.06, 0.19),
            "BL": ("hips", -0.05, -0.10, 0.19), "BR": ("hips", 0.05, -0.10, 0.19),
        },
        "knee_z": 0.08, "ankle_z": 0.02, "paw_len": 0.05, "paw_w": 0.035,
        "upper_w": 0.04, "lower_w": 0.03,
        "coat": "rabbit_fur", "hoof": "rabbit_pale",
        "parts": [
            ("ell", "hips", (0.065, 0.075, 0.075), (0.0, -0.08, 0.18), "rabbit_fur"),
            ("ell", "chest", (0.055, 0.06, 0.065), (0.0, 0.04, 0.19), "rabbit_fur"),
            ("ell", "spine", (0.045, 0.09, 0.025), (0.0, -0.02, 0.12), "rabbit_pale"),  # belly
            ("ell", "head", (0.042, 0.055, 0.042), (0.0, 0.16, 0.265), "rabbit_fur"),
            ("ell", "head", (0.028, 0.03, 0.026), (0.0, 0.205, 0.25), "rabbit_pale"),  # muzzle
            ("ell", "head", (0.01, 0.006, 0.008), (0.0, 0.234, 0.255), "bark_dark"),  # nose
            ("ell", "head", (0.01, 0.01, 0.011), (0.036, 0.18, 0.275), "bark_dark"),  # eyes
            ("ell", "head", (0.01, 0.01, 0.011), (-0.036, 0.18, 0.275), "bark_dark"),
            ("seg", "jaw", (0.0, 0.14, 0.23), (0.0, 0.19, 0.22), 0.035, 0.025, "rabbit_fur"),
            ("tube", "ear_L", [((-0.022, 0.11, 0.29), 0.012, 0.006), ((-0.03, 0.105, 0.35), 0.02, 0.007),
                               ((-0.036, 0.10, 0.41), 0.006, 0.004)], "rabbit_fur"),
            ("tube", "ear_R", [((0.022, 0.11, 0.29), 0.012, 0.006), ((0.03, 0.105, 0.35), 0.02, 0.007),
                               ((0.036, 0.10, 0.41), 0.006, 0.004)], "rabbit_fur"),
            ("ell", "tail_1", (0.03, 0.03, 0.03), (0.0, -0.145, 0.20), "rabbit_pale"),
            ("ell", "tail_2", (0.015, 0.015, 0.015), (0.0, -0.165, 0.21), "rabbit_pale"),
        ],
        "budget": 1500,
    }


# Every model the build script makes. Rabbit is defined above; the rest live in wild_species_*.py.
SPECIES = {
    "deer": quad_species_deer.deer(),
    "deer_buck": quad_species_deer.deer_buck(),
    "rabbit": _rabbit(),
    "boar": quad_species_heavy.boar(),
    "wolf": quad_species_canids.wolf(),
    "fox": quad_species_canids.fox(),
    "bear": quad_species_heavy.bear(),
    "cougar": quad_species_heavy.cougar(),
}
