"""Five HQ guns (V10 D3): revolver, sawed_off, lever_carbine, bolt_sniper, flare_gun.

Run: flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/guns_v10a.py
     (add `-- revolver` after the script path to build only one)
Output per gun: assets/models/weapons/<id>.glb (origin = grip centre, +Y toward the muzzle),
icon assets/icons/<id>.png (128 px), previews assets/models/_previews/<id>_*.png.

Conventions copied from hq/weapons_v10a.py: flat-shaded faceted kit parts, muted survival
colours, weapons point +Y in Blender. Each gun is a few thousand triangles.
"""
import math
import os
import sys

import bpy  # noqa: E402,F401

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kit  # noqa: E402

PI = math.pi
SHOTS = kit.PREVIEW_DIR

# Palette (muted survival colours).
WOOD, WOOD_DARK, WOOD_LIGHT = "#7a5232", "#533620", "#94663e"
WALNUT, WALNUT_DARK = "#69452a", "#462c1a"
LEATHER, LEATHER_DARK = "#5a3a24", "#3c2618"
STEEL, STEEL_DARK, STEEL_LIGHT = "#8d9296", "#5f6368", "#c3c7cb"
BLUED, BLUED_HI = "#3b4046", "#59606a"
GUN_BLACK = "#26282a"
BRASS = "#b08d3e"
RED_PAINT, RED_DARK = "#a8342a", "#6e211a"
ORANGE = "#c2652a"


# ---------------------------------------------------------------- helpers
def lerp(a, b, t):
    return a + (b - a) * t


def tube(name, y0, y1, r0, r1=None, x=0.0, z=0.0, color=STEEL, segs=14, tone=0.05, steps=4):
    """Round barrel along +Y from y0 to y1, radius r0 at the back, r1 at the muzzle."""
    r1 = r0 if r1 is None else r1
    secs = []
    for i in range(steps + 1):
        s = i / steps
        r, y = lerp(r0, r1, s), lerp(y0, y1, s)
        secs.append([(x + r * math.cos(2 * PI * k / segs), y, z + r * math.sin(2 * PI * k / segs))
                     for k in range(segs)])
    return kit.loft(name, secs, color, tone=tone)


def ring(name, y, r, depth, x=0.0, z=0.0, color=STEEL_DARK, segs=16, tone=0.03):
    """Short cylinder around a barrel (muzzle crown, band, hinge)."""
    return kit.cyl(name, r, depth, loc=(x, y, z), rot=(-PI / 2, 0, 0), color=color, segs=segs, tone=tone)


def bolt(name, side, y, z, hw, r=0.0035, color=STEEL_LIGHT, segs=8):
    """A screw head sticking out of a side plate."""
    return kit.cyl(name, r, 0.006, loc=(side * (hw + 0.002), y, z), rot=(0, PI / 2, 0),
                   color=color, segs=segs, tone=0.0)


def guard(name, y_back, y_front, z_top, z_low, r=0.0045, color=STEEL_DARK, segs=6):
    """Trigger-guard loop in the YZ plane, from the back of the frame round to the front."""
    pts = [(0, y_back, z_top), (0, y_back - 0.004, z_low + 0.012), (0, y_back + 0.012, z_low),
           (0, y_front - 0.012, z_low), (0, y_front + 0.004, z_low + 0.012), (0, y_front, z_top)]
    return kit.pipe(name, pts, r, color, segs=segs, tone=0.03)


def trigger(name, y, z, color=STEEL_DARK):
    return kit.prism(name, [(y - 0.006, z + 0.012), (y + 0.004, z + 0.012),
                            (y + 0.008, z - 0.012), (y - 0.001, z - 0.014)],
                     lambda yy, zz: 0.0035, color, tone=0.02)


def hammer(name, y, z, color=STEEL_DARK):
    return kit.prism(name, [(y - 0.014, z), (y + 0.006, z), (y + 0.012, z + 0.018),
                            (y - 0.002, z + 0.024), (y - 0.016, z + 0.012)],
                     lambda yy, zz: 0.005, color, tone=0.05)


def grain(name, half, y0, y1, z0, z1, strips=4, side=1, color=WOOD_DARK):
    """Thin darker strips along a wooden stock face (faceted grain)."""
    parts = []
    for i in range(strips):
        z = lerp(z0, z1, (i + 0.5) / strips)
        parts.append(kit.box(name, (0.0018, y1 - y0, abs(z1 - z0) / strips * 0.26),
                             loc=(side * half, (y0 + y1) / 2, z), color=color, tone=0.0))
    return parts


def checker(name, side, hw, y0, y1, z0, z1, cols=4, rows=5, color=WOOD_DARK):
    """Small raised diamonds of a checkered grip panel."""
    parts = []
    for i in range(cols):
        for j in range(rows):
            y = lerp(y0, y1, (i + 0.5) / cols)
            z = lerp(z0, z1, (j + 0.5) / rows)
            parts.append(kit.box(name, (0.0015, 0.004, 0.004), loc=(side * hw, y, z),
                                 color=color, tone=0.12))
    return parts


def finalize(name, parts, icon_view, icon_rot=(0, 0, 0), margin=1.08):
    """Join, bake the face atlas, export the .glb, render previews + the 128 px icon."""
    obj = kit.join(parts, name)
    tris = kit.atlas(obj)
    kit.export_glb(os.path.join(kit.MODELS_DIR, "weapons", name + ".glb"), [obj])
    kit.render(os.path.join(SHOTS, name + "_front.png"), [obj], view=icon_view, size=1000, lens=50,
               margin=1.05)
    kit.render(os.path.join(SHOTS, name + "_detail.png"), [obj], view=(1.0, 0.45, 0.35), size=900,
               lens=70, margin=0.95)
    obj.rotation_euler = icon_rot
    bpy.context.view_layer.update()
    bpy.context.scene.render.film_transparent = True
    kit.render(os.path.join(kit.ROOT, "assets", "icons", name + ".png"), [obj], view=icon_view,
               size=128, lens=60, margin=margin)
    bpy.context.scene.render.film_transparent = False
    obj.rotation_euler = (0, 0, 0)
    dims = obj.dimensions
    print(f"{name.upper()}: {tris} tris  size=({dims.x:.3f}, {dims.y:.3f}, {dims.z:.3f}) m")
    return tris


# ---------------------------------------------------------------- revolver
def revolver():
    P = []
    hw = 0.015
    # wooden grip leaning back under the frame, with checkered panels and a brass cap.
    grip = [(-0.020, 0.012), (0.040, 0.010), (0.030, -0.055), (0.012, -0.105),
            (-0.052, -0.115), (-0.070, -0.050), (-0.055, 0.005)]
    P.append(kit.prism("grip", grip, lambda y, z: 0.016, WALNUT, bev=0.003, tone=0.08))
    for side in (-1, 1):
        P += checker("check", side, 0.0165, -0.040, 0.012, -0.082, -0.020)
        P.append(kit.cyl("medal", 0.0075, 0.004, loc=(side * 0.017, -0.022, -0.052),
                         rot=(0, PI / 2, 0), color=BRASS, segs=10, tone=0.04))
    P.append(kit.box("grip_cap", (0.033, 0.030, 0.010), loc=(0, -0.062, -0.110),
                     color=BLUED, bev=0.002, tone=0.05))
    # frame: lower frame, recoil shield, top strap and the barrel base.
    P.append(kit.box("frame_low", (0.028, 0.10, 0.026), loc=(0, 0.030, 0.014), color=BLUED,
                     bev=0.002, tone=0.06))
    P.append(kit.box("shield", (0.030, 0.020, 0.050), loc=(0, -0.008, 0.038), color=BLUED,
                     bev=0.002, tone=0.06))
    P.append(kit.box("top_strap", (0.024, 0.080, 0.008), loc=(0, 0.045, 0.066), color=BLUED,
                     tone=0.04))
    P.append(kit.box("frame_front", (0.028, 0.030, 0.050), loc=(0, 0.092, 0.040), color=BLUED,
                     bev=0.002, tone=0.05))
    P.append(kit.box("back_strap", (0.026, 0.014, 0.060), loc=(0, -0.058, 0.030), color=BLUED,
                     bev=0.002, tone=0.05))
    # six-shot cylinder with flutes, chamber mouths and the arbor pin.
    P.append(tube("cylinder", 0.015, 0.072, 0.023, 0.023, z=0.040, color=BLUED_HI, segs=16,
                  tone=0.05, steps=1))
    for k in range(6):
        a = 2 * PI * k / 6
        P.append(kit.cyl("flute", 0.0038, 0.050, loc=(0.0195 * math.cos(a), 0.0435,
                                                     0.040 + 0.0195 * math.sin(a)),
                         rot=(-PI / 2, 0, 0), color=GUN_BLACK, segs=6, tone=0.0))
        P.append(kit.cyl("chamber", 0.0042, 0.008, loc=(0.012 * math.cos(a), 0.074,
                                                       0.040 + 0.012 * math.sin(a)),
                         rot=(-PI / 2, 0, 0), color=GUN_BLACK, segs=8, tone=0.0))
    P.append(tube("arbor", 0.005, 0.105, 0.004, 0.004, z=0.040, color=STEEL, segs=8))
    P.append(ring("ratchet", 0.012, 0.010, 0.006, z=0.040, color=STEEL_DARK, segs=8))
    P.append(kit.box("crane", (0.008, 0.070, 0.014), loc=(0.017, 0.030, 0.022), color=STEEL,
                     tone=0.04))
    P.append(kit.box("latch", (0.006, 0.020, 0.010), loc=(0.018, -0.005, 0.030),
                     color=STEEL_LIGHT, tone=0.02))
    # barrel (two steps), muzzle crown, top rib, underlug and ejector rod.
    P.append(tube("barrel_back", 0.095, 0.190, 0.0125, 0.0110, z=0.045, color=BLUED, segs=16))
    P.append(tube("barrel", 0.188, 0.270, 0.0105, 0.0095, z=0.045, color=BLUED, segs=16))
    P.append(ring("crown", 0.268, 0.0118, 0.008, z=0.045, color=STEEL_LIGHT))
    P.append(tube("bore", 0.266, 0.272, 0.006, 0.006, z=0.045, color=GUN_BLACK, segs=12))
    P.append(kit.box("rib", (0.012, 0.180, 0.006), loc=(0, 0.185, 0.0555), color=BLUED, tone=0.04))
    for i in range(8):
        P.append(kit.box("rib_cut", (0.013, 0.004, 0.007), loc=(0, 0.110 + i * 0.020, 0.0555),
                         color=GUN_BLACK, tone=0.0))
    P.append(kit.box("lug", (0.018, 0.150, 0.016), loc=(0, 0.170, 0.028), color=BLUED, bev=0.002,
                     tone=0.05))
    P.append(tube("rod", 0.080, 0.245, 0.0045, 0.0045, z=0.024, color=STEEL, segs=10))
    P.append(ring("rod_head", 0.247, 0.0055, 0.010, z=0.024, color=STEEL_LIGHT))
    # sights, hammer and trigger group.
    P.append(kit.box("front_sight", (0.004, 0.012, 0.010), loc=(0, 0.250, 0.062),
                     color=STEEL_DARK, tone=0.02))
    for sx in (-1, 1):
        P.append(kit.box("rear_sight", (0.007, 0.010, 0.007), loc=(sx * 0.008, -0.002, 0.071),
                         color=GUN_BLACK, tone=0.02))
    P.append(hammer("hammer", -0.058, 0.050))
    P.append(kit.box("hammer_spur", (0.010, 0.012, 0.006), loc=(0, -0.070, 0.078),
                     color=STEEL_DARK, tone=0.04))
    for i in range(4):
        P.append(kit.box("spur_ridge", (0.011, 0.002, 0.002), loc=(0, -0.072, 0.076 - i * 0.002),
                         color=STEEL_LIGHT, tone=0.0))
    P.append(guard("guard", -0.035, 0.045, 0.005, -0.030))
    P.append(trigger("trigger", 0.010, -0.002))
    P.append(kit.cyl("guard_screw", 0.0035, 0.006, loc=(0, 0.043, -0.010), rot=(0, PI / 2, 0),
                     color=STEEL_LIGHT, segs=8, tone=0.0))
    for side in (-1, 1):
        P.append(bolt("screw", side, 0.020, 0.027, hw))
        P.append(bolt("screw2", side, 0.070, 0.030, hw, r=0.003))
        P.append(bolt("screw3", side, -0.040, 0.012, hw, r=0.0028))
        P.append(bolt("grip_screw", side, -0.030, -0.060, 0.016, r=0.0032, color=BRASS))
    return finalize("revolver", P, icon_view=(1.0, 0.05, 0.12), icon_rot=(math.radians(-10), 0, 0))


# ---------------------------------------------------------------- sawed-off
def sawed_off():
    P = []
    # wooden pistol grip and its cap.
    grip = [(-0.015, 0.005), (0.035, 0.000), (0.020, -0.100), (-0.045, -0.115), (-0.065, -0.040)]
    P.append(kit.prism("grip", grip, lambda y, z: 0.017, WALNUT, bev=0.003, tone=0.08))
    for side in (-1, 1):
        P += checker("check", side, 0.0175, -0.040, 0.010, -0.085, -0.020)
    P.append(kit.box("cap", (0.035, 0.034, 0.010), loc=(0, -0.056, -0.108), color=BLUED,
                     bev=0.002, tone=0.05))
    # receiver, hinge and top lever.
    P.append(kit.box("receiver", (0.050, 0.140, 0.050), loc=(0, 0.030, 0.025), color=BLUED,
                     bev=0.003, tone=0.06))
    P.append(kit.cyl("hinge", 0.009, 0.056, loc=(0, 0.078, 0.012), rot=(0, PI / 2, 0),
                     color=STEEL, segs=12, tone=0.04))
    P.append(kit.box("lever", (0.014, 0.050, 0.008), loc=(0, 0.010, 0.054), color=STEEL_LIGHT,
                     rot=(-0.12, 0, 0), tone=0.03))
    P.append(kit.box("lever_tip", (0.018, 0.012, 0.010), loc=(0, -0.014, 0.056),
                     color=STEEL_DARK, tone=0.03))
    # twin barrels, top and bottom ribs, muzzle crowns and dark bores.
    for sx in (-1, 1):
        P.append(tube("barrel", 0.085, 0.420, 0.0145, 0.0135, x=sx * 0.0145, z=0.035,
                      color=BLUED, segs=14))
        P.append(ring("crown", 0.418, 0.0152, 0.012, x=sx * 0.0145, z=0.035, color=STEEL_LIGHT))
        P.append(tube("bore", 0.416, 0.423, 0.0105, 0.0105, x=sx * 0.0145, z=0.035,
                      color=GUN_BLACK, segs=12))
    P.append(kit.box("rib_top", (0.032, 0.335, 0.006), loc=(0, 0.252, 0.049), color=BLUED,
                     tone=0.04))
    P.append(kit.box("rib_bottom", (0.032, 0.320, 0.005), loc=(0, 0.250, 0.021), color=BLUED,
                     tone=0.04))
    for sx in (-1, 1):
        P.append(ring("shell_rim", 0.088, 0.0150, 0.006, x=sx * 0.0145, z=0.035, color=BRASS,
                      segs=14))
    P.append(kit.box("barrel_lug", (0.040, 0.020, 0.030), loc=(0, 0.300, 0.034), color=STEEL,
                     bev=0.002, tone=0.05))
    # wooden forend under the barrels.
    P.append(kit.prism("forend", [(0.110, 0.030), (0.225, 0.030), (0.235, 0.010), (0.110, 0.008)],
                       lambda y, z: 0.022, WALNUT, bev=0.002, tone=0.07))
    for side in (-1, 1):
        P += grain("grain", 0.0225, 0.125, 0.215, 0.012, 0.028, strips=2, side=side)
    P.append(kit.box("forend_cap", (0.046, 0.010, 0.026), loc=(0, 0.235, 0.020), color=BLUED,
                     tone=0.04))
    P.append(kit.cyl("forend_screw", 0.004, 0.048, loc=(0, 0.170, 0.018), rot=(0, PI / 2, 0),
                     color=STEEL_LIGHT, segs=8, tone=0.0))
    # twin hammers and triggers.
    for sx in (-1, 1):
        h = hammer(f"hammer{sx}", -0.020, 0.048)
        h.location.x = sx * 0.010
        P.append(h)
        P.append(trigger(f"trigger{sx}", 0.005 + (0.012 if sx > 0 else 0.0), -0.002))
    P.append(guard("guard", -0.040, 0.048, 0.000, -0.038))
    P.append(kit.box("front_bead", (0.005, 0.008, 0.008), loc=(0, 0.405, 0.058), color=BRASS,
                     tone=0.04))
    P.append(kit.box("top_ridge", (0.020, 0.120, 0.004), loc=(0, 0.010, 0.053), color=BLUED_HI,
                     tone=0.04))
    for i in range(5):
        P.append(kit.box("ridge_cut", (0.021, 0.003, 0.005), loc=(0, -0.030 + i * 0.018, 0.053),
                         color=GUN_BLACK, tone=0.0))
    for side in (-1, 1):
        P.append(bolt("screw", side, 0.020, 0.020, 0.025))
        P.append(bolt("screw2", side, -0.010, 0.010, 0.025, r=0.003))
        P.append(bolt("hinge_screw", side, 0.078, 0.012, 0.028, r=0.005, color=STEEL_LIGHT))
        P.append(bolt("cap_screw", side, -0.056, -0.108, 0.017, r=0.003, color=BRASS))
    return finalize("sawed_off", P, icon_view=(1.0, 0.05, 0.15), icon_rot=(math.radians(-12), 0, 0))


# ---------------------------------------------------------------- lever carbine
def lever_carbine():
    P = []
    # wooden butt stock with a comb line and a steel butt plate.
    stock = [(-0.020, 0.020), (-0.100, 0.030), (-0.280, 0.042), (-0.360, 0.035),
             (-0.370, -0.055), (-0.300, -0.048), (-0.120, -0.044), (-0.020, -0.042)]
    P.append(kit.prism("stock", stock, lambda y, z: 0.020, WALNUT, bev=0.003, tone=0.08))
    for side in (-1, 1):
        P += grain("grain", 0.0205, -0.33, -0.06, -0.035, 0.032, strips=3, side=side)
    P.append(kit.box("butt_plate", (0.042, 0.014, 0.098), loc=(0, -0.372, -0.010),
                     color=BLUED, bev=0.003, tone=0.05))
    P.append(kit.box("cheek", (0.030, 0.140, 0.012), loc=(0, -0.230, 0.042), color=WALNUT_DARK,
                     tone=0.06))
    for side in (-1, 1):
        P += checker("wrist_check", side, 0.0205, -0.085, -0.025, -0.030, 0.005, cols=3, rows=4)
        P.append(bolt("butt_screw", side, -0.372, 0.020, 0.022, r=0.0035, color=STEEL_LIGHT))
    # steel receiver with side plates and screws.
    P.append(kit.box("receiver", (0.036, 0.160, 0.050), loc=(0, 0.060, 0.022), color=BLUED,
                     bev=0.003, tone=0.06))
    for side in (-1, 1):
        P.append(kit.box("plate", (0.003, 0.130, 0.036), loc=(side * 0.0195, 0.060, 0.022),
                         color=BLUED_HI, tone=0.05))
        P.append(bolt("screw", side, 0.010, 0.026, 0.021))
        P.append(bolt("screw2", side, 0.110, 0.026, 0.021, r=0.003))
        P.append(bolt("screw3", side, 0.060, 0.008, 0.021, r=0.0028))
        P.append(bolt("lever_screw", side, 0.030, -0.020, 0.019, r=0.0035, color=STEEL_LIGHT))
    P.append(kit.box("loading_gate", (0.004, 0.040, 0.022), loc=(0.020, 0.070, 0.010),
                     color=STEEL_DARK, tone=0.04))
    P.append(kit.box("eject_port", (0.004, 0.045, 0.016), loc=(0.019, 0.095, 0.034),
                     color=GUN_BLACK, tone=0.02))
    P.append(kit.box("hammer_screw", (0.038, 0.008, 0.008), loc=(0, -0.020, 0.040),
                     color=STEEL_LIGHT, tone=0.02))
    # hammer, lever loop and trigger.
    P.append(hammer("hammer", -0.032, 0.048))
    P.append(kit.pipe("lever", [(0, -0.030, -0.036), (0, 0.006, -0.052), (0, 0.055, -0.070),
                                (0, 0.095, -0.052), (0, 0.075, -0.030), (0, 0.030, -0.022)],
                      0.0045, STEEL_DARK, segs=6, tone=0.04))
    P.append(trigger("trigger", 0.010, -0.002))
    # barrel, magazine tube, wooden forend and bands.
    P.append(tube("barrel", 0.135, 0.620, 0.0115, 0.0090, z=0.030, color=BLUED, segs=14))
    P.append(ring("muzzle", 0.618, 0.0105, 0.010, z=0.030, color=STEEL_LIGHT))
    P.append(tube("bore", 0.616, 0.623, 0.0055, 0.0055, z=0.030, color=GUN_BLACK, segs=10))
    P.append(tube("mag_tube", 0.120, 0.580, 0.0075, 0.0075, z=0.006, color=BLUED_HI, segs=12))
    P.append(tube("mag_end", 0.578, 0.590, 0.0085, 0.0085, z=0.006, color=STEEL, segs=12))
    P.append(kit.prism("forend", [(0.180, 0.024), (0.340, 0.022), (0.340, -0.008), (0.180, -0.006)],
                       lambda y, z: 0.019, WALNUT, bev=0.002, tone=0.07))
    P.append(ring("band1", 0.200, 0.0125, 0.014, z=0.020, color=STEEL_DARK))
    P.append(ring("band2", 0.330, 0.0118, 0.014, z=0.020, color=STEEL_DARK))
    for side in (-1, 1):
        P.append(bolt("band1_screw", side, 0.200, 0.020, 0.0125, r=0.0028))
        P.append(bolt("band2_screw", side, 0.330, 0.020, 0.0118, r=0.0028))
    P.append(kit.box("forend_cap", (0.040, 0.012, 0.030), loc=(0, 0.340, 0.020), color=BLUED,
                     tone=0.04))
    P.append(kit.cyl("mag_cap", 0.0085, 0.012, loc=(0, 0.588, 0.006), rot=(-PI / 2, 0, 0),
                     color=STEEL, segs=12, tone=0.03))
    P.append(kit.box("front_sight", (0.005, 0.014, 0.012), loc=(0, 0.600, 0.042),
                     color=STEEL_DARK, tone=0.02))
    P.append(kit.box("sight_hood", (0.012, 0.018, 0.004), loc=(0, 0.600, 0.050),
                     color=BLUED, tone=0.03))
    P.append(kit.box("rear_sight", (0.020, 0.012, 0.007), loc=(0, 0.140, 0.045), color=GUN_BLACK,
                     tone=0.02))
    P.append(kit.box("sight_elevator", (0.016, 0.022, 0.005), loc=(0, 0.132, 0.041),
                     color=STEEL, tone=0.04))
    P.append(kit.cyl("sling_stud", 0.005, 0.016, loc=(0, -0.330, -0.062), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=8, tone=0.03))
    P.append(kit.pipe("sling_loop", [(0, -0.330, -0.070), (0, -0.318, -0.080),
                                     (0, -0.342, -0.080), (0, -0.330, -0.070)],
                      0.0028, STEEL_DARK, segs=5, tone=0.02))
    return finalize("lever_carbine", P, icon_view=(1.0, 0.05, 0.16),
                    icon_rot=(math.radians(-10), 0, 0))


# ---------------------------------------------------------------- bolt sniper
def bolt_sniper():
    P = []
    # wooden stock, raised cheek piece, pistol grip and rubber butt pad.
    stock = [(-0.060, 0.020), (-0.150, 0.032), (-0.320, 0.040), (-0.400, 0.030),
             (-0.410, -0.060), (-0.330, -0.052), (-0.160, -0.040), (-0.060, -0.035)]
    P.append(kit.prism("stock", stock, lambda y, z: 0.022, WALNUT, bev=0.003, tone=0.08))
    for side in (-1, 1):
        P += grain("grain", 0.0225, -0.36, -0.10, -0.040, 0.034, strips=3, side=side)
    P.append(kit.box("butt_pad", (0.044, 0.016, 0.086), loc=(0, -0.412, -0.016),
                     color=GUN_BLACK, bev=0.004, tone=0.04))
    P.append(kit.box("cheek_riser", (0.032, 0.150, 0.016), loc=(0, -0.240, 0.046),
                     color=LEATHER, tone=0.06))
    P.append(kit.prism("pistol_grip", [(-0.020, -0.005), (0.030, -0.010), (0.012, -0.098),
                                      (-0.040, -0.110), (-0.058, -0.040)],
                       lambda y, z: 0.016, WALNUT_DARK, bev=0.002, tone=0.07))
    # receiver, bolt with its handle, magazine box.
    P.append(kit.box("receiver", (0.038, 0.200, 0.046), loc=(0, 0.030, 0.034), color=BLUED,
                     bev=0.003, tone=0.06))
    P.append(tube("bolt_body", -0.060, 0.110, 0.008, 0.008, z=0.052, color=STEEL, segs=12))
    P.append(kit.cyl("bolt_handle", 0.006, 0.045, loc=(0.038, 0.020, 0.042), rot=(0, PI / 2, 0),
                     color=STEEL, segs=8, tone=0.04))
    P.append(kit.cyl("bolt_knob", 0.011, 0.018, loc=(0.062, 0.020, 0.042), rot=(0, PI / 2, 0),
                     color=STEEL_DARK, segs=10, bev=0.002, tone=0.05))
    P.append(kit.box("magazine", (0.030, 0.080, 0.022), loc=(0, 0.035, -0.006), color=BLUED,
                     tone=0.05))
    P.append(kit.box("bolt_slot", (0.004, 0.090, 0.008), loc=(0.019, 0.020, 0.050),
                     color=GUN_BLACK, tone=0.02))
    # long tapered barrel with a slotted muzzle brake.
    P.append(tube("barrel", 0.125, 0.760, 0.0125, 0.0090, z=0.035, color=BLUED, segs=14))
    P.append(tube("brake", 0.760, 0.800, 0.0140, 0.0135, z=0.035, color=STEEL_DARK, segs=12))
    for k in range(3):
        P.append(kit.box("brake_slot", (0.030, 0.006, 0.006), loc=(0, 0.768 + k * 0.011, 0.035),
                         color=GUN_BLACK, tone=0.0))
    P.append(tube("bore", 0.796, 0.803, 0.0055, 0.0055, z=0.035, color=GUN_BLACK, segs=10))
    # scope on two rings with bells and turrets.
    P.append(tube("scope", -0.010, 0.200, 0.014, 0.014, z=0.105, color=GUN_BLACK, segs=16))
    P.append(tube("scope_back", -0.040, -0.008, 0.021, 0.021, z=0.105, color=GUN_BLACK, segs=16))
    P.append(tube("scope_front", 0.198, 0.232, 0.022, 0.022, z=0.105, color=GUN_BLACK, segs=16))
    P.append(tube("lens_back", -0.042, -0.038, 0.017, 0.017, z=0.105, color=STEEL_LIGHT, segs=16))
    P.append(tube("lens_front", 0.230, 0.234, 0.018, 0.018, z=0.105, color=STEEL_LIGHT, segs=16))
    P.append(kit.cyl("turret_top", 0.010, 0.014, loc=(0, 0.095, 0.121), rot=(0, 0, 0),
                     color=STEEL_DARK, segs=10, tone=0.04))
    P.append(kit.cyl("turret_side", 0.009, 0.014, loc=(0.020, 0.095, 0.105), rot=(0, PI / 2, 0),
                     color=STEEL_DARK, segs=10, tone=0.04))
    P.append(kit.cyl("parallax_knob", 0.008, 0.012, loc=(-0.019, 0.095, 0.105), rot=(0, PI / 2, 0),
                     color=STEEL_DARK, segs=8, tone=0.04))
    P.append(ring("mag_ring", 0.120, 0.0145, 0.012, z=0.105, color=STEEL_DARK, segs=16))
    P.append(ring("focus_ring", -0.012, 0.0165, 0.014, z=0.105, color=STEEL_DARK, segs=16))
    for y in (0.020, 0.140):
        P.append(kit.box("scope_ring", (0.034, 0.016, 0.030), loc=(0, y, 0.085), color=STEEL_DARK,
                         tone=0.05))
        for side in (-1, 1):
            P.append(bolt("ring_screw", side, y, 0.093, 0.017, r=0.0028))
    # trigger guard, trigger, folded bipod.
    P.append(guard("guard", -0.055, 0.045, -0.010, -0.048))
    P.append(trigger("trigger", 0.005, -0.018))
    P.append(kit.box("mag_release", (0.010, 0.014, 0.006), loc=(0, 0.075, -0.018),
                     color=STEEL, tone=0.04))
    for sx in (-1, 1):
        P.append(kit.pipe("bipod", [(sx * 0.010, 0.560, 0.020), (sx * 0.020, 0.520, -0.010),
                                    (sx * 0.016, 0.510, -0.050)], 0.0035, STEEL_DARK, segs=6,
                          tone=0.03))
        P.append(kit.box("bipod_foot", (0.010, 0.014, 0.008), loc=(sx * 0.016, 0.508, -0.054),
                         color=GUN_BLACK, tone=0.02))
    P.append(kit.cyl("sling_stud", 0.005, 0.016, loc=(0, -0.360, -0.068), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=8, tone=0.03))
    P.append(kit.cyl("sling_stud_front", 0.005, 0.016, loc=(0, 0.480, 0.020), rot=(PI / 2, 0, 0),
                     color=STEEL_DARK, segs=8, tone=0.03))
    for side in (-1, 1):
        P += checker("grip_check", side, 0.0165, -0.035, 0.010, -0.075, -0.030, cols=3, rows=4)
        P.append(bolt("action_screw", side, 0.035, 0.020, 0.019, r=0.0035))
        P.append(bolt("stock_screw", side, -0.300, -0.020, 0.022, r=0.0032, color=BRASS))
    return finalize("bolt_sniper", P, icon_view=(1.0, 0.05, 0.16),
                    icon_rot=(math.radians(-10), 0, 0))


# ---------------------------------------------------------------- flare gun
def flare_gun():
    P = []
    # chunky painted grip with a dark panel and a lanyard ring.
    grip = [(-0.020, 0.010), (0.035, 0.008), (0.022, -0.092), (-0.040, -0.105), (-0.062, -0.035)]
    P.append(kit.prism("grip", grip, lambda y, z: 0.018, RED_PAINT, bev=0.003, tone=0.08))
    for side in (-1, 1):
        panel = kit.prism("panel", [(-0.010, -0.005), (0.025, -0.008), (0.012, -0.080),
                                    (-0.032, -0.090), (-0.048, -0.030)],
                          lambda y, z: 0.001, RED_DARK, tone=0.06)
        panel.location.x = side * 0.0185
        P.append(panel)
        P += checker("check", side, 0.0195, -0.040, 0.015, -0.075, -0.015, cols=3, rows=4,
                     color=RED_DARK)
    P.append(kit.cyl("lanyard", 0.0035, 0.012, loc=(0, -0.055, -0.100), rot=(0, PI / 2, 0),
                     color=STEEL_DARK, segs=6, tone=0.02))
    P.append(kit.pipe("lanyard_loop", [(0, -0.055, -0.104), (0, -0.045, -0.116),
                                       (0, -0.065, -0.116), (0, -0.055, -0.104)],
                      0.0025, STEEL, segs=5, tone=0.02))
    # steel frame, hinge, hammer and a side latch.
    P.append(kit.box("frame", (0.040, 0.110, 0.048), loc=(0, 0.020, 0.026), color=STEEL_DARK,
                     bev=0.003, tone=0.06))
    P.append(kit.box("breach", (0.036, 0.020, 0.050), loc=(0, 0.075, 0.030), color=STEEL,
                     bev=0.002, tone=0.05))
    P.append(kit.cyl("hinge", 0.010, 0.046, loc=(0, 0.068, 0.006), rot=(0, PI / 2, 0),
                     color=STEEL_LIGHT, segs=12, tone=0.04))
    P.append(hammer("hammer", -0.020, 0.052, color=STEEL_DARK))
    P.append(kit.box("hammer_spur", (0.012, 0.014, 0.006), loc=(0, -0.034, 0.080),
                     color=STEEL, tone=0.03))
    P.append(kit.box("latch", (0.006, 0.030, 0.014), loc=(0.021, 0.045, 0.040), color=STEEL_LIGHT,
                     tone=0.03))
    P.append(kit.box("latch_thumb", (0.010, 0.016, 0.008), loc=(0.024, 0.030, 0.043),
                     color=STEEL_DARK, tone=0.03))
    # fat octagonal flare barrel with a wide bore, orange band and front sight.
    P.append(tube("barrel", 0.060, 0.205, 0.026, 0.024, z=0.032, color=STEEL_DARK, segs=10,
                  tone=0.06))
    P.append(ring("band", 0.145, 0.0265, 0.016, z=0.032, color=ORANGE, segs=10, tone=0.05))
    P.append(kit.box("barrel_rib", (0.008, 0.130, 0.004), loc=(0, 0.135, 0.056),
                     color=STEEL, tone=0.03))
    P.append(kit.box("barrel_lug", (0.030, 0.024, 0.014), loc=(0, 0.110, 0.008),
                     color=STEEL_DARK, tone=0.04))
    P.append(ring("muzzle", 0.202, 0.0255, 0.010, z=0.032, color=STEEL_LIGHT, segs=10))
    P.append(tube("bore", 0.198, 0.208, 0.0185, 0.0185, z=0.032, color=GUN_BLACK, segs=12))
    P.append(tube("breech_face", 0.056, 0.062, 0.020, 0.020, z=0.032, color=BRASS, segs=12))
    P.append(ring("shell_rim", 0.058, 0.0215, 0.005, z=0.032, color=BRASS, segs=12))
    P.append(kit.box("front_sight", (0.005, 0.010, 0.010), loc=(0, 0.195, 0.061),
                     color=STEEL_LIGHT, tone=0.02))
    P.append(guard("guard", -0.030, 0.048, 0.000, -0.032, r=0.005))
    P.append(trigger("trigger", 0.012, -0.004))
    for side in (-1, 1):
        P.append(bolt("screw", side, 0.010, 0.030, 0.020))
        P.append(bolt("hinge_screw", side, 0.068, 0.006, 0.023, r=0.005, color=STEEL_LIGHT))
    return finalize("flare_gun", P, icon_view=(1.0, 0.05, 0.14),
                    icon_rot=(math.radians(-12), 0, 0))


BUILDERS = {
    "revolver": revolver,
    "sawed_off": sawed_off,
    "lever_carbine": lever_carbine,
    "bolt_sniper": bolt_sniper,
    "flare_gun": flare_gun,
}


def main():
    argv = sys.argv
    wanted = argv[argv.index("--") + 1:] if "--" in argv else []
    wanted = [w for w in wanted if w in BUILDERS] or list(BUILDERS)
    kit.reset()
    total = 0
    for name in wanted:
        total += BUILDERS[name]()
    print(f"V10A GUNS: {total} tris in {len(wanted)} models")


if __name__ == "__main__":
    main()
