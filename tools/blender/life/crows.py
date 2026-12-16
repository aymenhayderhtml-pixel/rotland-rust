"""R41-04 crow models (crow_perched, crow_peck, crow_fly_f0..f3) in category 'animals'."""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))

import common  # noqa: E402

sys.path.insert(0, os.path.join(HERE, "..", "animals"))
import bird_build  # noqa: E402

CROW_BUDGET = 2000  # R-ANIMALS-B: was 400; smoother body and feathers


def _crow_body(pitch_rad, loc=(0.0, 0.0, 0.0), legs=True):
    """Lofted crow (ANIMALS-2, animals/bird_build.py): body, folded wings, tail fan, beak; legs stand at z=0."""
    body, leg_bms = bird_build.body(bird_build.CROW, legs=legs)
    out = []
    for bm in body:
        common.transform(bm, rot=(pitch_rad, 0.0, 0.0), loc=loc)
        out.append(bm)
    return out + leg_bms


def _build_perched(model):
    for bm in _crow_body(pitch_rad=math.radians(24.0), loc=(0.0, 0.0, 0.155), legs=True):
        model.add(bm)


def _build_peck(model):
    # Pitched forward/down so beak reaches near ground (z ~ 0.02)
    for bm in _crow_body(pitch_rad=math.radians(-42.0), loc=(0.0, 0.02, 0.145), legs=True):
        model.add(bm)


def _build_fly_frame(wing_deg):
    """Flying crow with 0.90 m wingspan, pivot at body centre (0, 0, 0)."""
    def build(model):
        for bm in _crow_body(pitch_rad=0.0, loc=(0.0, 0.0, 0.0), legs=False):
            model.add(bm)
        # Tucked legs
        for sx in (-1.0, 1.0):
            leg = common.make_box((0.012, 0.065, 0.012), loc=(sx * 0.026, -0.08, -0.055), color="pants_dark")
            model.add(leg)
        # Left & right wings (0.45 m each -> 0.90 m span)
        ang = math.radians(wing_deg)
        for sx in (-1.0, 1.0):
            inner = common.make_box((0.23, 0.14, 0.016), color="glass_dark")
            common.transform(inner, loc=(sx * 0.14, 0.02, 0.0))
            common.transform(inner, rot=(0.0, -sx * ang, 0.0))
            outer = common.make_box((0.21, 0.10, 0.012), color="gun_black")
            # Outer tip bends slightly further
            tip_x = sx * (0.25 * math.cos(ang) + 0.10 * math.cos(ang * 1.25))
            tip_z = 0.25 * math.sin(ang) + 0.10 * math.sin(ang * 1.25)
            common.transform(outer, rot=(0.0, -sx * ang * 1.25, -sx * 0.12), loc=(tip_x, -0.01, tip_z))
            model.add(inner)
            model.add(outer)
    return build


def build_all():
    """Exports crow_perched, crow_peck, and crow_fly_f0..f3 into animals/."""
    specs = [
        ("crow_perched", _build_perched),
        ("crow_peck", _build_peck),
        ("crow_fly_f0", _build_fly_frame(38.0)),   # wings up
        ("crow_fly_f1", _build_fly_frame(6.0)),    # mid downstroke
        ("crow_fly_f2", _build_fly_frame(-34.0)),  # wings down
        ("crow_fly_f3", _build_fly_frame(-6.0)),   # mid upstroke
    ]
    return [
        (name, common.run_model(name, "animals", CROW_BUDGET, fn, grip=(0.0, 0.0, 0.0)))
        for name, fn in specs
    ]
