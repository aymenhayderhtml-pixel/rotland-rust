"""Upper-body clips for the player shooting or swinging from the saddle (R53-04, reworked after review).

Played on the Upper mask over the seated riding clip (ride_idle, ride_walk, ...), so only the
spine, chest, neck, head and both arms matter here. Legs and hips stay on the riding clip (unchanged).

Clips (spec length; keys land on frame = round(t * 24), see build_characters.frame_for_time):
- ride_aim_pistol (1.0 s, loop): a two-handed pistol aim from the saddle. The gun hand sits on the
  body centre line (about 1 cm right of it) at shoulder height, pointing straight forward; the free
  hand meets it in front of the chest. Head slightly down along the sights. A small breath at 0.5 s.
  The angles were solved in Blender (Nelder-Mead on the real rig's hand positions, not guessed),
  targets: gun hand (0.01, shoulder_y + 0.52, shoulder_z - 0.04) m, free hand 2 cm left and 2 cm below
  it. Measured at frame 0: gun hand 0.9 cm from its target, free hand 1.5 cm, hands 3.3 cm apart.
  Hands sit at chest-top, under the shoulder joint, so they do not cover the face.
- ride_swing_1h (0.6 s, one shot): a one-handed saddle chop with the weapon hand. Wind-up at 0.2 s: the
  hand raised above head height and behind the shoulder, torso twisted back. Impact at 0.3 s nominal
  (frame 7 of 24 = 0.292 s exported): the arm nearly straight, sweeping down and forward past the horse's
  right side, torso twisted and leaning into it. Follow-through at 0.4 s: low, behind the knee. Recover to
  rest at 0.6 s. The free (left) hand stays on the reins the whole time.

Degrees (signed): upper arm X positive = arm swings forward (X 90 horizontal forward, X -90 horizontal
back, X 180 straight up), forearm X positive = elbow bends forward, spine/chest X negative = lean forward,
Y = torso twist (negative = turn to the rider's right, as in poses_aim). Upper arm Z negative = right arm
out to the side. Arm Z values are relative to ARM_DOWN_OFFSET (poses_shared), which build_characters
adds to every clip.
"""

BONES = [
    "spine", "chest", "neck", "head",
    "upper_arm_R", "forearm_R", "hand_R", "upper_arm_L", "forearm_L", "hand_L",
]

# The free (left) arm holds the reins in the riding pose (same values as poses_ride._SEAT_BONES).
_REINS_L = {"upper_arm_L": (0, 0, -20), "forearm_L": (60, 0, 0), "hand_L": (0, 0, 0)}

CLIPS = {
    # -------------------------------------------------------------------------
    # ride_aim_pistol: 1.0 s, loop. Two-handed aim, solved in Blender (see the module header).
    # Gun arm: upper (116, -11, -76), forearm 13. Free arm: upper (49, 0, -31), forearm 64 (reaches across
    # to meet the gun hand). Head turned right and tipped to sight along the arm (poses_aim rifle head).
    # -------------------------------------------------------------------------
    "ride_aim_pistol": {
        "length": 1.0,
        "loop": True,
        "export_fps": 24,
        "frames": {
            0.0: {
                "spine": (0, -8, 0), "chest": (-2, -10, 0), "neck": (-2, 8, 0), "head": (-7, 10, 0),
                "upper_arm_R": (115.8, -11.0, -75.6), "forearm_R": (13.3, 0, 0), "hand_R": (0, 0, 0),
                "upper_arm_L": (49.1, -0.4, -30.5), "forearm_L": (64.0, 0, 0), "hand_L": (0, 0, 0),
            },
            0.5: {  # breathing: chest lifts and the gun rises about 1 cm
                "spine": (0, -8, 0), "chest": (-3, -10, 0), "neck": (-2, 8, 0), "head": (-7.5, 10, 0),
                "upper_arm_R": (116.1, -9.6, -74.4), "forearm_R": (13.5, 0, 0), "hand_R": (0, 0, 0),
                "upper_arm_L": (50.9, 0.7, -30.8), "forearm_L": (64.6, 0, 0), "hand_L": (0, 0, 0),
            },
            1.0: {
                "spine": (0, -8, 0), "chest": (-2, -10, 0), "neck": (-2, 8, 0), "head": (-7, 10, 0),
                "upper_arm_R": (115.8, -11.0, -75.6), "forearm_R": (13.3, 0, 0), "hand_R": (0, 0, 0),
                "upper_arm_L": (49.1, -0.4, -30.5), "forearm_L": (64.0, 0, 0), "hand_L": (0, 0, 0),
            },
        },
    },
    # -------------------------------------------------------------------------
    # ride_swing_1h: 0.6 s, one shot. Saddle chop with the weapon hand.
    # Wind-up 0.2 s: arm up above the head and behind the shoulder (upper -155, elbow 40), torso twisted back.
    # Impact 0.3 s (frame 7): arm nearly straight (elbow 5), down and forward past the right side (upper 75,
    # Z -18), torso twisted and leaning in (spine -10, chest -12, twist +25/+30).
    # Follow-through 0.4 s: low, back behind the knee (upper -25, Z -15). Rest at 0.6 s.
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
            0.2: {  # wind-up: hand above head, behind the shoulder, torso twisted back
                "spine": (-4, -20, 0), "chest": (-4, -25, 0), "neck": (0, -10, 0), "head": (-6, -8, 0),
                "upper_arm_R": (-155, 0, 0), "forearm_R": (40, 0, 0), "hand_R": (0, 0, 0),
                **_REINS_L,
            },
            0.3: {  # impact (nominal 0.3 s, exported at frame 7 = 0.292 s): arm nearly straight, leaning in
                "spine": (-10, 25, 0), "chest": (-12, 30, 0), "neck": (0, 12, 0), "head": (-6, 15, 0),
                "upper_arm_R": (75, 0, -18), "forearm_R": (5, 0, 0), "hand_R": (0, 0, 0),
                **_REINS_L,
            },
            0.4: {  # follow-through: low, back behind the knee
                "spine": (-6, 18, 0), "chest": (-8, 20, 0), "neck": (0, 8, 0), "head": (-4, 8, 0),
                "upper_arm_R": (-25, 0, -15), "forearm_R": (10, 0, 0), "hand_R": (0, 0, 0),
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
