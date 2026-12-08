"""Quick previews of the HQ player body on the real armature (no clip export).

Run: flock /tmp/rotland-blender.lock blender -b --python tools/blender/hq/preview_human.py
Writes docs/screenshots/hq/player_*.png
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "characters"))
sys.path.insert(0, os.path.join(HERE, ".."))
import bpy  # noqa: E402
import kit  # noqa: E402
import human  # noqa: E402
import humanoid  # noqa: E402

SHOTS = os.path.join(kit.ROOT, "docs", "screenshots", "hq")


def main():
    kit.reset()
    arm = humanoid.create_armature("human_player")
    body = human.build_body({}, humanoid.arm_points, name="human_player")
    body.parent = arm
    mod = body.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    print("HQ PLAYER tris", kit.tri_count(body), "groups", len(body.vertex_groups))
    R = lambda n, **k: kit.render(os.path.join(SHOTS, f"player_{n}.png"), [body], **k)
    R("front", view=(0.0, 1.0, 0.08), size=900, lens=60, margin=0.95)
    R("side", view=(1.0, 0.0, 0.08), size=900, lens=60, margin=0.95)
    R("back", view=(0.15, -1.0, 0.1), size=900, lens=60, margin=0.95)
    R("q34", view=(0.7, 1.0, 0.2), size=900, lens=60, margin=0.95)
    R("face", view=(0.0, 1.0, 0.05), size=700, lens=80, target=((0, 0.02, 1.68), 0.16))
    R("face34", view=(0.8, 1.0, 0.1), size=700, lens=80, target=((0, 0.02, 1.68), 0.17))
    R("hand", view=(0.3, 1.0, 0.6), size=700, lens=80, target=((0.70, 0.0, 1.12), 0.14))
    R("boot", view=(0.6, 1.0, 0.25), size=700, lens=80, target=((0.10, 0.04, 0.16), 0.22))


main()
