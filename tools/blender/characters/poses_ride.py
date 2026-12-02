"""Rider clips for the player seated on a horse (R52-04).

Clips (spec length; the file's keys land on frame = round(t * 24), see build_characters.frame_for_time):
- ride_idle (2.0 s, loop): seated, reins held low in front of the belly, slow breathing sway.
- ride_walk (1.0 s, loop): seated, hips rock side to side +-2 deg (hips Z), one 1.5 cm bounce per loop.
- ride_trot (0.7 s, loop): sitting trot, 2.5 cm up-down, 2 bounces per loop, spine -2 at the top.
- ride_gallop (0.5 s, loop): forward lean, hands low, legs gripping (thigh 82, shin -90).
- ride_mount (1.0 s, no loop): from standing on the horse's LEFT side, right leg swings over the back,
  body sits into the ride_idle pose by the end (last frame = ride_idle frame 0, every bone).
- ride_dismount (1.2 s, no loop): the reverse: seated, right leg swings back over the back,
  stands on the LEFT side with hips at standing height.

Conventions (from poses_car.py header and poses_boat.py):
- Thigh X positive = leg forward. Shin X negative = knee bends back (a seated knee is thigh +75..+90,
  shin -80..-100). A shin X positive value would be a knee bending the wrong way.
- Forearm X positive = elbow forward (flexion). Upper arm X positive = arm forward.
- Spine and chest X negative = lean forward, positive = lean back (poses_boat.py).
- Hips local Y is world up; standing hips at 0, seated hips at -0.45 (same seat as car_sit_drive).
- Arms: the ARM_DOWN_OFFSET (poses_shared) is added by build_characters on top of every clip.
"""

BONES = [
    "spine", "chest", "neck", "head",
    "upper_arm_R", "forearm_R", "hand_R", "upper_arm_L", "forearm_L", "hand_L",
    "thigh_R", "shin_R", "foot_R", "thigh_L", "shin_L", "foot_L",
]

HIPS_SEAT_Y = -0.45  # new: DECISIONS 2026-12-02 (R52-04 seated hips: car_sit_drive seat height, horse saddle)
HIPS_STAND = {"rot": (0, 0, 0), "loc": (0, 0, 0)}

# Every bone of one seated pose (the seat that all ride clips share).
_SEAT_BONES = {
    "spine": (1.5, 0, 0),
    "chest": (1, 0, 0),
    "neck": (0, 0, 0),
    "head": (2, 0, 0),
    "upper_arm_R": (40, 0, 14),
    "forearm_R": (50, 0, 8),
    "hand_R": (0, 0, 0),
    "upper_arm_L": (40, 0, -14),
    "forearm_L": (50, 0, -8),
    "hand_L": (0, 0, 0),
    "thigh_R": (84, 0, 6),
    "shin_R": (-88, 0, 0),
    "foot_R": (4, 0, 0),
    "thigh_L": (84, 0, -6),
    "shin_L": (-88, 0, 0),
    "foot_L": (4, 0, 0),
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
    base = {name: (0, 0, 0) for name in BONES}
    out = {"hips": HIPS_STAND}
    for name in BONES:
        out[name] = bones.get(name, base[name])
    return out


SEAT = _seat()

CLIPS = {
    # -------------------------------------------------------------------------
    # ride_idle: 2.0 s, loop. Upright seat, reins low, breathing sway.
    # -------------------------------------------------------------------------
    "ride_idle": {
        "length": 2.0,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: _seat(spine=(1.5, 0, 0)),
            1.0: _seat(spine=(3.0, 0, 0), chest=(2, 0, 0), head=(3, 0, 0)),
            2.0: _seat(spine=(1.5, 0, 0)),
        },
    },
    # -------------------------------------------------------------------------
    # ride_walk: 1.0 s, loop. Hips rock +-2 deg, one 1.5 cm bounce per loop.
    # -------------------------------------------------------------------------
    "ride_walk": {
        "length": 1.0,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: {**_seat(), "hips": {"rot": (0, 0, 2), "loc": (0, HIPS_SEAT_Y, 0)}},
            0.5: {**_seat(), "hips": {"rot": (0, 0, -2), "loc": (0, HIPS_SEAT_Y + 0.015, 0)}},
            1.0: {**_seat(), "hips": {"rot": (0, 0, 2), "loc": (0, HIPS_SEAT_Y, 0)}},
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
    # ride_gallop: 0.5 s, loop. Forward lean (spine/chest negative), hands low,
    # legs gripping: thigh 82 (in 70..95), shin -90 (in -105..-80).
    # -------------------------------------------------------------------------
    "ride_gallop": {
        "length": 0.5,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: _pose(HIPS_SEAT_Y, spine=(-10, 0, 0), chest=(-8, 0, 0), head=(-6, 0, 0),
                       upper_arm_R=(62, 0, 14), forearm_R=(60, 0, 8),
                       upper_arm_L=(62, 0, -14), forearm_L=(60, 0, -8),
                       thigh_R=(82, 0, 6), shin_R=(-90, 0, 0), thigh_L=(82, 0, -6), shin_L=(-90, 0, 0)),
            0.25: _pose(HIPS_SEAT_Y + 0.02, spine=(-12, 0, 0), chest=(-9, 0, 0), head=(-7, 0, 0),
                        upper_arm_R=(64, 0, 14), forearm_R=(60, 0, 8),
                        upper_arm_L=(64, 0, -14), forearm_L=(60, 0, -8),
                        thigh_R=(80, 0, 6), shin_R=(-92, 0, 0), thigh_L=(80, 0, -6), shin_L=(-92, 0, 0)),
            0.5: _pose(HIPS_SEAT_Y, spine=(-10, 0, 0), chest=(-8, 0, 0), head=(-6, 0, 0),
                       upper_arm_R=(62, 0, 14), forearm_R=(60, 0, 8),
                       upper_arm_L=(62, 0, -14), forearm_L=(60, 0, -8),
                       thigh_R=(82, 0, 6), shin_R=(-90, 0, 0), thigh_L=(82, 0, -6), shin_L=(-90, 0, 0)),
        },
    },
    # -------------------------------------------------------------------------
    # ride_mount: 1.0 s, no loop. Standing on the LEFT side, right hand on the pommel,
    # right leg swings over the back, body sits. Last frame = SEAT (ride_idle frame 0).
    # -------------------------------------------------------------------------
    "ride_mount": {
        "length": 1.0,
        "loop": False,
        "export_fps": 24,
        "frames": {
            0.0: _standing(upper_arm_R=(70, 0, 10), forearm_R=(45, 0, 0)),
            0.35: _pose(-0.2, spine=(-4, 0, 0), upper_arm_R=(60, 0, 12), forearm_R=(50, 0, 6),
                        thigh_R=(40, 0, 6), shin_R=(-45, 0, 0), thigh_L=(30, 0, -6), shin_L=(-40, 0, 0)),
            0.7: _pose(-0.38, spine=(-2, 0, 0), thigh_R=(75, 0, 6), shin_R=(-80, 0, 0),
                       thigh_L=(70, 0, -6), shin_L=(-80, 0, 0)),
            1.0: SEAT,
        },
    },
    # -------------------------------------------------------------------------
    # ride_dismount: 1.2 s, no loop. The reverse of mount: right leg swings back over the
    # back to stand on the LEFT side. Starts at SEAT, ends standing (hips at 0).
    # -------------------------------------------------------------------------
    "ride_dismount": {
        "length": 1.2,
        "loop": False,
        "export_fps": 24,
        "frames": {
            0.0: SEAT,
            0.4: _pose(-0.3, spine=(-2, 0, 0), thigh_R=(60, 0, 6), shin_R=(-70, 0, 0)),
            0.8: _pose(-0.1, spine=(0, 0, 0), thigh_R=(20, 0, 2), shin_R=(-30, 0, 0),
                       thigh_L=(40, 0, -4), shin_L=(-40, 0, 0)),
            1.2: _standing(),
        },
    },
}
