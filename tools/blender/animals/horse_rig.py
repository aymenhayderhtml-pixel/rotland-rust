"""Horse armature (R51-01). Keeps the 23 animal contract bones plus `saddle` on `spine`.

Facing: +Y in Blender (-Z in Godot). Right is +X, left (`_L`) is -X, up is +Z.
Withers sit around z = 1.50 m, saddle hollow around z = 1.41 m, head top around 1.86 m.
Bone rolls follow docs/ANIMAL_CONTRACT.md:
- `root`, `ear_*`, and leg bones use roll (0, 1, 0) so +X rotation swings forward.
- `hips`, `spine`, `chest`, `saddle`, `neck`, `head`, `jaw`, `tail_*` use roll (0, 0, 1).
"""
import bpy
from mathutils import Vector

# (name, parent, head, tail) — parents precede children.
BODY_BONES = [
    ("root", None, (0.0, 0.0, 0.0), (0.0, 0.0, 0.15)),
    ("hips", "root", (0.0, -0.58, 1.26), (0.0, -0.22, 1.26)),
    ("spine", "hips", (0.0, -0.22, 1.26), (0.0, 0.14, 1.24)),
    ("chest", "spine", (0.0, 0.14, 1.24), (0.0, 0.42, 1.26)),
    ("saddle", "spine", (0.0, -0.02, 1.46), (0.0, 0.12, 1.46)),
    ("neck", "chest", (0.0, 0.40, 1.26), (0.0, 0.80, 1.70)),
    ("head", "neck", (0.0, 0.80, 1.70), (0.0, 1.18, 1.36)),
    ("jaw", "head", (0.0, 0.85, 1.59), (0.0, 1.14, 1.33)),
    ("ear_L", "head", (-0.062, 0.77, 1.74), (-0.080, 0.79, 1.87)),
    ("ear_R", "head", (0.062, 0.77, 1.74), (0.080, 0.79, 1.87)),
    ("tail_1", "hips", (0.0, -0.84, 1.36), (0.0, -0.99, 1.25)),
    ("tail_2", "tail_1", (0.0, -0.99, 1.25), (0.0, -1.07, 0.68)),
]

# Leg joint stations (x, y, z) for each leg, keeping visible equine hock angulation on hind legs.
LEG_SPECS = {
    "FL": {
        "parent": "chest",
        "top": (-0.160, 0.37, 1.00),
        "knee": (-0.160, 0.38, 0.50),
        "fetlock": (-0.160, 0.37, 0.14),
        "hoof": (-0.160, 0.44, 0.00),
    },
    "FR": {
        "parent": "chest",
        "top": (0.160, 0.37, 1.00),
        "knee": (0.160, 0.38, 0.50),
        "fetlock": (0.160, 0.37, 0.14),
        "hoof": (0.160, 0.44, 0.00),
    },
    "BL": {
        "parent": "hips",
        "top": (-0.175, -0.58, 1.14),
        "knee": (-0.175, -0.82, 0.54),   # hock roughly under point of buttock
        "fetlock": (-0.175, -0.80, 0.14), # close to vertical hind cannon
        "hoof": (-0.175, -0.75, 0.00),
    },
    "BR": {
        "parent": "hips",
        "top": (0.175, -0.58, 1.14),
        "knee": (0.175, -0.82, 0.54),
        "fetlock": (0.175, -0.80, 0.14),
        "hoof": (0.175, -0.75, 0.00),
    },
}

LEG_NAMES = ("FL", "FR", "BL", "BR")


def _roll(bone_name):
    if bone_name.startswith(("upper_", "lower_", "paw_", "ear_")) or bone_name == "root":
        return (0.0, 1.0, 0.0)
    return (0.0, 0.0, 1.0)


def create_armature(name):
    """Create the horse armature in standing rest pose."""
    arm_data = bpy.data.armatures.new(name + "_armature")
    arm_obj = bpy.data.objects.new(name + "_armature", arm_data)
    bpy.context.scene.collection.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")
    eb = arm_data.edit_bones

    for bone_name, parent, head, tail in BODY_BONES:
        bone = eb.new(bone_name)
        if parent:
            bone.parent = eb[parent]
        bone.head = head
        bone.tail = tail
        bone.align_roll(Vector(_roll(bone_name)))

    for leg in LEG_NAMES:
        spec = LEG_SPECS[leg]
        upper = eb.new(f"upper_{leg}")
        upper.parent = eb[spec["parent"]]
        upper.head = spec["top"]
        upper.tail = spec["knee"]
        upper.align_roll(Vector(_roll(upper.name)))

        lower = eb.new(f"lower_{leg}")
        lower.parent = upper
        lower.head = spec["knee"]
        lower.tail = spec["fetlock"]
        lower.align_roll(Vector(_roll(lower.name)))

        paw = eb.new(f"paw_{leg}")
        paw.parent = lower
        paw.head = spec["fetlock"]
        paw.tail = spec["hoof"]
        paw.align_roll(Vector(_roll(paw.name)))

    bpy.ops.object.mode_set(mode="OBJECT")
    return arm_obj


def expected_bone_names():
    """All 24 expected bone names (23 contract bones + saddle)."""
    names = [b[0] for b in BODY_BONES]
    for leg in LEG_NAMES:
        names.extend([f"upper_{leg}", f"lower_{leg}", f"paw_{leg}"])
    return names
