"""Night stalker details on top of the zombie body (R61-06).

A thin, long-coated figure: raised dark collar, a hood over the crown, deep sunken eye sockets and
a long coat to the knees. Painted with palette colours only. The glowing eyes are NOT modelled
here: they are a separate self-lit mesh built in Rust (rotland/src/zombies/stalker_eyes.rs) at the
spots this file prints as `STALKER_EYES` during the build.
"""

# Scale applied to the whole body by humanoid.finalize (width, depth, height).
# build_characters.py uses this same dict for the zombie_stalker look (art choice, not a game number).
PROPORTIONS = {"width": 0.70, "depth": 1.00, "height": 1.12}
# Eye glow spot: just in front of the sclera (sclera front is at fy + 0.094 in _head).
EYE_X = 0.036
EYE_FRONT_Y = 0.096
EYE_Z = 0.125


def add_stalker_details(mb, look, lm):
    """Adds the stalker body details to MeshBuilder `mb` (called from zombie_details.add)."""
    coat = look["pants"]
    _sunken_sockets(mb, lm)
    _raised_collar(mb, lm, coat)
    _hood(mb, lm, coat)
    _long_coat(mb, lm, coat)
    _print_eye_spots(lm)


def _sunken_sockets(mb, lm):
    """Deep dark hollows round the eyes: they sit back in the face, so the eyes look sunk."""
    h, f = lm["head_z"], lm["fy"]
    for s in (1, -1):
        mb.add_ellipsoid((s * EYE_X, f + 0.078, h + EYE_Z - 0.005), (0.027, 0.012, 0.022),
                         "bark_dark", "head", segs=8, rings=4)
    # Gaunt cheek hollows under the sockets
    for s in (1, -1):
        mb.add_ellipsoid((s * 0.050, f + 0.070, h + 0.060), (0.020, 0.010, 0.026),
                         "bark_dark", "head", segs=6, rings=3)


def _raised_collar(mb, lm, coat):
    """A stiff coat collar standing up round the neck, closed at the front."""
    nz, ny = lm["neck_z"], lm["ny"]
    mb.add_loft([((0, ny, nz - 0.040), 0.074, 0.068),
                 ((0, ny + 0.004, nz + 0.030), 0.080, 0.074),
                 ((0, ny + 0.010, nz + 0.072), 0.084, 0.076)], coat, "neck", segs=8)


def _hood(mb, lm, coat):
    """A dark hood hugging the crown and the back of the head (about 1.2 cm off the skull, see
    humanoid_body._HEAD); the brow, face and eyes stay open."""
    h, f = lm["head_z"], lm["fy"]
    mb.add_loft([((0, f - 0.004, h + 0.150), 0.104, 0.108),
                 ((0, f - 0.008, h + 0.200), 0.094, 0.100),
                 ((0, f - 0.010, h + 0.236), 0.068, 0.076)], coat, "head", segs=10)


def _long_coat(mb, lm, coat):
    """Long dark coat from the waist to below the knees, tapering towards the hem."""
    hz, hy = lm["hips_z"], lm["hy"]
    mb.add_loft([((0, hy, hz + 0.040), 0.160, 0.100),
                 ((0, hy, hz - 0.100), 0.150, 0.095),
                 ((0, hy, hz - 0.360), 0.120, 0.080),
                 ((0, hy, hz - 0.540), 0.100, 0.070)], coat, "hips", segs=10)


def _print_eye_spots(lm):
    """Prints the two eye glow centres in exported glTF model space (Y up, metres).

    Blender (x, y, z) after the body scale becomes glTF (x, z, -y) with export_yup.
    """
    h, f = lm["head_z"], lm["fy"]
    spots = []
    for s in (1, -1):
        x = s * EYE_X * PROPORTIONS["width"]
        y = (f + EYE_FRONT_Y) * PROPORTIONS["depth"]
        z = (h + EYE_Z) * PROPORTIONS["height"]
        spots.extend((x, z, -y))
    print("STALKER_EYES " + " ".join(f"{v:.4f}" for v in spots))
