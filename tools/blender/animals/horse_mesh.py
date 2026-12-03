"""Detailed low-poly horse mesh (R51-01).

Every part is rigidly skinned (weight 1.0) to exactly one bone.
- Torso joins (`hips<->spine`, `spine<->chest`) use exact axial cross-sections at the joint plane
  and deep inner overlap sleeves (+/-0.14 m) so rest and +/-15 deg bends stay seamless.
- Chest breast swellings and groove are sculpted directly on the chest mesh surface (no knobs).
- Eyes sit in shallow orbital sockets under brow ridges with flat highlights; nostrils sit flush
  behind slightly raised rims.
- Continuous mane on `neck` overlaps >30% at the root, hugs within 2 cm of the neck, and ends in
  varied hair-like tips.
- `dapple` adds >=50 varied 4-9 cm grey dapple spots (<=4 tris each, no white) on rump/barrel/shoulder.
"""

import bmesh
import common  # noqa: E402
from horse_mesh_head import _make_head_and_neck
from horse_mesh_legs import _make_leg_parts
from horse_mesh_spots import DAPPLE_SEED  # noqa: F401 (kept importable from horse_mesh)
from horse_mesh_torso import _make_torso_and_tail


COATS = {
    "bay": {
        "body": "horse_brown",
        "shade": "leather",
        "mane": "tire_black",
        "points": "tire_black",
        "hoof": "tire_black",
        "muzzle": "horse_dark",
        "marking": "white",
        "ear_inner": "dog_cream",
        "eye": "tire_black",
        "eyelid": "horse_brown",
        "socks": {"FR": 0.25, "BL": 0.28},
        "blaze": "star_blaze",
        "dapple": False,
    },
    "chestnut": {
        "body": "rust",
        "shade": "horse_brown",
        "mane": "leaf_orange",
        "points": "rust",
        "hoof": "bark_dark",
        "muzzle": "horse_brown",
        "marking": "white",
        "ear_inner": "dog_cream",
        "eye": "tire_black",
        "eyelid": "rust",
        "socks": {"FL": 0.25, "BL": 0.28, "BR": 0.28},
        "blaze": "full_blaze",
        "dapple": False,
    },
    "black": {
        "body": "horse_dark",
        "shade": "tire_black",
        "mane": "hair_dark",
        "points": "tire_black",
        "hoof": "shoe_dark",
        "muzzle": "horse_dark",
        "marking": "white",
        "ear_inner": "rock_dark",
        "eye": "tire_black",
        "eyelid": "rock_dark",
        "socks": {},
        "blaze": "star_snip",
        "dapple": False,
    },
    "dapple": {
        "body": "rock_light",
        "shade": "concrete_grey",
        "mane": "white",
        "points": "concrete_grey",
        "hoof": "rock_dark",
        "muzzle": "concrete_grey",
        "marking": "white",
        "ear_inner": "concrete_grey",
        "eye": "tire_black",
        "eyelid": "rock_light",
        "socks": {},
        "blaze": "full_blaze",
        "dapple": True,
    },
}


def build_mesh(arm_obj, name, coat_name):
    """Build the skinned horse mesh parented to `arm_obj`."""
    coat = COATS[coat_name]
    torso_parts, s1 = _make_torso_and_tail(coat)
    head_parts, s2 = _make_head_and_neck(coat)
    leg_parts, s3 = _make_leg_parts(coat)
    parts = torso_parts + head_parts + leg_parts
    total_spots = s1 + s2 + s3

    ranges = []
    start = 0
    for bone, bm in parts:
        count = len(bm.verts)
        ranges.append((bone, start, start + count))
        start += count

    combined = common.combine([bm for _, bm in parts])
    bmesh.ops.triangulate(combined, faces=list(combined.faces))
    mesh_obj = common.object_from_bm(combined, name)
    mesh_obj.parent = arm_obj

    for bone, v0, v1 in ranges:
        group = mesh_obj.vertex_groups.get(bone) or mesh_obj.vertex_groups.new(name=bone)
        group.add(list(range(v0, v1)), 1.0, "REPLACE")

    mod = mesh_obj.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = arm_obj
    return mesh_obj, len(parts), total_spots


def triangle_count(mesh_obj):
    return len(mesh_obj.data.polygons)
