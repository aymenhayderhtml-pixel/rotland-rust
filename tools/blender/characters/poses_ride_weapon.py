"""Upper-body clips for the player shooting or swinging from the saddle (R53-04).

Played on the Upper mask over the seated riding clip (ride_idle, ride_walk, ...), so only the
spine, chest, neck, head and both arms matter here. Legs, hips and the reins' seat stay on the riding clip.

Clips (spec length; keys land on frame = round(t * 24), see build_characters.frame_for_time):
- ride_aim_pistol (1.0 s, loop): right arm raised forward to a one-hand pistol aim, left arm forward-low
  as a steady support, a small breathing sway at 0.5 s.
- ride_swing_1h (0.6 s, one shot): one-handed right-arm swing. Windup 0.0-0.2 s (arm back), strike
  0.2-0.4 s (forward), impact at 0.3 s nominal (frame 7 of 24 = 0.292 s exported), recover 0.4-0.6 s to rest.
  Left arm keeps holding the reins the whole time.

Degrees (signed, same conventions as poses_car.py): upper arm X positive = arm swings forward,
forearm X positive = elbow bends forward, spine/chest X negative = lean forward, Y = torso twist.
Arm Z values are relative to ARM_DOWN_OFFSET (poses_shared), which build_characters adds to every clip.
"""

BONES = [
    "spine", "chest", "neck", "head",
    "upper_arm_R", "forearm_R", "hand_R", "upper_arm_L", "forearm_L", "hand_L",
]

# The left arm holds the reins in the riding pose (same values as poses_ride._SEAT_BONES).
_REINS_L = {"upper_arm_L": (0, 0, -20), "forearm_L": (60, 0, 0), "hand_L": (0, 0, 0)}

CLIPS = {
    # -------------------------------------------------------------------------
    # ride_aim_pistol: 1.0 s, loop. Right upper arm forward 60 deg, elbow 20 deg bent, hand
    # cancels the bend so the wrist reads level. Left arm forward-low (upper 45, elbow 45) as support.
    # Breathing: at 0.5 s the chest lifts 1 deg and the right arm rises 1 deg.
    # -------------------------------------------------------------------------
    "ride_aim_pistol": {
        "length": 1.0,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: {
                "spine": (1, -3, 0), "chest": (-1, -4, 0), "neck": (0, 3, 0), "head": (0, 3, 0),
                "upper_arm_R": (60, 0, 0), "forearm_R": (20, 0, 0), "hand_R": (10, 0, 0),
                "upper_arm_L": (45, 0, -25), "forearm_L": (45, 0, 0), "hand_L": (0, 0, 0),
            },
            0.5: {
                "spine": (1, -3, 0), "chest": (-2, -4, 0), "neck": (0, 3, 0), "head": (0, 3, 0),
                "upper_arm_R": (61, 0, 0), "forearm_R": (20, 0, 0), "hand_R": (9, 0, 0),
                "upper_arm_L": (45, 0, -25), "forearm_L": (45, 0, 0), "hand_L": (0, 0, 0),
            },
            1.0: {
                "spine": (1, -3, 0), "chest": (-1, -4, 0), "neck": (0, 3, 0), "head": (0, 3, 0),
                "upper_arm_R": (60, 0, 0), "forearm_R": (20, 0, 0), "hand_R": (10, 0, 0),
                "upper_arm_L": (45, 0, -25), "forearm_L": (45, 0, 0), "hand_L": (0, 0, 0),
            },
        },
    },
    # -------------------------------------------------------------------------
    # ride_swing_1h: 0.6 s, one shot. Right arm: back 50 (windup), forward 40 (strike), rest.
    # Torso twists back on the windup and into the swing at impact.
    # -------------------------------------------------------------------------
    "ride_swing_1h": {
        "length": 0.6,
        "loop": False,
        "export_fps": 24,
        "frames": {
            0.0: {
                "spine": (0, 0, 0), "chest": (0, 0, 0), "neck": (0, 0, 0), "head": (0, 0, 0),
                "upper_arm_R": (0, 0, 0), "forearm_R": (0, 0, 0), "hand_R": (0, 0, 0),
                **_REINS_L,
            },
            0.2: {  # windup: arm back 50 deg, elbow bent so the weapon sits behind the shoulder
                "spine": (0, -6, 0), "chest": (0, -6, 0), "neck": (0, -2, 0), "head": (0, -4, 0),
                "upper_arm_R": (-50, 0, 0), "forearm_R": (60, 0, 0), "hand_R": (0, 0, 0),
                **_REINS_L,
            },
            0.3: {  # impact (nominal 0.3 s; exported at frame 7 = 0.292 s): arm nearly through
                "spine": (0, 6, 0), "chest": (0, 8, 0), "neck": (0, 2, 0), "head": (0, 4, 0),
                "upper_arm_R": (15, 0, 0), "forearm_R": (20, 0, 0), "hand_R": (0, 0, 0),
                **_REINS_L,
            },
            0.4: {  # strike end: arm forward 40 deg, follow-through
                "spine": (0, 6, 0), "chest": (0, 6, 0), "neck": (0, 2, 0), "head": (0, 2, 0),
                "upper_arm_R": (40, 0, 0), "forearm_R": (10, 0, 0), "hand_R": (0, 0, 0),
                **_REINS_L,
            },
            0.6: {  # recover to rest
                "spine": (0, 0, 0), "chest": (0, 0, 0), "neck": (0, 0, 0), "head": (0, 0, 0),
                "upper_arm_R": (0, 0, 0), "forearm_R": (0, 0, 0), "hand_R": (0, 0, 0),
                **_REINS_L,
            },
        },
    },
}
