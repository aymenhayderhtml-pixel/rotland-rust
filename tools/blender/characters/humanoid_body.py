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
    """Chunky brown combat boots to mid-shin: thick lugged soles, lace grid, tongue and cuff."""
    shoes = look["shoes"]
    for sign, foot, toe, shin in ((1, "foot_R", "toe_R", "shin_R"), (-1, "foot_L", "toe_L", "shin_L")):
        x = sign * 0.10
        # Thick rubber sole with a raised welt, heel block and deep tread lugs.
        mb.add_loft(
            [
                ((x, -0.075, 0.015), 0.057, 0.015),
                ((x, -0.030, 0.016), 0.061, 0.016),
                ((x, 0.060, 0.016), 0.062, 0.016),
                ((x, 0.140, 0.015), 0.059, 0.015),
                ((x, 0.215, 0.013), 0.039, 0.013),
            ],
            "tire_black",
            foot,
            segs=14,
            axis=(0, 1, 0),
        )
        mb.add_box((x - 0.060, -0.078, 0.0), (x + 0.060, 0.070, 0.020), "tire_black", foot)
        mb.add_box((x - 0.059, 0.068, 0.0), (x + 0.059, 0.213, 0.017), "tire_black", toe)
        for ty in (-0.058, -0.018, 0.022, 0.062, 0.102, 0.142, 0.182):
            mb.add_box((x - 0.057, ty - 0.011, 0.0), (x + 0.057, ty + 0.011, 0.009), "gun_black", foot)
        # Main leather boot upper: heel counter, ankle, instep and ball.
        mb.add_loft(
            [
                ((x, -0.070, 0.046), 0.053, 0.033),
                ((x, -0.060, 0.080), 0.057, 0.049),
                ((x, -0.020, 0.085), 0.060, 0.057),
                ((x, 0.030, 0.082), 0.061, 0.055),
                ((x, 0.080, 0.072), 0.059, 0.045),
                ((x, 0.120, 0.060), 0.057, 0.035),
            ],
            shoes,
            foot,
            segs=14,
            axis=(0, 1, 0),
        )
        # Reinforced toe cap (ball to toe tip).
        mb.add_loft(
            [
                ((x, 0.115, 0.056), 0.057, 0.033),
                ((x, 0.150, 0.050), 0.055, 0.029),
                ((x, 0.185, 0.042), 0.049, 0.023),
                ((x, 0.215, 0.034), 0.035, 0.015),
            ],
            shoes,
            toe,
            segs=14,
            axis=(0, 1, 0),
        )
        # Tall shaft up to mid-shin, on the shin bone so the ankle still bends.
        mb.add_loft(
            [
                ((x, -0.006, 0.075), 0.061, 0.061),
                ((x, -0.006, 0.110), 0.063, 0.061),
                ((x, -0.004, 0.160), 0.061, 0.059),
                ((x, -0.002, 0.210), 0.059, 0.057),
                ((x, 0.0, 0.250), 0.055, 0.053),
            ],
            shoes,
            shin,
            segs=14,
        )
        # Top cuff ring and a pull tab.
        mb.add_loft(
            [((x, 0.0, 0.236), 0.065, 0.063), ((x, 0.0, 0.262), 0.063, 0.061)],
            "leather",
            shin,
            segs=14,
        )
        mb.add_box((x - 0.010, -0.062, 0.240), (x + 0.010, -0.048, 0.276), "leather", shin)
        # Padded tongue under the lace grid.
        mb.add_loft(
            [
                ((x, 0.020, 0.100), 0.034, 0.011),
                ((x, 0.060, 0.092), 0.032, 0.010),
                ((x, 0.100, 0.080), 0.028, 0.009),
            ],
            "leather",
            foot,
            segs=6,
            axis=(0, 1, 0),
        )
        # Criss-cross lace grid with metal eyelets, from the instep up the shaft.
        for ly, lz in ((0.104, 0.112), (0.092, 0.136), (0.080, 0.160),
                       (0.068, 0.184), (0.056, 0.208), (0.046, 0.232)):
            for tilt in (0.60, -0.60):
                mb.add_box((x - 0.038, ly - 0.004, lz), (x + 0.038, ly + 0.004, lz + 0.006),
                           "rock_light", shin, rot=(0.0, 0.0, tilt))
            for ex in (-1, 1):
                mb.add_box((x + ex * 0.036 - 0.005, ly - 0.005, lz - 0.003),
                           (x + ex * 0.036 + 0.005, ly + 0.005, lz + 0.008), "chrome", shin)

def _legs(mb, look, lm):
    """Baggy cargo legs with real width, knee pads, thigh pockets and a drop-leg holster."""
    pants, blood = look["pants"], look.get("blood")
    hz = lm["hips_z"]
    for sign, side in ((1, "R"), (-1, "L")):
        x = sign * 0.10
        # Baggy cargo thigh: wide at the hip, full quad, tapered into the knee.
        mb.add_loft(
            [
                ((x, 0.002, hz + 0.05), 0.112, 0.108),
                ((x, 0.006, hz - 0.02), 0.114, 0.110),
                ((x, 0.006, 0.80), 0.112, 0.108),
                ((x, 0.006, 0.70), 0.104, 0.100),
                ((x, 0.004, 0.60), 0.092, 0.090),
                ((x, 0.003, 0.54), 0.084, 0.084),
                ((x, 0.002, 0.505), 0.080, 0.080),
                ((x, 0.0, 0.48), 0.078, 0.078),
            ],
            pants,
            "thigh_" + side,
            segs=14,
        )
        # Knee joint sphere on the shin so deep bends never crack.
        mb.add_ellipsoid((x, 0.004, 0.50), (0.082, 0.082, 0.070), pants, "shin_" + side, segs=14, rings=5)
        # Baggy calf tapering into the boot top.
        mb.add_loft(
            [
                ((x, 0.0, 0.505), 0.080, 0.080),
                ((x, -0.002, 0.46), 0.082, 0.082),
                ((x, -0.008, 0.39), 0.085, 0.088),
                ((x, -0.006, 0.31), 0.078, 0.080),
                ((x, -0.002, 0.24), 0.070, 0.072),
                ((x, 0.0, 0.16), 0.066, 0.068),
                ((x, 0.0, 0.115), 0.064, 0.066),
                ((x, 0.0, 0.075), 0.060, 0.062),
            ],
            pants,
            "shin_" + side,
            segs=14,
        )
        # Bloused pant hem hanging over the boot cuff.
        mb.add_loft(
            [
                ((x, 0.0, 0.285), 0.066, 0.068),
                ((x, 0.0, 0.265), 0.072, 0.074),
                ((x, 0.0, 0.245), 0.070, 0.072),
            ],
            pants,
            "shin_" + side,
            segs=14,
        )
        # Faceted cloth folds behind the knee and above the cuff.
        for fy, fz, fw in ((-0.062, 0.545, 0.044), (-0.066, 0.515, 0.038),
                           (-0.058, 0.30, 0.040), (-0.060, 0.265, 0.034)):
            mb.add_box((x - fw, fy - 0.012, fz), (x + fw, fy + 0.006, fz + 0.012), pants,
                       ("thigh_" if fz > 0.52 else "shin_") + side)
        # Olive knee pad: wrap plus a faceted front shield and straps.
        if look.get("knee_pads"):
            mb.add_loft(
                [
                    ((x, 0.0, 0.462), 0.084, 0.084),
                    ((x, 0.0, 0.492), 0.085, 0.085),
                    ((x, 0.0, 0.522), 0.085, 0.085),
                    ((x, 0.0, 0.546), 0.082, 0.082),
                ],
                "cloth_olive",
                "shin_" + side,
                segs=14,
            )
            for pw, pz, py, col in ((0.052, 0.452, 0.080, "pine_mid"),
                                    (0.048, 0.482, 0.088, "cloth_olive"),
                                    (0.040, 0.512, 0.084, "pine_mid"),
                                    (0.030, 0.538, 0.076, "cloth_olive")):
                mb.add_box((x - pw, 0.045, pz), (x + pw, py, pz + 0.028), col, "shin_" + side)
            mb.add_loft(
                [((x, 0.0, 0.556), 0.084, 0.084), ((x, 0.0, 0.566), 0.084, 0.084)],
                "leather", "shin_" + side, segs=14,
            )

        if blood and sign == 1:
            mb.add_box((x - 0.045, 0.070, 0.52), (x + 0.045, 0.090, 0.58), blood, "thigh_" + side)

    # Big cargo pocket with flap, button and stitched seams on both thighs.
    if look.get("cargo_pockets"):
        for sign, side in ((1, "R"), (-1, "L")):
            x = sign * 0.10
            px = sign * 0.118  # pocket center on the outer side
            py = -0.030 if sign == 1 else 0.0  # right pocket sits behind the holster
            mb.add_box((px - 0.020, py - 0.048, 0.610), (px + 0.020, py + 0.048, 0.770), pants, "thigh_" + side)
            mb.add_box((px - 0.023, py - 0.050, 0.745), (px + 0.023, py + 0.050, 0.778),
                       "pants_dark", "thigh_" + side)
            mb.add_box((px - 0.025, py - 0.016, 0.735), (px + 0.025, py + 0.016, 0.745),
                       "brass", "thigh_" + side)
            mb.add_box((px - 0.024, py - 0.040, 0.690), (px - 0.020, py + 0.040, 0.694),
                       "pants_dark", "thigh_" + side)

    # Drop-leg tactical pistol holster on the outer right thigh, clear of the cargo pocket.
    if look.get("holster"):
        mb.add_loft(
            [
                ((0.10, 0.004, 0.700), 0.116, 0.112),
                ((0.10, 0.004, 0.716), 0.117, 0.113),
                ((0.10, 0.004, 0.744), 0.117, 0.113),
            ],
            "tire_black",
            "thigh_R",
            segs=14,
        )
        mb.add_box((0.196, 0.006, 0.630), (0.240, 0.078, 0.775), "leather", "thigh_R")
        mb.add_box((0.194, 0.004, 0.742), (0.242, 0.080, 0.760), "tire_black", "thigh_R")
        mb.add_box((0.206, 0.010, 0.770), (0.232, 0.056, 0.825), "gun_black", "thigh_R")
        mb.add_box((0.198, 0.058, 0.680), (0.238, 0.076, 0.690), "brass", "thigh_R")

def _torso(mb, look, lm):
    """Heroic torso: broad chest, layered field jacket, belt with pouches and a chest strap."""
    shirt, pants, skin, blood = look["shirt"], look["pants"], look["skin"], look.get("blood")
    jacket = look.get("jacket")
    outer = jacket if jacket else shirt
    outer_dark = "pine_mid" if jacket else outer
    hz, sz, cz, nz = lm["hips_z"], lm["spine_z"], lm["chest_z"], lm["neck_z"]
    hy, sy, cy, ny, fy = lm["hy"], lm["sy"], lm["cy"], lm["ny"], lm["fy"]

    # Pelvis and hips.
    mb.add_loft(
        [
            ((0, hy - 0.004, hz - 0.075), 0.130, 0.085),
            ((0, hy, hz - 0.050), 0.154, 0.096),
            ((0, hy, hz - 0.025), 0.166, 0.102),
            ((0, hy, hz + 0.020), 0.172, 0.105),
            ((0, hy, hz + 0.055), 0.174, 0.106),
            ((0, hy, sz + 0.012), 0.172, 0.104),
        ],
        pants,
        "hips",
        segs=16,
    )
    # Wide leather utility belt with loops, a framed square buckle and two hip pouches.
    mb.add_loft(
        [
            ((0, hy, sz - 0.070), 0.178, 0.108),
            ((0, hy, sz - 0.040), 0.180, 0.110),
            ((0, hy, sz + 0.010), 0.179, 0.109),
        ],
        "leather",
        "hips",
        segs=16,
    )
    for lx in (-0.145, -0.098, -0.050, 0.050, 0.098, 0.145):
        mb.add_box((lx - 0.009, hy + 0.096, sz - 0.072), (lx + 0.009, hy + 0.116, sz + 0.012),
                   "bark_dark", "hips")
    # Square metal buckle: four bars around a dark center.
    bx, bz = 0.0, sz - 0.032
    for dx0, dx1, dz0, dz1 in ((-0.034, 0.034, -0.040, -0.032), (-0.034, 0.034, 0.032, 0.040),
                              (-0.034, -0.026, -0.040, 0.040), (0.026, 0.034, -0.040, 0.040)):
        mb.add_box((bx + dx0, hy + 0.108, bz + dz0), (bx + dx1, hy + 0.122, bz + dz1), "brass", "hips")
    mb.add_box((-0.022, hy + 0.116, bz - 0.026), (0.022, hy + 0.124, bz + 0.026), "gun_black", "hips")
    for sx in (-1, 1):
        px = sx * 0.128
        mb.add_box((px - 0.036, hy + 0.076, sz - 0.078), (px + 0.036, hy + 0.112, sz + 0.012),
                   "canvas_khaki", "hips")
        mb.add_box((px - 0.038, hy + 0.080, sz + 0.004), (px + 0.038, hy + 0.116, sz + 0.020),
                   "leather", "hips")
        mb.add_box((px - 0.012, hy + 0.112, sz - 0.036), (px + 0.012, hy + 0.122, sz - 0.020),
                   "brass", "hips")

    # Midriff (spine): jacket volume with a hem hanging below the belt.
    my = (hy + sy) / 2
    mb.add_loft(
        [
            ((0, hy, sz - 0.100), 0.170, 0.104),
            ((0, hy, sz - 0.060), 0.176, 0.106),
            ((0, hy, sz - 0.020), 0.178, 0.107),
            ((0, my, sz + 0.040), 0.180, 0.108),
            ((0, my, sz + 0.085), 0.182, 0.110),
            ((0, sy, cz - 0.045), 0.184, 0.112),
            ((0, sy, cz + 0.010), 0.186, 0.113),
        ],
        [outer, outer, outer, outer_dark, outer, outer],
        "spine",
        segs=16,
    )

    # Broad V-taper chest sloping into the shoulders.
    pc = (sy + cy) / 2 + 0.005
    mb.add_loft(
        [
            ((0, sy, cz - 0.005), 0.188, 0.112),
            ((0, sy + 0.01, cz + 0.055), 0.202, 0.117),
            ((0, pc, cz + 0.115), 0.214, 0.121),
            ((0, pc + 0.008, cz + 0.170), 0.220, 0.118),
            ((0, cy, nz - 0.045), 0.222, 0.113),
            ((0, cy - 0.004, nz + 0.005), 0.138, 0.084),
        ],
        [outer, outer, outer_dark, outer, outer],
        "chest",
        segs=16,
    )

    if jacket:
        # Open jacket: inner shirt placket, raised lapels and two flap chest pockets.
        mb.add_box((-0.048, sy + 0.098, sz - 0.020), (0.048, sy + 0.118, cz + 0.008), shirt, "spine")
        mb.add_box((-0.050, pc + 0.102, cz - 0.002), (0.050, pc + 0.128, nz - 0.028), shirt, "chest")
        for sx in (-1, 1):
            x0, x1 = (0.048, 0.076) if sx > 0 else (-0.076, -0.048)
            mb.add_box((x0, sy + 0.100, sz - 0.020), (x1, sy + 0.122, cz + 0.008), jacket, "spine")
            mb.add_box((x0, pc + 0.106, cz - 0.002), (x1, pc + 0.132, nz - 0.032), jacket, "chest")
            # Pocket: faceted body, slanted flap and button.
            px0, px1 = (0.086, 0.160) if sx > 0 else (-0.160, -0.086)
            mb.add_box((px0, pc + 0.100, cz + 0.055), (px1, pc + 0.126, cz + 0.138), jacket, "chest")
            mb.add_box((px0 - 0.004, pc + 0.108, cz + 0.118), (px1 + 0.004, pc + 0.134, cz + 0.148),
                       outer_dark, "chest", rot=(sx * 0.06, 0.0, 0.0))
            mb.add_box(((px0 + px1) / 2 - 0.007, pc + 0.128, cz + 0.100),
                       ((px0 + px1) / 2 + 0.007, pc + 0.138, cz + 0.114), "brass", "chest")
        # Turned-up jacket collar framing the neck.
        mb.add_loft(
            [
                ((0, cy - 0.004, nz - 0.022), 0.090, 0.082),
                ((0, cy - 0.005, nz + 0.006), 0.087, 0.080),
                ((0, cy - 0.006, nz + 0.036), 0.081, 0.076),
            ],
            jacket,
            "chest",
            segs=14,
        )
        # Diagonal chest strap (right shoulder to left hip) split across chest and spine.
        strap_chest = [
            ((0.108, pc + 0.100, cz + 0.195), 0.009, 0.024),
            ((0.050, pc + 0.120, cz + 0.140), 0.009, 0.024),
            ((-0.010, pc + 0.128, cz + 0.060), 0.009, 0.024),
            ((-0.058, pc + 0.126, cz - 0.010), 0.009, 0.023),
        ]
        strap_spine = [
            ((-0.058, sy + 0.118, cz - 0.010), 0.009, 0.023),
            ((-0.100, sy + 0.114, sz + 0.060), 0.009, 0.023),
            ((-0.142, sy + 0.106, sz - 0.020), 0.009, 0.022),
        ]
        mb.add_loft(strap_chest, "leather", "chest", segs=6)
        mb.add_loft(strap_spine, "leather", "spine", segs=6)
        # Metal slider on the strap plus a square buckle at the shoulder end.
        mb.add_box((0.020, pc + 0.122, cz + 0.112), (0.050, pc + 0.134, cz + 0.142), "chrome", "chest")
        mb.add_box((0.078, pc + 0.108, cz + 0.172), (0.112, pc + 0.124, cz + 0.204), "brass", "chest")
        mb.add_box((0.086, pc + 0.122, cz + 0.180), (0.104, pc + 0.130, cz + 0.196), "gun_black", "chest")
    else:
        # Shirt collar, breast pocket and button placket.
        mb.add_loft(
            [
                ((0, cy, nz - 0.025), 0.082, 0.076),
                ((0, cy + 0.001, nz + 0.002), 0.078, 0.072),
                ((0, cy + 0.002, nz + 0.026), 0.073, 0.068),
            ],
            outer,
            "chest",
            segs=12,
        )
        mb.add_box((-0.150, pc + 0.096, cz + 0.065), (-0.066, pc + 0.122, cz + 0.145), outer, "chest")
        mb.add_box((-0.008, sy + 0.104, sz - 0.010), (0.008, sy + 0.118, cz + 0.010), "bark_dark", "spine")
        for bz in (sz + 0.020, sz + 0.080, cz + 0.020):
            mb.add_box((-0.006, sy + 0.110, bz), (0.006, sy + 0.120, bz + 0.012), "brass", "spine")

    # Compact shoulder radio on the left upper chest.
    if look.get("chest_rig"):
        mb.add_box((-0.158, pc + 0.094, cz + 0.150), (-0.104, pc + 0.136, cz + 0.225), "gun_black", "chest")
        mb.add_box((-0.122, pc + 0.110, cz + 0.222), (-0.112, pc + 0.122, cz + 0.295), "tire_black", "chest")
        mb.add_box((-0.148, pc + 0.130, cz + 0.196), (-0.134, pc + 0.140, cz + 0.210), "carrot_orange", "chest")

    if blood:
        mb.add_box((0.02, sy + 0.086, sz + 0.03), (0.12, sy + 0.112, sz + 0.12), blood, "spine")
        mb.add_box((-0.14, pc + 0.098, cz + 0.08), (-0.02, pc + 0.126, nz - 0.07), blood, "chest")

    # Athletic neck nested into the collar and jaw.
    mb.add_loft(
        [
            ((0, ny, nz - 0.035), 0.068, 0.062),
            ((0, ny + 0.002, nz + 0.020), 0.064, 0.059),
            ((0, (ny + fy) / 2, lm["head_z"] + 0.045), 0.060, 0.057),
        ],
        skin,
        "neck",
        segs=12,
    )

# Heroic stylized head profile over span = 0.24 m (chin at head_z = 1.54, skull crown at 1.78)
_HEAD = [
    (0.00, 0.040, 0.042, 0.032),   # chin bottom
    (0.04, 0.055, 0.058, 0.030),   # chin
    (0.09, 0.068, 0.070, 0.026),   # chin / jaw
    (0.14, 0.080, 0.080, 0.021),   # jaw
    (0.20, 0.089, 0.086, 0.016),   # jaw corner
    (0.27, 0.095, 0.090, 0.011),   # lower cheek
    (0.34, 0.099, 0.093, 0.008),   # cheek
    (0.42, 0.102, 0.095, 0.005),   # cheekbone
    (0.50, 0.103, 0.097, 0.003),   # eye level
    (0.58, 0.104, 0.099, 0.002),   # brow ridge
    (0.66, 0.103, 0.100, 0.000),   # forehead
    (0.76, 0.100, 0.099, -0.001),  # temple
    (0.85, 0.094, 0.094, -0.003),
    (0.92, 0.084, 0.087, -0.005),
    (0.97, 0.066, 0.074, -0.007),
    (1.00, 0.042, 0.050, -0.009),   # top crown
]

# Conformal lower-jaw stubble shell hugging the chin/jaw curve (+2-3 mm proud).
_BEARD_JAW = [
    (-0.012, 0.042, 0.044, 0.032),
    (0.04, 0.057, 0.060, 0.030),
    (0.09, 0.070, 0.072, 0.026),
    (0.14, 0.082, 0.082, 0.021),
    (0.20, 0.091, 0.088, 0.016),
    (0.25, 0.095, 0.091, 0.012),
]


def _head(mb, look, lm, zombie):
    skin, hair = look["skin"], look["hair"]
    h, f = lm["head_z"], lm["fy"]
    span = min(0.242, lm["head_top"] - h)

    def prof(rows, extra=0.0):
        return [((0, f + yc, h + fr * span), rx + extra, ry + extra) for fr, rx, ry, yc in rows]

    mb.add_loft(prof(_HEAD), skin, "head", segs=18)

    # Sculpted ears: outer shell, recessed concha and a lobe.
    for s in (1, -1):
        mb.add_ellipsoid((s * 0.100, f - 0.002, h + 0.118), (0.014, 0.021, 0.030), skin, "head", segs=8, rings=4)
        mb.add_ellipsoid((s * 0.103, f - 0.010, h + 0.116), (0.008, 0.012, 0.018), skin, "head", segs=6, rings=3)
        mb.add_ellipsoid((s * 0.102, f + 0.004, h + 0.098), (0.008, 0.009, 0.008), skin, "head", segs=6, rings=3)

    # Brow ridge: glabella plus a two-part angled bar per side overhanging the eyes.
    mb.add_box((-0.016, f + 0.086, h + 0.134), (0.016, f + 0.106, h + 0.152), skin, "head")
    eye = "white" if not zombie else "rock_light"
    pupil = "hair_dark" if not zombie else "blood_dark"
    brow = hair if not zombie else "bark_dark"
    for s in (1, -1):
        cx = s * 0.042
        # Recessed eye: small sclera, iris, heavy upper lid and lower lid.
        mb.add_ellipsoid((cx, f + 0.088, h + 0.122), (0.014, 0.008, 0.007), eye, "head", segs=8, rings=3)
        mb.add_ellipsoid((cx - s * 0.001, f + 0.094, h + 0.122), (0.006, 0.0035, 0.006), pupil, "head",
                         segs=6, rings=2)
        mb.add_box((cx - 0.019, f + 0.086, h + 0.128), (cx + 0.019, f + 0.104, h + 0.135), skin, "head",
                   rot=(0.0, s * 0.10, 0.0))
        mb.add_box((cx - 0.017, f + 0.086, h + 0.112), (cx + 0.017, f + 0.100, h + 0.117), skin, "head",
                   rot=(0.0, -s * 0.08, 0.0))
        # Tear duct at the inner corner.
        mb.add_box((cx - s * 0.016 - 0.003, f + 0.092, h + 0.117),
                   (cx - s * 0.016 + 0.003, f + 0.099, h + 0.126), skin, "head")
        # Brow: inner and outer angled segments above the lids.
        mb.add_box((cx - s * 0.002, f + 0.092, h + 0.136), (cx + s * 0.019, f + 0.106, h + 0.142), brow, "head",
                   rot=(0.0, s * 0.16, 0.0))
        mb.add_box((cx + s * 0.017, f + 0.090, h + 0.140), (cx + s * 0.040, f + 0.100, h + 0.148), brow, "head",
                   rot=(0.0, s * 0.28, 0.0))

    # Nose: bridge, tip, two wide nostril wings and dark nostrils.
    mb.add_loft(
        [
            ((0, f + 0.098, h + 0.136), 0.011, 0.009),
            ((0, f + 0.108, h + 0.112), 0.014, 0.011),
            ((0, f + 0.118, h + 0.088), 0.017, 0.013),
            ((0, f + 0.116, h + 0.074), 0.019, 0.011),
        ],
        skin,
        "head",
        segs=7,
    )
    for s in (1, -1):
        mb.add_ellipsoid((s * 0.020, f + 0.106, h + 0.076), (0.012, 0.014, 0.010), skin, "head",
                         segs=6, rings=3)
        mb.add_box((s * 0.014 - 0.005, f + 0.112, h + 0.070), (s * 0.014 + 0.005, f + 0.118, h + 0.074),
                   "bark_dark", "head")

    # Mouth: cupid's bow upper lip, full lower lip and a dark seam.
    if not zombie:
        for s in (1, -1):
            mb.add_ellipsoid((s * 0.014, f + 0.102, h + 0.060), (0.015, 0.007, 0.005), skin, "head",
                             segs=6, rings=2)
        mb.add_ellipsoid((0, f + 0.103, h + 0.049), (0.022, 0.008, 0.006), skin, "head", segs=8, rings=2)
        mb.add_box((-0.024, f + 0.099, h + 0.0545), (0.024, f + 0.107, h + 0.0570), "bark_dark", "head")

    # Stubble beard: jaw shell, moustache, rounded sideburns and a chin patch.
    beard_col = look.get("beard")
    if beard_col and not zombie:
        mb.add_loft(prof(_BEARD_JAW), beard_col, "head", segs=16)
        for s2 in (1, -1):
            x0, x1 = sorted((s2 * 0.004, s2 * 0.024))
            mb.add_box((x0, f + 0.101, h + 0.066), (x1, f + 0.111, h + 0.074),
                       beard_col, "head", rot=(0.0, s2 * 0.10, 0.0))
        for s in (1, -1):
            mb.add_loft(
                [
                    ((s * 0.101, f + 0.008, h + 0.156), 0.010, 0.012),
                    ((s * 0.100, f + 0.020, h + 0.122), 0.009, 0.013),
                    ((s * 0.092, f + 0.032, h + 0.086), 0.007, 0.010),
                ],
                beard_col, "head", segs=6,
            )
        mb.add_box((-0.020, f + 0.096, h + 0.030), (0.020, f + 0.108, h + 0.048), beard_col, "head")

    _hair(mb, look, h, span, f, zombie)
def _lock(mb, hair, a, b, r0, r1, segs=5, mid=None):
    """One tapered hair lock from a to b (optional mid point for a curve)."""
    a, b = Vector(a), Vector(b)
    sections = [(a, r0, r0 * 0.72)]
    if mid is not None:
        sections.append((Vector(mid), (r0 + r1) * 0.55, (r0 + r1) * 0.42))
    sections.append((b, r1, r1 * 0.55))
    mb.add_loft(sections, hair, "head", segs=segs)


def _tuft(mb, hair, f, h, a, m, b, r0=0.018, r1=0.009, segs=5):
    """One hair tuft from local (dx, dy, dz) points, with a curved middle."""
    _lock(mb, hair,
          (a[0], f + a[1], h + a[2]),
          (b[0], f + b[1], h + b[2]),
          r0, r1, segs=segs,
          mid=(m[0], f + m[1], h + m[2]))


# Messy swept tufts across the top of the head: (start, mid, end) in local head space.
_SWEPT_TUFTS = [
    ((-0.078, 0.020, 0.196), (0.000, 0.090, 0.226), (0.080, 0.040, 0.202)),
    ((0.072, 0.030, 0.204), (0.010, 0.092, 0.236), (-0.062, 0.060, 0.214)),
    ((-0.032, 0.050, 0.220), (0.010, 0.082, 0.250), (0.036, 0.050, 0.238)),
    ((-0.072, -0.030, 0.210), (-0.020, 0.020, 0.242), (0.012, 0.042, 0.234)),
    ((0.072, -0.030, 0.206), (0.030, 0.020, 0.240), (-0.006, 0.050, 0.230)),
    ((0.086, 0.000, 0.184), (0.092, 0.030, 0.206), (0.076, 0.056, 0.216)),
    ((-0.086, 0.000, 0.184), (-0.092, 0.030, 0.206), (-0.076, 0.056, 0.216)),
    ((-0.052, 0.074, 0.184), (-0.020, 0.096, 0.200), (0.010, 0.090, 0.194)),
    ((0.014, 0.082, 0.190), (0.046, 0.096, 0.206), (0.062, 0.080, 0.198)),
    ((-0.016, -0.006, 0.234), (0.020, 0.016, 0.256), (0.044, 0.006, 0.238)),
]


def _hair(mb, look, h, span, f, zombie):
    """Layered low-poly hairstyles built from a shell plus many tapered tufts."""
    hair = look["hair"]
    style = look.get("hair_style", "short_swept")

    if style == "none":
        return

    if style == "helmet_under":
        cap = [
            (0.58, 0.100, 0.106, -0.008),
            (0.72, 0.099, 0.105, -0.009),
            (0.86, 0.090, 0.096, -0.010),
            (0.98, 0.054, 0.060, -0.010),
        ]
        mb.add_loft([((0, f + yc, h + fr * span), rx, ry) for fr, rx, ry, yc in cap], hair, "head", segs=14)
        for s in (1, -1):
            _tuft(mb, hair, f, h, (s * 0.070, 0.082, 0.170), (s * 0.055, 0.096, 0.186),
                  (s * 0.030, 0.092, 0.178), 0.012, 0.005)
        return

    # Natural-hairline base shell: forehead hairline, temples, nape.
    back_crown = [
        (0.30, 0.090, 0.072, -0.038),
        (0.44, 0.098, 0.084, -0.030),
        (0.56, 0.104, 0.094, -0.022),
        (0.66, 0.106, 0.104, -0.012),
        (0.72, 0.106, 0.110, -0.006),
        (0.82, 0.104, 0.106, -0.005),
        (0.92, 0.097, 0.100, -0.005),
        (1.01, 0.073, 0.080, -0.005),
        (1.065, 0.039, 0.043, -0.005),
    ]
    mb.add_loft([((0, f + yc, h + fr * span), rx, ry) for fr, rx, ry, yc in back_crown], hair, "head", segs=16)

    # Temple hair connecting the hairline to the sideburns (tapered, not a box).
    for s in (1, -1):
        _lock(mb, hair,
              (s * 0.092, f + 0.030, h + 0.186),
              (s * 0.096, f + 0.016, h + 0.132),
              0.012, 0.010, segs=5,
              mid=(s * 0.096, f + 0.026, h + 0.160))

    if style == "short_swept":
        for a, m, b in _SWEPT_TUFTS:
            _tuft(mb, hair, f, h, a, m, b, 0.019, 0.008)
        # A few stray spikes for the messy look.
        _tuft(mb, hair, f, h, (0.020, 0.086, 0.222), (0.034, 0.076, 0.248),
              (0.048, 0.060, 0.244), 0.010, 0.004)
        _tuft(mb, hair, f, h, (-0.030, 0.080, 0.226), (-0.048, 0.066, 0.252),
              (-0.060, 0.048, 0.244), 0.009, 0.004)
    elif style == "slick":
        mb.add_loft(
            [
                ((0, f + 0.084, h + 0.192), 0.076, 0.018),
                ((0, f + 0.040, h + 0.216), 0.082, 0.022),
                ((0, f - 0.020, h + 0.226), 0.084, 0.022),
                ((0, f - 0.060, h + 0.206), 0.076, 0.018),
            ],
            hair, "head", segs=14, axis=(0, 1, 0),
        )
        mb.add_box((-0.003, f - 0.030, h + 0.222), (0.003, f + 0.084, h + 0.238), "hair_dark", "head")
        for s in (1, -1):
            _tuft(mb, hair, f, h, (s * 0.060, -0.020, 0.210), (s * 0.070, 0.020, 0.222),
                  (s * 0.062, 0.050, 0.214), 0.012, 0.006)
    elif style == "long_ponytail":
        for s in (1, -1):
            _tuft(mb, hair, f, h, (s * 0.074, 0.080, 0.192), (s * 0.090, 0.088, 0.156),
                  (s * 0.092, 0.062, 0.120), 0.018, 0.010)
        mb.add_loft(
            [
                ((0, f - 0.050, h + 0.180), 0.082, 0.044),
                ((0, f - 0.070, h + 0.110), 0.074, 0.040),
                ((0, f - 0.080, h + 0.030), 0.056, 0.032),
            ],
            hair, "head", segs=14,
        )
        mb.add_loft(
            [
                ((0, f - 0.082, h + 0.040), 0.036, 0.028),
                ((0, f - 0.092, h - 0.020), 0.028, 0.024),
                ((0, f - 0.098, h - 0.080), 0.015, 0.013),
            ],
            hair, "head", segs=8,
        )
        mb.add_loft(
            [((0, f - 0.080, h + 0.050), 0.038, 0.030), ((0, f - 0.082, h + 0.030), 0.038, 0.030)],
            "leather", "head", segs=8,
        )
    elif style == "wild":
        for sx, sy, sz in ((0.000, 0.020, 0.230), (0.048, 0.030, 0.224), (-0.048, 0.030, 0.224),
                           (0.028, -0.040, 0.228), (-0.028, -0.040, 0.228),
                           (0.062, -0.010, 0.214), (-0.062, -0.010, 0.214),
                           (0.020, 0.070, 0.216), (-0.020, 0.070, 0.216)):
            _tuft(mb, hair, f, h, (sx * 0.5, sy, 0.190), (sx * 0.8, sy * 0.8, sz),
                  (sx, sy * 0.6, sz + 0.030), 0.020, 0.005)

# Finger spread across the palm (offset along +Y), length and base radius.
_FINGERS = [(0.034, 0.064, 0.0105), (0.011, 0.072, 0.0110),
            (-0.011, 0.068, 0.0105), (-0.034, 0.055, 0.0094)]


def _arms(mb, look, lm, hunched, arm_points):
    """Broad shoulders, looped elbows, muscular forearms, watch and gloved hands."""
    skin = look["skin"]
    outer = look.get("jacket") or look["shirt"]
    cuff_col = "pine_mid" if look.get("jacket") else outer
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
            [(clav, 0.060, 0.060), (clav.lerp(shoulder, 0.55), 0.058, 0.058), (shoulder, 0.056, 0.056)],
            sleeve,
            "shoulder_" + side,
            segs=12,
        )

        # Broad deltoid cap on upper_arm so it rotates cleanly with the arm.
        mb.add_ellipsoid(shoulder, (0.072, 0.074, 0.068), sleeve, "upper_arm_" + side, segs=14, rings=5)

        # Upper arm with extra loops at the shoulder and elbow.
        mb.add_loft(
            [
                (shoulder, 0.064, 0.064),
                (_lerp(shoulder, elbow, 0.18), 0.066, 0.066),
                (_lerp(shoulder, elbow, 0.48), 0.062, 0.064),
                (_lerp(shoulder, elbow, 0.72), 0.057, 0.058),
                (_lerp(shoulder, elbow, 0.90), 0.053, 0.053),
                (elbow, 0.052, 0.052),
                (_lerp(elbow, wrist, 0.04), 0.050, 0.050),
            ],
            sleeve,
            "upper_arm_" + side,
            segs=14,
        )
        if sleeve != skin and not look.get("long_sleeves"):
            # Rolled sleeve cuff just above the elbow.
            mb.add_loft(
                [
                    (_lerp(shoulder, elbow, 0.76), 0.058, 0.058),
                    (_lerp(shoulder, elbow, 0.86), 0.060, 0.060),
                    (_lerp(shoulder, elbow, 0.97), 0.057, 0.057),
                ],
                cuff_col,
                "upper_arm_" + side,
                segs=14,
            )

        fore_col = sleeve if (look.get("long_sleeves") and sleeve != skin) else skin
        # Elbow sphere on the forearm so bends stay round.
        mb.add_ellipsoid(elbow, (0.055, 0.055, 0.055), fore_col, "forearm_" + side, segs=14, rings=5)
        # Muscular tapered forearm with elbow and wrist loops.
        mb.add_loft(
            [
                (_lerp(elbow, shoulder, 0.03), 0.050, 0.050),
                (elbow, 0.052, 0.052),
                (_lerp(elbow, wrist, 0.18), 0.055, 0.054),
                (_lerp(elbow, wrist, 0.42), 0.053, 0.051),
                (_lerp(elbow, wrist, 0.70), 0.047, 0.045),
                (_lerp(elbow, wrist, 0.90), 0.041, 0.039),
                (wrist, 0.039, 0.036),
            ],
            fore_col,
            "forearm_" + side,
            segs=14,
        )
        if look.get("long_sleeves") and sleeve != skin:
            # Rolled cuff ring at the forearm, a little thicker than the sleeve.
            mb.add_loft(
                [
                    (_lerp(elbow, wrist, 0.80), 0.046, 0.044),
                    (_lerp(elbow, wrist, 0.90), 0.047, 0.045),
                    (_lerp(elbow, wrist, 0.99), 0.041, 0.038),
                ],
                cuff_col,
                "forearm_" + side,
                segs=14,
            )

        # Wristwatch on the LEFT wrist, with a strap, bezel and dial.
        if look.get("watch") and side == "L":
            w0 = _lerp(elbow, wrist, 0.76)
            w1 = _lerp(elbow, wrist, 0.84)
            w2 = _lerp(elbow, wrist, 0.91)
            mb.add_loft([(w0, 0.043, 0.041), (w1, 0.044, 0.042), (w2, 0.042, 0.040)],
                        "tire_black", "forearm_L", segs=14)
            wmid = _lerp(w0, w2, 0.5) + back * 0.040
            mb.add_ellipsoid(wmid, (0.013, 0.015, 0.009), "chrome", "forearm_L", segs=8, rings=3)
            mb.add_ellipsoid(wmid + back * 0.004, (0.009, 0.010, 0.004), "glass_tint", "forearm_L",
                             segs=6, rings=2)

        _hand(mb, skin, look.get("gloves"), "hand_" + side, side, wrist, a, back, across, not look.get("zombie"))


def _hand(mb, skin, glove, bone, side, wrist, a, back, across, include_fingers=True):
    """Sculpted low-poly hand: shaped palm, four three-segment fingers and an angled thumb."""
    palm_col = glove if glove else skin

    # Palm: wrist -> knuckles, wider and flatter toward the knuckles.
    mb.add_loft(
        [
            (wrist, 0.036, 0.021),
            (wrist + a * 0.018, 0.045, 0.023),
            (wrist + a * 0.045, 0.049, 0.023),
            (wrist + a * 0.070, 0.046, 0.021),
            (wrist + a * 0.082, 0.039, 0.017),
        ],
        palm_col,
        bone,
        segs=10,
    )
    # Knuckle ridge across the back of the hand.
    knuckle = wrist + a * 0.076 + back * 0.016
    mb.add_loft(
        [(knuckle - across * 0.040, 0.009, 0.008), (knuckle, 0.011, 0.010),
         (knuckle + across * 0.040, 0.009, 0.008)],
        palm_col,
        bone,
        segs=6,
        axis=(0, 1, 0),
    )

    if glove:
        # Fingerless glove: rounded back pad, four knuckle guards and a wrist strap.
        mb.add_loft(
            [
                (wrist + a * 0.028 + back * 0.014, 0.038, 0.010),
                (wrist + a * 0.050 + back * 0.016, 0.041, 0.011),
                (wrist + a * 0.072 + back * 0.014, 0.038, 0.009),
            ],
            glove, bone, segs=8,
        )
        for dy in (0.030, 0.010, -0.010, -0.030):
            mb.add_ellipsoid(wrist + a * 0.078 + across * dy + back * 0.016,
                            (0.011, 0.008, 0.009), "tire_black", bone, segs=5, rings=2)
        mb.add_loft(
            [(wrist + a * 0.008, 0.038, 0.024), (wrist + a * 0.020, 0.040, 0.025)],
            "tire_black", bone, segs=10,
        )
        _box_span(mb, wrist + a * 0.012 + back * 0.020 - across * 0.008,
                  wrist + a * 0.018 + back * 0.028 + across * 0.008, "chrome", bone)

    finger_bones = ["fingers_1_" + side, "fingers_2_" + side] if include_fingers else [bone, bone]
    base_c = wrist + a * 0.082
    for dy, length, radius in _FINGERS:
        base = base_c + across * dy
        # Fingers fan out slightly and curl inward, 3 segments each.
        fdir = (a + across * (dy * 0.9)).normalized()
        pts = []
        for t in (0.0, 0.16, 0.42, 0.60, 0.82, 1.0):
            curl = -back * (length * 0.26 * t * t)
            pts.append((base + fdir * (length * t) + curl, radius * (1.0 - 0.32 * t)))
        bones = [finger_bones[0], finger_bones[0], finger_bones[1],
                 finger_bones[1], finger_bones[1], finger_bones[1]]
        colours = [palm_col, skin, skin, skin, skin, skin] if glove else skin
        mb.add_loft([(p, r, r * 0.88) for p, r in pts], colours, bones, segs=7)
        # Knuckle and middle-joint bulges.
        mb.add_ellipsoid(base, (radius * 1.05, radius * 1.05, radius * 0.95), skin, finger_bones[0],
                         segs=5, rings=2)
        mb.add_ellipsoid(base + a * (length * 0.52) - back * (length * 0.07),
                         (radius * 0.95, radius * 0.95, radius * 0.85), skin, finger_bones[1],
                         segs=5, rings=2)

    # Thumb: two segments angled across the palm and slightly forward.
    t_dir = (a * 0.50 + across * 0.85 - back * 0.12).normalized()
    t0 = wrist + a * 0.020 + across * 0.034 - back * 0.002
    t1 = t0 + t_dir * 0.032
    t2 = t1 + (t_dir * 0.80 - back * 0.20).normalized() * 0.030
    thumb_bones = ["thumb_1_" + side, "thumb_1_" + side, "thumb_2_" + side,
                   "thumb_2_" + side] if include_fingers else [bone] * 4
    thumb_cols = [palm_col, skin, skin, skin] if glove else skin
    mb.add_loft([(t0, 0.014, 0.013), (t0.lerp(t1, 0.6), 0.013, 0.012),
                 (t1, 0.0120, 0.0110), (t2, 0.0095, 0.0088)],
                thumb_cols, thumb_bones, segs=7)
    mb.add_ellipsoid(t1, (0.0115, 0.0115, 0.0105), skin, thumb_bones[2], segs=5, rings=2)
