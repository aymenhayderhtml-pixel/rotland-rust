"""Icon mesh for the saddle item: the same parts as assets/models/animals/horse_saddle.glb (R52-03).

The saddle is fitted to the bay horse, so the horse is built, the parts are copied out, and the horse
is deleted again. Only the saddle bmeshes are returned. Used by item_meshes.BUILDERS["saddle"].
"""
import os
import sys

ANIMALS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "animals")
sys.path.insert(0, ANIMALS)

from saddle_horse import Horse  # noqa: E402
from saddle_mesh import build_parts  # noqa: E402


def saddle():
    horse = Horse()
    parts = build_parts(horse)
    horse.delete()
    return [bm for _, bm in parts]
