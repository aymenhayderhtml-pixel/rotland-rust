"""Rowing boat clip (R49-08): the seated player rowing.

Clips:
- boat_row (2.0 s, loop): seated rower, both hands gripping two oar handles.
  The body is placed facing the stern by the game code, so these poses use
  the body's own frame only (arms swing forward = the oar side).

Stroke (new: DECISIONS 2026-11-29 (R49-08 row clip)):
- 0.0 s catch: torso leans forward ~25 deg, arms straight forward at chest
  height, hands together ~0.5 m in front.
- 0.8 s drive end: torso leans back ~15 deg, elbows pulled back past the
  ribs, hands at the lower chest.
- 1.0-1.4 s recovery: hands drop slightly and push forward again.
- 2.0 s = 0.0 s (loop). Small head nod with the stroke.
- Legs bent and braced the same as car_sit_drive (seated, feet on the floor).

Conventions (from poses.py): arm X positive swings forward. Forearm X positive
bends the elbow forward. Spine/chest X negative leans forward, positive leans
back. Hips local Y is world up (-0.45 = seated). Arm Z: R negative and L
positive move the arm out from the body.
"""

# Seated legs, copied from poses_car.py car_sit_drive (thigh/shin/foot).
_LEGS = {
    "thigh_R": (78, 0, 4),
    "shin_R": (-80, 0, 0),
    "foot_R": (2, 0, 0),
    "thigh_L": (78, 0, -4),
    "shin_L": (-80, 0, 0),
    "foot_L": (2, 0, 0),
}
_HIPS = {"rot": (0, 0, 0), "loc": (0, -0.45, 0)}
# boat_motor legs (R50-10): thighs nearly level over the seat, shins down to the floor (feet 0.116 m under the seat point)
_MOTOR_LEGS = {
    "thigh_R": (82.8, 0, 4),
    "shin_R": (-85.1, 0, 0),
    "foot_R": (21.5, 0, 0),
    "thigh_L": (82.8, 0, -4),
    "shin_L": (-85.1, 0, 0),
    "foot_L": (21.5, 0, 0),
}


def _frame(spine, chest, neck, head, arm_r, fore_r, arm_l, fore_l):
    """One keyframe: torso and arms from the arguments, legs and hips fixed."""
    pose = {
        "hips": _HIPS,
        "spine": (spine, 0, 0),
        "chest": (chest, 0, 0),
        "neck": (neck, 0, 0),
        "head": (head, 0, 0),
        "upper_arm_R": arm_r,
        "forearm_R": fore_r,
        "hand_R": (0, 0, 0),
        "upper_arm_L": arm_l,
        "forearm_L": fore_l,
        "hand_L": (0, 0, 0),
    }
    pose.update(_LEGS)
    return pose


def _motor_frame(spine, chest, neck, head, arm_r, fore_r, arm_l, fore_l, hand_r=(0, 0, 0), hand_l=(0, 0, 0)):
    """boat_motor keyframe: (x, y, z) tuples for the torso and head (R50-09).

    Y is the twist: negative turns the chest to the right, towards the tiller.
    The head turns back the other way to look ahead.
    """
    pose = {
        "hips": _HIPS,
        "spine": spine,
        "chest": chest,
        "neck": neck,
        "head": head,
        "upper_arm_R": arm_r,
        "forearm_R": fore_r,
        "hand_R": hand_r,
        "upper_arm_L": arm_l,
        "forearm_L": fore_l,
        "hand_L": hand_l,
    }
    pose.update(_MOTOR_LEGS)
    return pose


CLIPS = {
    "boat_row": {
        "length": 2.0,
        "loop": True,
        "frames": {
            # catch: lean forward, arms straight out in front
            0.0: _frame(
                spine=-18, chest=-7, neck=-6, head=-2,
                arm_r=(84, 0, -8), fore_r=(12, 0, 0),
                arm_l=(84, 0, 8), fore_l=(12, 0, 0),
            ),
            # drive end: lean back, elbows back past the ribs
            0.8: _frame(
                spine=10, chest=5, neck=3, head=2,
                arm_r=(-30, 0, -14), fore_r=(78, 0, -6),
                arm_l=(-30, 0, 14), fore_l=(78, 0, 6),
            ),
            # recovery start: hands drop a little
            1.0: _frame(
                spine=6, chest=2, neck=1, head=0,
                arm_r=(-15, 0, -12), fore_r=(70, 0, -5),
                arm_l=(-15, 0, 12), fore_l=(70, 0, 5),
            ),
            # recovery: hands push forward toward the catch
            1.4: _frame(
                spine=-12, chest=-6, neck=-4, head=-2,
                arm_r=(40, 0, -10), fore_r=(30, 0, -6),
                arm_l=(40, 0, 10), fore_l=(30, 0, 6),
            ),
            # back to the catch (same as 0.0 for a seamless loop)
            2.0: _frame(
                spine=-18, chest=-7, neck=-6, head=-2,
                arm_r=(84, 0, -8), fore_r=(12, 0, 0),
                arm_l=(84, 0, 8), fore_l=(12, 0, 0),
            ),
        },
    },
    # boat_motor (R50-09, redone R50-10): seated driver facing the bow, right hand on the tiller grip behind.
    # Found by a Blender pose search on the real rig (Worker notes): the torso leans forward 15 deg, the right
    # upper arm swings back 60 deg (the natural limit), elbow bent 30 deg, wrist bent 15 deg, no twist to speak of.
    # The palm ends about 3 cm from the grip. The head looks ahead (neck and head yaw cancel).
    "boat_motor": {
        "length": 2.0,
        "loop": True,
        "frames": {
            0.0: _motor_frame(
                spine=(-20.9, 0, 0), chest=(6, -3.8, 0),
                neck=(0, 9.9, 0), head=(-4, -8.8, 0),
                arm_r=(-60, -2.9, 2.3), fore_r=(30, 0, 0), hand_r=(-15, 0, 0),
                arm_l=(8.2, 39.6, 17.4), fore_l=(73.6, 0, 0), hand_l=(-24.4, 0, 26.9),
            ),
            # the head looks a little to the side; the arms and torso stay put
            1.0: _motor_frame(
                spine=(-20.9, 0, 0), chest=(6, -3.8, 0),
                neck=(0, 6, 0), head=(-4, -6, 0),
                arm_r=(-60, -2.9, 2.3), fore_r=(30, 0, 0), hand_r=(-15, 0, 0),
                arm_l=(8.2, 39.6, 17.4), fore_l=(73.6, 0, 0), hand_l=(-24.4, 0, 26.9),
            ),
            2.0: _motor_frame(
                spine=(-20.9, 0, 0), chest=(6, -3.8, 0),
                neck=(0, 9.9, 0), head=(-4, -8.8, 0),
                arm_r=(-60, -2.9, 2.3), fore_r=(30, 0, 0), hand_r=(-15, 0, 0),
                arm_l=(8.2, 39.6, 17.4), fore_l=(73.6, 0, 0), hand_l=(-24.4, 0, 26.9),
            ),
        },
    },
}
