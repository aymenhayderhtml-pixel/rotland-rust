"""The rest-pose bay horse, sampled for the saddle (R52-03 rework).

Saddle-local metres: origin = the `saddle` joint (horse_rig.py:18), X right, Y forward, Z up.
`Horse` builds the real horse mesh (horse_mesh.build_mesh, the same mesh horse_bay.glb is exported from)
and answers ray queries on it. Local = horse - JOINT.
"""
import math

import bmesh
import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import horse_mesh
import horse_rig

JOINT = Vector((0.0, -0.02, 1.46))  # horse_rig.py:18 saddle head, horse space
OFF = 0.009  # new: DECISIONS 2026-12-02 (R52-03: surfaces 0.9 cm off the coat, inside the 0-2 cm rule)
DOWN = Vector((0.0, 0.0, -1.0))


def to_horse(p):
    return Vector(p) + JOINT


def to_local(p):
    return Vector(p) - JOINT


class Horse:
    def __init__(self, coat="bay"):
        arm = horse_rig.create_armature("horse_" + coat)
        self.obj, _, _ = horse_mesh.build_mesh(arm, "horse_" + coat, coat)
        self.bm = bmesh.new()
        self.bm.from_mesh(self.obj.data)
        bmesh.ops.triangulate(self.bm, faces=list(self.bm.faces))
        self.bm.normal_update()
        self.bvh = BVHTree.FromBMesh(self.bm)

    def top_local(self, x, y):
        """Local (point, normal) of the topmost coat at (x, y), or None."""
        hp = to_horse((x, y, 0.0))
        hit = self.bvh.ray_cast(Vector((hp.x, hp.y, 3.0)), DOWN)
        if hit[0] is None:
            return None
        return to_local(hit[0]), hit[1]

    def top_z(self, x, y):
        hit = self.top_local(x, y)
        return hit[0].z if hit else None

    def side_x(self, y, z, sign):
        """Local x of the outer coat on side `sign` (+1 right, -1 left) at (y, z), seen from outside."""
        hp = to_horse((0.0, y, z))
        origin = Vector((sign * 0.8, hp.y, hp.z))
        hit = self.bvh.ray_cast(origin, Vector((-sign, 0.0, 0.0)))
        if hit[0] is None:
            return None
        return to_local(hit[0]).x, hit[1]

    def cross_section(self, center, angles_deg, offset):
        """Coat points around `center` (local, in the xz plane): ray out at each angle, pushed off by `offset`."""
        out = []
        c = to_horse(center)
        for deg in angles_deg:
            a = math.radians(deg)
            d = Vector((math.cos(a), 0.0, math.sin(a)))
            hit = self.bvh.ray_cast(c, d)
            if hit[0] is None:
                continue
            out.append(to_local(hit[0] + hit[1] * offset))
        return out

    def faces_local(self):
        """Yields (face, centroid_local) for every horse triangle."""
        for f in self.bm.faces:
            yield f, to_local(f.calc_center_median())

    def delete(self):
        bpy.data.objects.remove(self.obj, do_unlink=True)
        self.bm.free()
