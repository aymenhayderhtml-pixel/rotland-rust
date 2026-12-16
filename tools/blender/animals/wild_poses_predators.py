"""Clips for the wolf, fox, bear and cougar (V12-01 predators). Same conventions as wild_poses.py:
in place, no root motion, angles in degrees in each bone's own axes, loops keyed at FPS.

CLIPS[style] = {clip: (length s, loop, phase function or None, key list or None)}, same shape as wild_poses.CLIPS.
Each species gets the same clip names (idle, walk, run, alert, die; the bear also grazes).
"""
import math

from wild_poses import TAU, _breathe, _bound, _diagonal_walk, _die_keys, _leg, _legs_limp, _merge, _rot


def _alert_keys(neck, head, ear):
    up = {"neck": _rot(neck), "head": _rot(head), "ear_L": _rot(-ear), "ear_R": _rot(-ear)}
    return [(0.00, {}), (0.30, up), (1.10, up), (1.50, {})]


def _species_clips(walk, run, die_drop, tail=10.0, walk_len=1.0, run_len=0.6, graze=False):
    """walk = (upper swing, knee flex), run = (upper swing, knee flex, body lift)."""
    def idle(p):
        th = TAU * p
        return _merge(_breathe(th, 1.0),
                      {"head": _rot(2.0 * math.sin(th + 1.0)), "tail_1": _rot(0.0, 0.0, tail * math.sin(2 * th)),
                       "tail_2": _rot(0.0, 0.0, tail * 1.2 * math.sin(2 * th + 0.5))})

    def walk_fn(p):
        return _diagonal_walk(p, upper_amp=walk[0], flex_amp=walk[1])

    def run_fn(p):
        return _bound(p, upper_amp=run[0], flex_amp=run[1], lift=run[2])

    clips = {
        "idle": (2.0, True, idle, None),
        "walk": (walk_len, True, walk_fn, None),
        "run": (run_len, True, run_fn, None),
        "alert": (1.5, False, None, _alert_keys(neck=20.0, head=28.0, ear=10.0)),
        "die": (1.2, False, None, _die_keys(hips_drop=die_drop, hips_turn=88.0, legs_pose=_legs_limp)),
    }
    if graze:
        def graze_fn(p):
            th = TAU * p
            return _merge(
                {"neck": _rot(-100.0 + 3.0 * math.sin(2 * th)), "head": _rot(55.0 + 4.0 * math.sin(2 * th + 0.4)),
                 "jaw": _rot(-6.0 * max(0.0, math.sin(4 * th))), "chest": _rot(-4.0)},
                _leg("FL", 6.0), _leg("FR", 6.0),
            )
        clips["graze"] = (3.0, True, graze_fn, None)
    return clips


WOLF = _species_clips(walk=(22.0, 28.0), run=(40.0, 56.0, 0.03), die_drop=-0.60, tail=12.0)
FOX = _species_clips(walk=(20.0, 26.0), run=(42.0, 60.0, 0.03), die_drop=-0.30, tail=14.0,
                     walk_len=0.9, run_len=0.45)
BEAR = _species_clips(walk=(14.0, 14.0), run=(26.0, 34.0, 0.02), die_drop=-0.62, tail=4.0,
                      walk_len=1.2, run_len=0.7, graze=True)
COUGAR = _species_clips(walk=(20.0, 24.0), run=(40.0, 50.0, 0.03), die_drop=-0.60, tail=18.0,
                        walk_len=0.9, run_len=0.5)

CLIPS = {"wolf": WOLF, "fox": FOX, "bear": BEAR, "cougar": COUGAR}
