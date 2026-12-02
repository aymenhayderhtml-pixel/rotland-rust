"""Rider clips for the player sitting ASTRIDE a horse (R52-04).

Clips (spec length; keys land on frame = round(t * 24), see build_characters.frame_for_time):
- ride_idle (2.0 s, loop): seated astride, reins held low and close, slow breathing sway.
- ride_walk (1.0 s, loop): seated, hips rock side to side +-2 deg, one 1.5 cm bob per loop.
- ride_trot (0.7 s, loop): sitting trot, 2.5 cm up-down, 2 bounces per loop, spine -2 at the top.
- ride_gallop (0.5 s, loop): forward lean from the hips, seat slightly raised, legs gripping.
- ride_mount (1.0 s, no loop): standing on the horse's LEFT side, left foot in the stirrup, right leg
  swings over the back, body sits into the ride_idle pose (last frame = ride_idle frame 0, every bone).
- ride_dismount (1.2 s, no loop): the reverse: right leg swings back over the back, ends standing on the
  LEFT side with hips at standing height.

Astride geometry (checked by forward kinematics, see tests/all/ride_clip_tests.rs):
- Thighs point 50 deg forward from vertical (thigh X 50) and spread outward (right thigh Z -60, left +60).
  Knees end about 0.31 m from the pelvis centre: outside the horse barrel (half-width 0.25 m, measured
  from assets/models/animals/horse_bay.glb at knee height) plus 0.05 m.
- Shins go down and slightly back (shin X -90), so the heel sits under the hip. Feet are outside the barrel.
- Reins: upper arms hang (X 0) with the elbow bent forward (forearm X 60), hands close together in front of
  and just above the saddle. Elbows are beside the body, not stretched forward.

Conventions (poses_car.py header, poses_boat.py): thigh X positive = leg forward, shin X negative = knee bends
back, forearm X positive = elbow forward, spine X negative = lean forward. Thigh Z negative = right leg outward
(left leg mirrored). Hips local Y is world up; standing hips at 0, seated hips at -0.45.
Arms: the ARM_DOWN_OFFSET (poses_shared) is added by build_characters on top of every clip.
"""

BONES = [
    "spine", "chest", "neck", "head",
    "upper_arm_R", "forearm_R", "hand_R", "upper_arm_L", "forearm_L", "hand_L",
    "thigh_R", "shin_R", "foot_R", "thigh_L", "shin_L", "foot_L",
]

HIPS_SEAT_Y = -0.45  # new: DECISIONS 2026-12-02 (R52-04 seated hips: car_sit_drive seat height, horse saddle)
HIPS_STAND = {"rot": (0, 0, 0), "loc": (0, 0, 0)}

# Every bone of the seated astride pose (shared by all ride clips).
_SEAT_BONES = {
    "spine": (1.5, 0, 0),
    "chest": (1, 0, 0),
    "neck": (0, 0, 0),
    "head": (2, 0, 0),
    "upper_arm_R": (0, 0, 20),
    "forearm_R": (60, 0, 0),
    "hand_R": (0, 0, 0),
    "upper_arm_L": (0, 0, -20),
    "forearm_L": (60, 0, 0),
    "hand_L": (0, 0, 0),
    "thigh_R": (34.8, 0, -28.0),
    "shin_R": (-75.1, 0, 40.0),
    "foot_R": (0, 0, 0),
    "thigh_L": (34.8, 0, 28.0),
    "shin_L": (-75.1, 0, -40.0),
    "foot_L": (0, 0, 0),
}


def _pose(hips_y, **bones):
    """A full pose: hips at height hips_y (local Y), every bone listed (unlisted ones take the seat)."""
    out = {"hips": {"rot": (0, 0, 0), "loc": (0, hips_y, 0)}}
    for name in BONES:
        out[name] = bones.get(name, _SEAT_BONES[name])
    return out


def _seat(**bones):
    return _pose(HIPS_SEAT_Y, **bones)


def _standing(**bones):
    out = {"hips": HIPS_STAND}
    for name in BONES:
        out[name] = bones.get(name, (0, 0, 0))
    return out


SEAT = _seat()

CLIPS = {
    # -------------------------------------------------------------------------
    # ride_idle: 2.0 s, loop. Seated astride, reins low and close, breathing sway.
    # -------------------------------------------------------------------------
    "ride_idle": {
        "length": 2.0,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: SEAT,
            1.0: _seat(spine=(3.0, 0, 0), chest=(2, 0, 0), head=(3, 0, 0)),
            2.0: SEAT,
        },
    },
    # -------------------------------------------------------------------------
    # ride_walk: 1.0 s, loop. Hips rock +-2 deg, one 1.5 cm bob per loop.
    # -------------------------------------------------------------------------
    "ride_walk": {
        "length": 1.0,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: {**SEAT, "hips": {"rot": (0, 0, 2), "loc": (0, HIPS_SEAT_Y, 0)}},
            0.5: {**SEAT, "hips": {"rot": (0, 0, -2), "loc": (0, HIPS_SEAT_Y + 0.015, 0)}},
            1.0: {**SEAT, "hips": {"rot": (0, 0, 2), "loc": (0, HIPS_SEAT_Y, 0)}},
        },
    },
    # -------------------------------------------------------------------------
    # ride_trot: 0.7 s, loop. Sitting trot: 2 bounces of 2.5 cm, spine -2 at each top.
    # -------------------------------------------------------------------------
    "ride_trot": {
        "length": 0.7,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: _pose(HIPS_SEAT_Y, spine=(0, 0, 0)),
            0.175: _pose(HIPS_SEAT_Y + 0.025, spine=(-2, 0, 0)),
            0.35: _pose(HIPS_SEAT_Y, spine=(0, 0, 0)),
            0.525: _pose(HIPS_SEAT_Y + 0.025, spine=(-2, 0, 0)),
            0.7: _pose(HIPS_SEAT_Y, spine=(0, 0, 0)),
        },
    },
    # -------------------------------------------------------------------------
    # ride_gallop: 0.5 s, loop. Lean forward from the hips (spine -12, chest -8), seat raised 3 cm,
    # hands low and close, knees gripping (same astride legs).
    # -------------------------------------------------------------------------
    "ride_gallop": {
        "length": 0.5,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: _pose(HIPS_SEAT_Y + 0.03, spine=(-12, 0, 0), chest=(-8, 0, 0), head=(-6, 0, 0),
                       upper_arm_R=(5, 0, 20), forearm_R=(70, 0, 0), upper_arm_L=(5, 0, -20), forearm_L=(70, 0, 0)),
            0.25: _pose(HIPS_SEAT_Y + 0.045, spine=(-14, 0, 0), chest=(-9, 0, 0), head=(-7, 0, 0),
                        upper_arm_R=(7, 0, 20), forearm_R=(70, 0, 0), upper_arm_L=(7, 0, -20), forearm_L=(70, 0, 0)),
            0.5: _pose(HIPS_SEAT_Y + 0.03, spine=(-12, 0, 0), chest=(-8, 0, 0), head=(-6, 0, 0),
                       upper_arm_R=(5, 0, 20), forearm_R=(70, 0, 0), upper_arm_L=(5, 0, -20), forearm_L=(70, 0, 0)),
        },
    },
    # -------------------------------------------------------------------------
    # ride_mount: 1.0 s, no loop. Standing on the LEFT side, left foot into the stirrup, right leg
    # swings over the back, body sits. Last frame = SEAT (ride_idle frame 0).
    # -------------------------------------------------------------------------
    "ride_mount": {
        "length": 1.0,
        "loop": False,
        "export_fps": 24,
        "frames": {
            0.0: _standing(upper_arm_R=(60, 0, 20), forearm_R=(30, 0, 0)),
            0.35: _pose(-0.15, spine=(-4, 0, 0), upper_arm_R=(60, 0, 20), forearm_R=(30, 0, 0),
                        thigh_R=(0, 0, -50), shin_R=(-50, 0, 0)),
            0.5: _pose(-0.2, spine=(-3, 0, 0), thigh_R=(80, 0, -40), shin_R=(-70, 0, 0)),
            0.7: _pose(-0.35, spine=(-2, 0, 0), thigh_R=(95, 0, -20), shin_R=(-70, 0, 0)),
            0.85: _pose(-0.3, spine=(-2, 0, 0), thigh_R=(50, 0, -60), shin_R=(-80, 0, 0)),
            1.0: SEAT,
        },
    },
    # -------------------------------------------------------------------------
    # ride_dismount: 1.2 s, no loop. The reverse of mount: the right leg swings back over the back
    # to stand on the LEFT side. Starts at SEAT, ends standing (hips at 0).
    # -------------------------------------------------------------------------
    "ride_dismount": {
        "length": 1.2,
        "loop": False,
        "export_fps": 24,
        "frames": {
            0.0: SEAT,
            0.2: _pose(-0.3, spine=(-2, 0, 0), thigh_R=(50, 0, -60), shin_R=(-80, 0, 0)),
            0.4: _pose(-0.35, spine=(-2, 0, 0), thigh_R=(95, 0, -20), shin_R=(-70, 0, 0)),
            0.6:_pose(-0.2, spine=(-3, 0, 0), thigh_R=(80, 0, -40), shin_R=(-70, 0, 0)),
            0.8: _pose(-0.15, spine=(0, 0, 0), thigh_R=(0, 0, -50), shin_R=(-50, 0, 0)),
            1.2: _standing(),
        },
    },
}


def _mirror_left_leg(clip):
    """Mount and dismount: the left leg copies the right leg with the outward sign flipped (Z negated)."""
    for pose in clip["frames"].values():
        r_thigh, r_shin = pose["thigh_R"], pose["shin_R"]
        pose["thigh_L"] = (r_thigh[0], r_thigh[1], -r_thigh[2])
        pose["shin_L"] = (r_shin[0], r_shin[1], -r_shin[2])


_mirror_left_leg(CLIPS["ride_mount"])
_mirror_left_leg(CLIPS["ride_dismount"])
