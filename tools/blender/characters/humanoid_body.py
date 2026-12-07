"""Stylized heroic low-poly humanoid body for Rotland.

Every vertex belongs rigidly to one of the 22 bones in docs/RIG_CONTRACT.md.
Deltoid shoulder caps live on upper_arm_L/R so they rotate cleanly with the arms
(eliminating floating shoulder pads), and all accessories (watch, knee straps,
holster, cargo pocket, boots, beard, hair) sit mathematically flush to the body.

Facing +Y in Blender (-Z in Godot), right is +X, up is +Z, feet on z = 0.
"""
import math

from mathutils import Vector

import zombie_details


def _lerp(a, b, t):
    return a + (b - a) * t


def _box_span(mb, p0, p1, color, bone, rot=None):
    """Axis-aligned box between two corners, sorting each axis so it never winds inside-out."""
    p0, p1 = Vector(p0), Vector(p1)
    lo = (min(p0.x, p1.x), min(p0.y, p1.y), min(p0.z, p1.z))
    hi = (max(p0.x, p1.x), max(p0.y, p1.y), max(p0.z, p1.z))
    mb.add_box(lo, hi, color, bone, rot=rot)


def build_body(mb, look, hunched, arm_points):
    """Adds the complete stylized humanoid body to MeshBuilder `mb`."""
    hips_z = 0.90 if not hunched else 0.88
    lm = {
        "hips_z": hips_z,
        "spine_z": hips_z + 0.14,
        "chest_z": hips_z + 0.32,
        "neck_z": hips_z + 0.56,
        "head_z": hips_z + 0.64,
        "head_top": 1.80 if not hunched else 1.77,
        "hy": 0.0 if not hunched else 0.02,
        "sy": 0.0 if not hunched else 0.05,
        "cy": 0.0 if not hunched else 0.10,
        "ny": 0.0 if not hunched else 0.14,
        "fy": 0.0 if not hunched else 0.17,
    }
    _feet(mb, look)
    _legs(mb, look, lm)
    _torso(mb, look, lm)
    _head(mb, look, lm, look.get("zombie", False))
    _arms(mb, look, lm, hunched, arm_points)
    if look.get("zombie"):
        zombie_details.add(mb, look, lm, arm_points)


def _feet(mb, look):
    """Chunky rugged survival boots: thick lugged soles, stitched panels, laces and eyelets."""
    shoes = look["shoes"]
    for sign, foot, toe in ((1, "foot_R", "toe_R"), (-1, "foot_L", "toe_L")):
        x = sign * 0.10
        # Thick rubber sole with a raised welt, separate heel block and tread lugs.
        mb.add_loft(
            [
                ((x, -0.060, 0.011), 0.045, 0.011),
                ((x, -0.020, 0.012), 0.049, 0.012),
                ((x, 0.060, 0.012), 0.050, 0.012),
                ((x, 0.130, 0.011), 0.048, 0.011),
                ((x, 0.188, 0.010), 0.034, 0.010),
            ],
            "tire_black",
            foot,
            segs=14,
            axis=(0, 1, 0),
        )
        mb.add_box((x - 0.048, -0.062, 0.0), (x + 0.048, 0.058, 0.014), "tire_black", foot)
        mb.add_box((x - 0.047, 0.056, 0.0), (x + 0.047, 0.186, 0.012), "tire_black", toe)
        for ty in (-0.048, -0.012, 0.024, 0.060, 0.096, 0.132, 0.166):
            mb.add_box((x - 0.044, ty - 0.009, 0.0), (x + 0.044, ty + 0.009, 0.006), "gun_black", foot)
        # Main leather boot upper: heel counter, ankle, instep and ball.
        mb.add_loft(
            [
                ((x, -0.056, 0.036), 0.043, 0.028),
                ((x, -0.050, 0.062), 0.047, 0.041),
                ((x, -0.020, 0.066), 0.050, 0.048),
                ((x, 0.028, 0.064), 0.051, 0.046),
                ((x, 0.070, 0.057), 0.050, 0.038),
                ((x, 0.104, 0.048), 0.048, 0.030),
            ],
            shoes,
            foot,
            segs=14,
            axis=(0, 1, 0),
        )
        # Padded ankle collar wrapping cleanly into the lower shin, plus a cuff strap.
        mb.add_loft(
            [
                ((x, -0.008, 0.058), 0.051, 0.055),
                ((x, -0.006, 0.086), 0.052, 0.055),
                ((x, -0.004, 0.118), 0.051, 0.052),
            ],
            shoes,
            foot,
            segs=14,
            axis=(0, 0, 1),
        )
        mb.add_loft(
            [((x, -0.006, 0.092), 0.054, 0.057), ((x, -0.004, 0.106), 0.054, 0.056)],
            "leather",
            foot,
            segs=14,
            axis=(0, 0, 1),
        )
        mb.add_box((x - 0.016, 0.044, 0.098), (x + 0.016, 0.062, 0.112), "brass", foot)
        # Reinforced toe cap (ball to toe tip) with a stitched seam.
        mb.add_loft(
            [
                ((x, 0.098, 0.046), 0.049, 0.031),
                ((x, 0.130, 0.042), 0.047, 0.028),
                ((x, 0.160, 0.036), 0.044, 0.022),
                ((x, 0.188, 0.030), 0.031, 0.014),
            ],
            shoes,
            toe,
            segs=14,
            axis=(0, 1, 0),
        )
        # Padded tongue under the laces.
        mb.add_loft(
            [
                ((x, 0.018, 0.086), 0.030, 0.010),
                ((x, 0.060, 0.078), 0.028, 0.009),
                ((x, 0.094, 0.068), 0.024, 0.008),
            ],
            "leather",
            foot,
            segs=6,
            axis=(0, 1, 0),
        )
        # Criss-cross laces with metal eyelets on both sides.
        for i, (ly, lz) in enumerate(((0.024, 0.106), (0.046, 0.100), (0.066, 0.093),
                                     (0.084, 0.085), (0.100, 0.077))):
            for tilt in (0.55, -0.55):
                mb.add_box((x - 0.030, ly - 0.004, lz), (x + 0.030, ly + 0.004, lz + 0.006),
                           "rock_light", foot, rot=(0.0, 0.0, tilt))
            for ex in (-1, 1):
                mb.add_box((x + ex * 0.028 - 0.005, ly - 0.005, lz - 0.002),
                           (x + ex * 0.028 + 0.005, ly + 0.005, lz + 0.007), "chrome", foot)


def _legs(mb, look, lm):
    """Athletic stylized legs: extra joint loops, cloth folds, cargo pocket, knee pads, holster."""
    pants, blood = look["pants"], look.get("blood")
    hz = lm["hips_z"]
    for sign, side in ((1, "R"), (-1, "L")):
        x = sign * 0.10
        # Thigh: hip crease -> quad -> above knee -> knee, with loops at both joints.
        mb.add_loft(
            [
                ((x, 0.002, hz + 0.05), 0.079, 0.081),
                ((x, 0.006, hz - 0.02), 0.079, 0.081),
                ((x, 0.006, 0.80), 0.076, 0.078),
                ((x, 0.005, 0.70), 0.071, 0.073),
                ((x, 0.004, 0.60), 0.064, 0.066),
                ((x, 0.003, 0.54), 0.059, 0.061),
                ((x, 0.002, 0.505), 0.056, 0.058),
                ((x, 0.0, 0.48), 0.054, 0.056),
            ],
            pants,
            "thigh_" + side,
            segs=14,
        )
        # Knee joint sphere on the shin so deep bends never crack.
        mb.add_ellipsoid((x, 0.004, 0.50), (0.057, 0.059, 0.051), pants, "shin_" + side, segs=14, rings=5)
        # Calf: knee -> calf belly -> taper -> cuff, with knee/ankle loops.
        mb.add_loft(
            [
                ((x, 0.0, 0.505), 0.055, 0.057),
                ((x, -0.002, 0.46), 0.057, 0.059),
                ((x, -0.006, 0.39), 0.060, 0.065),
                ((x, -0.005, 0.31), 0.055, 0.059),
                ((x, -0.002, 0.24), 0.049, 0.052),
                ((x, 0.0, 0.16), 0.048, 0.050),
                ((x, 0.0, 0.115), 0.048, 0.050),
                ((x, 0.0, 0.075), 0.044, 0.046),
            ],
            pants,
            "shin_" + side,
            segs=14,
        )
        # Crisp pant hem cuff resting over the boot collar.
        mb.add_loft(
            [
                ((x, 0.0, 0.155), 0.052, 0.054),
                ((x, 0.0, 0.135), 0.055, 0.057),
                ((x, 0.0, 0.098), 0.056, 0.058),
            ],
            pants,
            "shin_" + side,
            segs=14,
        )
        # Cloth folds: stacked creases behind the knee and above the cuff.
        for fy, fz, fw in ((-0.052, 0.545, 0.030), (-0.056, 0.515, 0.026), (-0.050, 0.20, 0.028)):
            mb.add_box((x - fw, fy - 0.012, fz), (x + fw, fy + 0.006, fz + 0.010), pants,
                       ("thigh_" if fz > 0.52 else "shin_") + side)
        # Small utility pocket with flap on the outer right calf.
        if sign == 1:
            mb.add_box((x + 0.040, -0.040, 0.30), (x + 0.062, 0.020, 0.38), pants, "shin_R")
            mb.add_box((x + 0.038, -0.042, 0.372), (x + 0.064, 0.022, 0.392), "pants_dark", "shin_R")
        # Snug knee-pad wrap and a faceted front shield (no poking sticks).
        if look.get("knee_pads"):
            mb.add_loft(
                [
                    ((x, 0.0, 0.472), 0.059, 0.061),
                    ((x, 0.0, 0.492), 0.060, 0.062),
                    ((x, 0.0, 0.518), 0.060, 0.062),
                    ((x, 0.0, 0.534), 0.058, 0.060),
                ],
                "gun_black",
                "shin_" + side,
                segs=14,
            )
            for pw, pz, py in ((0.038, 0.462, 0.066), (0.034, 0.492, 0.072), (0.028, 0.520, 0.068)):
                mb.add_box((x - pw, 0.040, pz), (x + pw, py, pz + 0.026), "tire_black", "shin_" + side)

        if blood and sign == 1:
            mb.add_box((x - 0.035, 0.046, 0.52), (x + 0.035, 0.066, 0.58), blood, "thigh_" + side)

    # Cargo pocket with flap, button and stitched seams on the outer left thigh.
    if look.get("cargo_pockets"):
        mb.add_box((-0.182, -0.040, 0.635), (-0.150, 0.042, 0.765), pants, "thigh_L")
        mb.add_box((-0.184, -0.042, 0.742), (-0.152, 0.044, 0.770), "pants_dark", "thigh_L")
        mb.add_box((-0.186, -0.030, 0.700), (-0.182, 0.032, 0.704), "pants_dark", "thigh_L")
        mb.add_box((-0.186, -0.020, 0.752), (-0.182, -0.012, 0.758), "brass", "thigh_L")

    # Snug drop-leg tactical pistol holster on the outer right thigh.
    if look.get("holster"):
        mb.add_loft(
            [
                ((0.10, 0.004, 0.700), 0.075, 0.077),
                ((0.10, 0.004, 0.716), 0.076, 0.078),
                ((0.10, 0.004, 0.744), 0.076, 0.078),
            ],
            "tire_black",
            "thigh_R",
            segs=14,
        )
        mb.add_box((0.152, -0.034, 0.635), (0.196, 0.038, 0.775), "leather", "thigh_R")
        mb.add_box((0.150, -0.036, 0.742), (0.198, 0.040, 0.760), "tire_black", "thigh_R")
        mb.add_box((0.162, -0.038, 0.770), (0.188, 0.008, 0.825), "gun_black", "thigh_R")
        mb.add_box((0.154, 0.020, 0.680), (0.194, 0.036, 0.690), "brass", "thigh_R")


def _torso(mb, look, lm):
    """Athletic V-taper torso: layered jacket, collar, flap pockets, belt pouches, chest strap."""
    shirt, pants, skin, blood = look["shirt"], look["pants"], look["skin"], look.get("blood")
    jacket = look.get("jacket")
    outer = jacket if jacket else shirt
    hz, sz, cz, nz = lm["hips_z"], lm["spine_z"], lm["chest_z"], lm["neck_z"]
    hy, sy, cy, ny, fy = lm["hy"], lm["sy"], lm["cy"], lm["ny"], lm["fy"]

    # Pelvis and hips: extra loops so the waist and hip bend stay round.
    mb.add_loft(
        [
            ((0, hy - 0.004, hz - 0.075), 0.122, 0.080),
            ((0, hy, hz - 0.050), 0.144, 0.090),
            ((0, hy, hz - 0.025), 0.156, 0.096),
            ((0, hy, hz + 0.020), 0.162, 0.099),
            ((0, hy, hz + 0.055), 0.164, 0.100),
            ((0, hy, sz + 0.012), 0.162, 0.098),
        ],
        pants,
        "hips",
        segs=16,
    )
    # Sturdy leather utility belt with loops, a framed buckle and two front pouches.
    mb.add_loft(
        [
            ((0, hy, sz - 0.048), 0.169, 0.104),
            ((0, hy, sz - 0.026), 0.170, 0.105),
            ((0, hy, sz + 0.004), 0.169, 0.104),
        ],
        "leather",
        "hips",
        segs=16,
    )
    for lx in (-0.132, -0.088, 0.088, 0.132):
        mb.add_box((lx - 0.008, hy + 0.092, sz - 0.050), (lx + 0.008, hy + 0.110, sz + 0.006), "bark_dark", "hips")
    mb.add_box((-0.030, hy + 0.098, sz - 0.040), (0.030, hy + 0.112, sz - 0.004), "brass", "hips")
    mb.add_box((-0.020, hy + 0.108, sz - 0.032), (0.020, hy + 0.116, sz - 0.012), "chrome", "hips")
    for sx in (-1, 1):
        px = sx * 0.118
        mb.add_box((px - 0.030, hy + 0.080, sz - 0.062), (px + 0.030, hy + 0.108, sz + 0.010),
                   "canvas_khaki", "hips")
        mb.add_box((px - 0.032, hy + 0.082, sz + 0.002), (px + 0.032, hy + 0.112, sz + 0.016),
                   "leather", "hips")
        mb.add_box((px - 0.010, hy + 0.108, sz - 0.030), (px + 0.010, hy + 0.118, sz - 0.016),
                   "brass", "hips")

    # Midriff (spine): full outer jacket/shirt volume so the waist never looks pinched.
    my = (hy + sy) / 2
    mb.add_loft(
        [
            ((0, hy, sz - 0.020), 0.168, 0.103),
            ((0, my, sz + 0.040), 0.166, 0.102),
            ((0, my, sz + 0.085), 0.168, 0.104),
            ((0, sy, cz - 0.045), 0.173, 0.107),
            ((0, sy, cz + 0.010), 0.176, 0.108),
        ],
        outer,
        "spine",
        segs=16,
    )

    # Athletic V-taper chest sloping smoothly into shoulders and neck.
    pc = (sy + cy) / 2 + 0.005
    mb.add_loft(
        [
            ((0, sy, cz - 0.005), 0.175, 0.107),
            ((0, sy + 0.01, cz + 0.055), 0.185, 0.112),
            ((0, pc, cz + 0.115), 0.194, 0.116),
            ((0, pc + 0.008, cz + 0.170), 0.198, 0.113),
            ((0, cy, nz - 0.045), 0.200, 0.108),
            ((0, cy - 0.004, nz + 0.005), 0.130, 0.080),
        ],
        outer,
        "chest",
        segs=16,
    )

    if jacket:
        # Open jacket: inner shirt placket, raised lapels and two flap chest pockets.
        mb.add_box((-0.044, sy + 0.092, sz - 0.018), (0.044, sy + 0.111, cz + 0.008), shirt, "spine")
        mb.add_box((-0.046, pc + 0.096, cz - 0.002), (0.046, pc + 0.120, nz - 0.028), shirt, "chest")
        for sx in (-1, 1):
            x0, x1 = (0.044, 0.070) if sx > 0 else (-0.070, -0.044)
            mb.add_box((x0, sy + 0.095, sz - 0.018), (x1, sy + 0.115, cz + 0.008), jacket, "spine")
            mb.add_box((x0, pc + 0.100, cz - 0.002), (x1, pc + 0.124, nz - 0.032), jacket, "chest")
        for sx in (-1, 1):
            px0, px1 = (0.080, 0.148) if sx > 0 else (-0.148, -0.080)
            mb.add_box((px0, pc + 0.096, cz + 0.060), (px1, pc + 0.120, cz + 0.140), jacket, "chest")
            mb.add_box((px0 - 0.003, pc + 0.102, cz + 0.122), (px1 + 0.003, pc + 0.126, cz + 0.146),
                       "leather", "chest")
            mb.add_box(((px0 + px1) / 2 - 0.006, pc + 0.120, cz + 0.104),
                       ((px0 + px1) / 2 + 0.006, pc + 0.130, cz + 0.116), "brass", "chest")
        # Turned-up structured jacket collar framing the neck.
        mb.add_loft(
            [
                ((0, cy - 0.004, nz - 0.022), 0.084, 0.078),
                ((0, cy - 0.005, nz + 0.006), 0.081, 0.076),
                ((0, cy - 0.006, nz + 0.034), 0.076, 0.072),
            ],
            jacket,
            "chest",
            segs=14,
        )
        # Diagonal chest strap (right shoulder to left hip) split across chest and spine.
        strap_chest = [
            ((0.100, pc + 0.098, cz + 0.190), 0.008, 0.022),
            ((0.045, pc + 0.116, cz + 0.140), 0.008, 0.022),
            ((-0.010, pc + 0.122, cz + 0.060), 0.008, 0.022),
            ((-0.055, pc + 0.120, cz - 0.010), 0.008, 0.021),
        ]
        strap_spine = [
            ((-0.055, sy + 0.112, cz - 0.010), 0.008, 0.021),
            ((-0.095, sy + 0.108, sz + 0.060), 0.008, 0.021),
            ((-0.135, sy + 0.100, sz - 0.020), 0.008, 0.020),
        ]
        mb.add_loft(strap_chest, "leather", "chest", segs=6)
        mb.add_loft(strap_spine, "leather", "spine", segs=6)
        mb.add_box((0.020, pc + 0.114, cz + 0.115), (0.054, pc + 0.130, cz + 0.149), "brass", "chest")
        mb.add_box((0.028, pc + 0.128, cz + 0.123), (0.046, pc + 0.136, cz + 0.141), "gun_black", "chest")
    else:
        # Standard shirt collar, breast pocket and a button placket.
        mb.add_loft(
            [
                ((0, cy, nz - 0.025), 0.076, 0.072),
                ((0, cy + 0.001, nz + 0.002), 0.072, 0.068),
                ((0, cy + 0.002, nz + 0.026), 0.068, 0.064),
            ],
            outer,
            "chest",
            segs=10,
        )
        mb.add_box((-0.140, pc + 0.092, cz + 0.070), (-0.062, pc + 0.116, cz + 0.145), outer, "chest")
        mb.add_box((-0.006, sy + 0.098, sz - 0.010), (0.006, sy + 0.112, cz + 0.010), "bark_dark", "spine")
        for bz in (sz + 0.020, sz + 0.080, cz + 0.020):
            mb.add_box((-0.005, sy + 0.104, bz), (0.005, sy + 0.114, bz + 0.012), "brass", "spine")

    # Compact shoulder radio mounted cleanly on the left upper chest.
    if look.get("chest_rig"):
        mb.add_box((-0.148, pc + 0.092, cz + 0.145), (-0.098, pc + 0.130, cz + 0.215), "gun_black", "chest")
        mb.add_box((-0.114, pc + 0.106, cz + 0.212), (-0.104, pc + 0.116, cz + 0.285), "tire_black", "chest")
        mb.add_box((-0.138, pc + 0.126, cz + 0.188), (-0.126, pc + 0.134, cz + 0.200), "carrot_orange", "chest")

    if blood:
        mb.add_box((0.02, sy + 0.082, sz + 0.03), (0.12, sy + 0.108, sz + 0.12), blood, "spine")
        mb.add_box((-0.14, pc + 0.094, cz + 0.08), (-0.02, pc + 0.120, nz - 0.07), blood, "chest")

    # Athletic neck nested into the collar and jaw.
    mb.add_loft(
        [
            ((0, ny, nz - 0.035), 0.062, 0.058),
            ((0, ny + 0.002, nz + 0.020), 0.058, 0.055),
            ((0, (ny + fy) / 2, lm["head_z"] + 0.045), 0.056, 0.054),
        ],
        skin,
        "neck",
        segs=10,
    )


# Heroic stylized head profile over span = 0.24 m (chin at head_z = 1.54, skull crown at 1.78)
_HEAD = [
    (0.00, 0.036, 0.040, 0.030),  # chin bottom
    (0.06, 0.052, 0.056, 0.026),  # defined chin
    (0.13, 0.070, 0.074, 0.020),  # jawline
    (0.22, 0.082, 0.084, 0.014),  # jaw corner
    (0.32, 0.088, 0.090, 0.009),  # lower cheek
    (0.42, 0.092, 0.094, 0.006),  # cheek
    (0.52, 0.094, 0.096, 0.004),  # cheekbone / eye level
    (0.62, 0.095, 0.098, 0.002),  # brow ridge
    (0.72, 0.094, 0.098, 0.000),  # forehead
    (0.82, 0.090, 0.094, -0.002), # temples
    (0.90, 0.082, 0.086, -0.004), # upper crown
    (0.96, 0.066, 0.072, -0.006),
    (1.00, 0.040, 0.046, -0.008), # top crown
]

# Conformal lower-jaw beard shell hugging the exact chin/jaw curve (+2-3 mm proud).
_BEARD_JAW = [
    (-0.012, 0.038, 0.042, 0.030),
    (0.06, 0.054, 0.058, 0.026),
    (0.13, 0.073, 0.077, 0.020),
    (0.22, 0.085, 0.087, 0.014),
    (0.29, 0.089, 0.091, 0.010),
]


def _head(mb, look, lm, zombie):
    skin, hair = look["skin"], look["hair"]
    h, f = lm["head_z"], lm["fy"]
    span = min(0.242, lm["head_top"] - h)

    def prof(rows, extra=0.0):
        return [((0, f + yc, h + fr * span), rx + extra, ry + extra) for fr, rx, ry, yc in rows]

    mb.add_loft(prof(_HEAD), skin, "head", segs=16)

    # Sculpted ears: outer shell plus a recessed inner concha.
    for s in (1, -1):
        mb.add_ellipsoid((s * 0.092, f - 0.004, h + 0.116), (0.013, 0.020, 0.028), skin, "head", segs=8, rings=4)
        mb.add_ellipsoid((s * 0.095, f - 0.010, h + 0.113), (0.007, 0.011, 0.017), skin, "head", segs=6, rings=3)
        mb.add_ellipsoid((s * 0.094, f - 0.001, h + 0.140), (0.008, 0.008, 0.008), skin, "head", segs=6, rings=3)

    # Brow ridge: glabella plus a two-part angled brow bar per side.
    mb.add_box((-0.014, f + 0.082, h + 0.136), (0.014, f + 0.100, h + 0.152), skin, "head")
    eye = "white" if not zombie else "rock_light"
    pupil = "hair_dark" if not zombie else "blood_dark"
    brow = hair if not zombie else "bark_dark"
    for s in (1, -1):
        cx = s * 0.040
        # Eye: small recessed sclera, iris, upper and lower lids making a real socket.
        mb.add_ellipsoid((cx, f + 0.091, h + 0.122), (0.014, 0.008, 0.0065), eye, "head", segs=8, rings=3)
        mb.add_ellipsoid((cx - s * 0.001, f + 0.097, h + 0.122), (0.0055, 0.0035, 0.0055), pupil, "head",
                         segs=6, rings=2)
        mb.add_box((cx - 0.018, f + 0.084, h + 0.127), (cx + 0.018, f + 0.100, h + 0.133), skin, "head",
                   rot=(0.0, s * 0.10, 0.0))
        mb.add_box((cx - 0.016, f + 0.085, h + 0.114), (cx + 0.016, f + 0.098, h + 0.118), skin, "head",
                   rot=(0.0, -s * 0.08, 0.0))
        # Brow: an inner and an outer angled segment, sitting above the lids.
        mb.add_box((cx - s * 0.002, f + 0.090, h + 0.134), (cx + s * 0.018, f + 0.101, h + 0.140), brow, "head",
                   rot=(0.0, s * 0.16, 0.0))
        mb.add_box((cx + s * 0.016, f + 0.088, h + 0.138), (cx + s * 0.038, f + 0.098, h + 0.146), brow, "head",
                   rot=(0.0, s * 0.28, 0.0))

    # Nose: bridge, tip, two nostril wings and dark nostrils.
    mb.add_loft(
        [
            ((0, f + 0.094, h + 0.136), 0.009, 0.008),
            ((0, f + 0.104, h + 0.112), 0.012, 0.010),
            ((0, f + 0.113, h + 0.088), 0.015, 0.012),
            ((0, f + 0.112, h + 0.074), 0.017, 0.010),
        ],
        skin,
        "head",
        segs=6,
    )
    for s in (1, -1):
        mb.add_ellipsoid((s * 0.017, f + 0.103, h + 0.076), (0.010, 0.012, 0.008), skin, "head", segs=6, rings=3)
        mb.add_box((s * 0.012 - 0.004, f + 0.108, h + 0.070), (s * 0.012 + 0.004, f + 0.114, h + 0.074),
                   "bark_dark", "head")

    # Mouth: cupid's bow upper lip, full lower lip and a dark seam.
    if not zombie:
        for s in (1, -1):
            mb.add_ellipsoid((s * 0.013, f + 0.100, h + 0.061), (0.014, 0.007, 0.005), skin, "head", segs=6, rings=2)
        mb.add_ellipsoid((0, f + 0.100, h + 0.050), (0.021, 0.008, 0.006), skin, "head", segs=8, rings=2)
        mb.add_box((-0.026, f + 0.096, h + 0.056), (0.026, f + 0.105, h + 0.059), "bark_dark", "head")

    # Optional jaw-hugging short beard: stubble shell, moustache, sideburns and chin patch.
    beard_col = look.get("beard")
    if beard_col and not zombie:
        mb.add_loft(prof(_BEARD_JAW), beard_col, "head", segs=16)
        mb.add_box((-0.024, f + 0.098, h + 0.062), (0.024, f + 0.108, h + 0.071), beard_col, "head")
        for s in (1, -1):
            mb.add_box((s * 0.082 - 0.012, f + 0.010, h + 0.070), (s * 0.082 + 0.012, f + 0.062, h + 0.120),
                       beard_col, "head")
        mb.add_box((-0.018, f + 0.092, h + 0.032), (0.018, f + 0.104, h + 0.050), beard_col, "head")

    _hair(mb, look, h, span, f, zombie)


def _lock(mb, hair, a, b, r0, r1, segs=5, mid=None):
    """One tapered hair lock from a to b (optional mid point for a curve)."""
    a, b = Vector(a), Vector(b)
    sections = [(a, r0, r0 * 0.72)]
    if mid is not None:
        sections.append((Vector(mid), (r0 + r1) * 0.55, (r0 + r1) * 0.42))
    sections.append((b, r1, r1 * 0.55))
    mb.add_loft(sections, hair, "head", segs=segs)


def _hair(mb, look, h, span, f, zombie):
    """Modular layered low-poly hairstyles (same style names as before)."""
    hair = look["hair"]
    style = look.get("hair_style", "short_swept")

    if style == "none":
        return

    if style == "helmet_under":
        # Close-cropped hair tucked cleanly underneath helmets/caps/beanies.
        cap = [
            (0.58, 0.095, 0.101, -0.008),
            (0.72, 0.094, 0.100, -0.009),
            (0.86, 0.086, 0.092, -0.010),
            (0.98, 0.052, 0.058, -0.010),
        ]
        mb.add_loft([((0, f + yc, h + fr * span), rx, ry) for fr, rx, ry, yc in cap], hair, "head", segs=14)
        return

    # Natural-hairline base shell: forehead hairline, temples, nape.
    back_crown = [
        (0.30, 0.082, 0.066, -0.038),  # nape
        (0.44, 0.090, 0.078, -0.030),
        (0.56, 0.096, 0.088, -0.022),  # behind ears
        (0.66, 0.098, 0.098, -0.012),
        (0.72, 0.098, 0.104, -0.006),  # forehead hairline
        (0.82, 0.096, 0.100, -0.005),
        (0.92, 0.090, 0.094, -0.005),
        (1.01, 0.068, 0.075, -0.005),
        (1.065, 0.036, 0.040, -0.005),
    ]
    mb.add_loft([((0, f + yc, h + fr * span), rx, ry) for fr, rx, ry, yc in back_crown], hair, "head", segs=16)

    # Temple sideburns framing the face.
    for s in (1, -1):
        mb.add_box(
            (s * 0.086 - 0.012, f + 0.004, h + 0.115),
            (s * 0.086 + 0.012, f + 0.044, h + 0.180),
            hair,
            "head",
        )

    if style == "short_swept":
        # Messy swept quiff: overlapping locks rising from the forehead and falling to one side.
        _lock(mb, hair, (-0.070, f + 0.040, h + 0.190), (0.072, f + 0.070, h + 0.214),
              0.022, 0.014, mid=(0.000, f + 0.088, h + 0.220))
        _lock(mb, hair, (-0.052, f + 0.060, h + 0.204), (0.082, f + 0.028, h + 0.200),
              0.020, 0.012, mid=(0.020, f + 0.090, h + 0.230))
        _lock(mb, hair, (-0.080, f + 0.008, h + 0.196), (0.048, f + 0.080, h + 0.238),
              0.024, 0.013, mid=(-0.010, f + 0.052, h + 0.232))
        _lock(mb, hair, (0.060, f + 0.030, h + 0.200), (0.086, f + 0.040, h + 0.168),
              0.016, 0.010)
        _lock(mb, hair, (-0.086, f + 0.010, h + 0.180), (-0.070, f + 0.060, h + 0.210),
              0.014, 0.009)
        # A couple of stray spikes for the messy look.
        _lock(mb, hair, (0.020, f + 0.086, h + 0.222), (0.040, f + 0.070, h + 0.246), 0.010, 0.004)
        _lock(mb, hair, (-0.030, f + 0.080, h + 0.226), (-0.052, f + 0.056, h + 0.248), 0.009, 0.004)
    elif style == "slick":
        # Smooth combed-back volume with a center part line.
        mb.add_loft(
            [
                ((0, f + 0.080, h + 0.190), 0.070, 0.016),
                ((0, f + 0.040, h + 0.214), 0.076, 0.020),
                ((0, f - 0.020, h + 0.224), 0.078, 0.020),
                ((0, f - 0.060, h + 0.204), 0.070, 0.016),
            ],
            hair, "head", segs=14, axis=(0, 1, 0),
        )
        mb.add_box((-0.003, f - 0.030, h + 0.220), (0.003, f + 0.080, h + 0.236), "hair_dark", "head")
    elif style == "long_ponytail":
        # Framing side bangs, a layered back mass and a ponytail with a tie.
        for s in (1, -1):
            _lock(mb, hair, (s * 0.070, f + 0.080, h + 0.190), (s * 0.086, f + 0.060, h + 0.120),
                  0.018, 0.012, mid=(s * 0.084, f + 0.086, h + 0.156))
        mb.add_loft(
            [
                ((0, f - 0.050, h + 0.180), 0.074, 0.040),
                ((0, f - 0.070, h + 0.110), 0.066, 0.036),
                ((0, f - 0.080, h + 0.030), 0.050, 0.030),
            ],
            hair, "head", segs=14,
        )
        mb.add_loft(
            [
                ((0, f - 0.082, h + 0.040), 0.032, 0.026),
                ((0, f - 0.092, h - 0.020), 0.026, 0.022),
                ((0, f - 0.098, h - 0.080), 0.014, 0.012),
            ],
            hair, "head", segs=8,
        )
        mb.add_loft(
            [((0, f - 0.080, h + 0.050), 0.034, 0.028), ((0, f - 0.082, h + 0.030), 0.034, 0.028)],
            "leather", "head", segs=8,
        )
    elif style == "wild" and not zombie:
        for i, (sx, sy, sz) in enumerate(((0.00, 0.020, 0.230), (0.045, 0.030, 0.224),
                                          (-0.045, 0.030, 0.224), (0.025, -0.040, 0.228),
                                          (-0.025, -0.040, 0.228))):
            _lock(mb, hair, (sx * 0.5, f + sy, h + 0.190), (sx, f + sy * 0.6, h + sz + 0.030),
                  0.020, 0.005)


# Finger spread across the palm (offset along +Y), length and base radius.
_FINGERS = [(0.027, 0.060, 0.0098), (0.009, 0.068, 0.0102),
            (-0.009, 0.064, 0.0098), (-0.027, 0.052, 0.0088)]


def _arms(mb, look, lm, hunched, arm_points):
    """Seamless shoulders, looped elbows, muscular forearms, watch and gloved hands."""
    skin = look["skin"]
    outer = look.get("jacket") or look["shirt"]
    sh_y = 0.0 if not hunched else 0.08
    sh_z = lm["hips_z"] + 0.52

    for sign, side in ((1, "R"), (-1, "L")):
        shoulder, elbow, wrist, tip = arm_points(sign, sh_y, sh_z)
        sleeve = skin if look.get("bare_arm") == side else outer
        a = (tip - wrist).normalized()
        back = Vector((sign * 0.5, 0.0, 0.866))
        across = Vector((0.0, 1.0, 0.0))

        # Tucked clavicle bridge on shoulder_L/R.
        clav = Vector((sign * 0.125, sh_y, sh_z + 0.004))
        mb.add_loft(
            [(clav, 0.054, 0.054), (clav.lerp(shoulder, 0.55), 0.052, 0.052), (shoulder, 0.050, 0.050)],
            sleeve,
            "shoulder_" + side,
            segs=10,
        )

        # Deltoid cap on upper_arm so it rotates cleanly with the arm.
        mb.add_ellipsoid(shoulder, (0.059, 0.061, 0.057), sleeve, "upper_arm_" + side, segs=14, rings=5)

        # Upper arm with extra loops at the shoulder and elbow.
        mb.add_loft(
            [
                (shoulder, 0.056, 0.056),
                (_lerp(shoulder, elbow, 0.18), 0.057, 0.057),
                (_lerp(shoulder, elbow, 0.48), 0.054, 0.056),
                (_lerp(shoulder, elbow, 0.72), 0.050, 0.051),
                (_lerp(shoulder, elbow, 0.90), 0.047, 0.047),
                (elbow, 0.046, 0.046),
                (_lerp(elbow, wrist, 0.04), 0.045, 0.045),
            ],
            sleeve,
            "upper_arm_" + side,
            segs=14,
        )
        if sleeve != skin and not look.get("long_sleeves"):
            # Rolled sleeve cuff just above the elbow.
            mb.add_loft(
                [
                    (_lerp(shoulder, elbow, 0.76), 0.053, 0.053),
                    (_lerp(shoulder, elbow, 0.86), 0.055, 0.055),
                    (_lerp(shoulder, elbow, 0.97), 0.052, 0.052),
                ],
                sleeve,
                "upper_arm_" + side,
                segs=14,
            )

        fore_col = sleeve if (look.get("long_sleeves") and sleeve != skin) else skin
        # Elbow sphere on the forearm so bends stay round.
        mb.add_ellipsoid(elbow, (0.047, 0.047, 0.047), fore_col, "forearm_" + side, segs=14, rings=5)
        # Muscular tapered forearm with elbow and wrist loops.
        mb.add_loft(
            [
                (_lerp(elbow, shoulder, 0.03), 0.044, 0.044),
                (elbow, 0.045, 0.045),
                (_lerp(elbow, wrist, 0.18), 0.047, 0.046),
                (_lerp(elbow, wrist, 0.42), 0.046, 0.044),
                (_lerp(elbow, wrist, 0.70), 0.041, 0.039),
                (_lerp(elbow, wrist, 0.90), 0.036, 0.034),
                (wrist, 0.034, 0.031),
            ],
            fore_col,
            "forearm_" + side,
            segs=14,
        )
        if look.get("long_sleeves") and sleeve != skin:
            mb.add_loft(
                [
                    (_lerp(elbow, wrist, 0.84), 0.039, 0.037),
                    (_lerp(elbow, wrist, 0.92), 0.040, 0.038),
                    (_lerp(elbow, wrist, 0.99), 0.036, 0.034),
                ],
                sleeve,
                "forearm_" + side,
                segs=14,
            )

        # Wristwatch on the LEFT wrist, with a strap, bezel and dial.
        if look.get("watch") and side == "L":
            w0 = _lerp(elbow, wrist, 0.78)
            w1 = _lerp(elbow, wrist, 0.86)
            w2 = _lerp(elbow, wrist, 0.92)
            mb.add_loft([(w0, 0.039, 0.037), (w1, 0.040, 0.038), (w2, 0.038, 0.036)],
                        "tire_black", "forearm_L", segs=14)
            wmid = _lerp(w0, w2, 0.5) + back * 0.036
            mb.add_ellipsoid(wmid, (0.012, 0.014, 0.008), "chrome", "forearm_L", segs=8, rings=3)
            mb.add_ellipsoid(wmid + back * 0.004, (0.008, 0.009, 0.004), "glass_tint", "forearm_L",
                             segs=6, rings=2)

        _hand(mb, skin, look.get("gloves"), "hand_" + side, side, wrist, a, back, across, not look.get("zombie"))


def _hand(mb, skin, glove, bone, side, wrist, a, back, across, include_fingers=True):
    """Sculpted low-poly hand: shaped palm, four three-segment fingers and a thumb."""
    palm_col = glove if glove else skin

    # Palm: wrist -> knuckles, wider and flatter toward the knuckles.
    mb.add_loft(
        [
            (wrist, 0.032, 0.019),
            (wrist + a * 0.018, 0.040, 0.020),
            (wrist + a * 0.045, 0.043, 0.020),
            (wrist + a * 0.070, 0.041, 0.018),
            (wrist + a * 0.082, 0.035, 0.015),
        ],
        palm_col,
        bone,
        segs=8,
    )
    # Knuckle ridge across the back of the hand.
    knuckle = wrist + a * 0.076 + back * 0.014
    mb.add_loft(
        [(knuckle - across * 0.036, 0.008, 0.007), (knuckle, 0.010, 0.009),
         (knuckle + across * 0.036, 0.008, 0.007)],
        palm_col,
        bone,
        segs=6,
        axis=(0, 1, 0),
    )

    if glove:
        # Fingerless glove: padded back plate, knuckle guard and wrist strap.
        _box_span(mb, wrist + a * 0.030 + back * 0.010 - across * 0.030,
                  wrist + a * 0.070 + back * 0.022 + across * 0.030, glove, bone)
        mb.add_loft(
            [(wrist + a * 0.010, 0.035, 0.022), (wrist + a * 0.020, 0.036, 0.023)],
            "tire_black", bone, segs=8,
        )
        _box_span(mb, wrist + a * 0.048 + back * 0.016 - across * 0.022,
                  wrist + a * 0.062 + back * 0.028 + across * 0.022, "tire_black", bone)

    finger_bones = ["fingers_1_" + side, "fingers_2_" + side] if include_fingers else [bone, bone]
    base_c = wrist + a * 0.080
    for dy, length, radius in _FINGERS:
        base = base_c + across * dy
        # 3 segments (proximal, middle, distal) with a gentle inward curl.
        pts = []
        for t in (0.0, 0.16, 0.42, 0.60, 0.82, 1.0):
            curl = -back * (length * 0.24 * t * t)
            pts.append((base + a * (length * t) + curl, radius * (1.0 - 0.34 * t)))
        bones = [finger_bones[0], finger_bones[0], finger_bones[1],
                 finger_bones[1], finger_bones[1], finger_bones[1]]
        colours = [palm_col, skin, skin, skin, skin, skin] if glove else skin
        mb.add_loft([(p, r, r * 0.88) for p, r in pts], colours, bones, segs=6)
        # Knuckle bulge.
        mb.add_ellipsoid(base, (radius * 1.05, radius * 1.05, radius * 0.95), skin, finger_bones[0],
                         segs=5, rings=2)

    # Thumb: two segments angled out from the palm.
    t_dir = (a * 0.70 + across * 0.60 - back * 0.18).normalized()
    t0 = wrist + a * 0.024 + across * 0.032 - back * 0.004
    t1 = t0 + t_dir * 0.030
    t2 = t1 + (t_dir * 0.80 - back * 0.22).normalized() * 0.028
    thumb_bones = ["thumb_1_" + side, "thumb_1_" + side, "thumb_2_" + side,
                   "thumb_2_" + side] if include_fingers else [bone] * 4
    thumb_cols = [palm_col, skin, skin, skin] if glove else skin
    mb.add_loft([(t0, 0.013, 0.012), (t0.lerp(t1, 0.6), 0.012, 0.011),
                 (t1, 0.0112, 0.0102), (t2, 0.0088, 0.0082)],
                thumb_cols, thumb_bones, segs=6)
    mb.add_ellipsoid(t1, (0.0105, 0.0105, 0.0095), skin, thumb_bones[2], segs=5, rings=2)
