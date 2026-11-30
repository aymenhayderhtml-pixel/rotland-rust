"""Four close, bright previews per boat: 3/4 front (bow side), 3/4 back (stern side), side and top.
The camera is set so the boat fills the frame. Previews go to common.PREVIEW_DIR as <name>_<view>.png.
Not part of the export; used by the R50 boat builds.
"""
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import bpy  # noqa: E402
from mathutils import Vector  # noqa: E402
import common  # noqa: E402

VIEWS = (("34front", (0.7, 0.7, 0.55)), ("34back", (-0.7, -0.7, 0.55)),
         ("side", (1.0, 0.0, 0.12)), ("top", (0.0, -0.01, 1.0)))
SIZE = 448
HALF_FOV = math.radians(20.0)
MARGIN = 1.10  # the largest extent fills about 90 % of the frame
BRIGHT_WORLD = 0.95  # a light background so the palette colours read clearly


def _clear_camera_and_sun():
    for old in ("PreviewCamera", "PreviewSun"):
        if old in bpy.data.objects:
            bpy.data.objects.remove(bpy.data.objects[old], do_unlink=True)


def _place_camera(scene, center, half, direction):
    cam_data = bpy.data.cameras.new("PreviewCamera")
    cam_data.angle = 2 * HALF_FOV
    cam = bpy.data.objects.new("PreviewCamera", cam_data)
    scene.collection.objects.link(cam)
    d = direction.normalized()
    cam.location = center + d * (half * MARGIN / math.tan(HALF_FOV))
    cam.rotation_euler = (center - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    sun_data = bpy.data.lights.new("PreviewSun", "SUN")
    sun_data.energy = 3.5
    sun = bpy.data.objects.new("PreviewSun", sun_data)
    scene.collection.objects.link(sun)
    sun.rotation_euler = (math.radians(50), 0.0, math.radians(-30))


def render_views(name, obj):
    """Renders the four views of `obj` (an exported, palette-textured object) as PNG files."""
    os.makedirs(common.PREVIEW_DIR, exist_ok=True)
    corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
    lo = Vector((min(c.x for c in corners), min(c.y for c in corners), min(c.z for c in corners)))
    hi = Vector((max(c.x for c in corners), max(c.y for c in corners), max(c.z for c in corners)))
    center = (lo + hi) / 2
    half = max(hi - lo) / 2  # the longest side: the boat is 4 to 6 m long
    scene = bpy.context.scene
    common._setup_workbench(scene)
    scene.display.shading.light = "STUDIO"
    world = bpy.data.worlds.new("BoatPreviewWorld")
    world.use_nodes = False
    world.color = (BRIGHT_WORLD, BRIGHT_WORLD, BRIGHT_WORLD)
    scene.world = world
    scene.render.resolution_x = SIZE
    scene.render.resolution_y = SIZE
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "Standard"
    for view, direction in VIEWS:
        path = os.path.join(common.PREVIEW_DIR, f"{name}_{view}.png")
        if os.path.exists(path):
            os.remove(path)
        _clear_camera_and_sun()
        dir_vec = Vector(direction)
        if view == "top":
            dir_vec = Vector((0.0, -0.02, 1.0))  # straight down, tilted a hair to keep the camera upright
        _place_camera(scene, center, half, dir_vec)
        scene.render.filepath = path
        bpy.ops.render.render(write_still=True)
        if not os.path.exists(path):
            raise RuntimeError(f"preview {path} was not written")
        print(f"boat preview {name} {view} -> {path}")
    _clear_camera_and_sun()


def render_edge(name, obj, half):
    """A close top view of the starboard edge at mid length (the rails, fenders and bands), as <name>_edge.png."""
    os.makedirs(common.PREVIEW_DIR, exist_ok=True)
    corners = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
    lo = Vector((min(c.x for c in corners), min(c.y for c in corners), min(c.z for c in corners)))
    hi = Vector((max(c.x for c in corners), max(c.y for c in corners), max(c.z for c in corners)))
    target = Vector((hi.x - 0.25, (lo.y + hi.y) / 2, hi.z))
    scene = bpy.context.scene
    common._setup_workbench(scene)
    scene.display.shading.light = "STUDIO"
    scene.render.resolution_x = SIZE
    scene.render.resolution_y = SIZE
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "Standard"
    path = os.path.join(common.PREVIEW_DIR, f"{name}_edge.png")
    if os.path.exists(path):
        os.remove(path)
    _clear_camera_and_sun()
    _place_camera(scene, target, half, Vector((0.0, -0.02, 1.0)))
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    _clear_camera_and_sun()
    if not os.path.exists(path):
        raise RuntimeError(f"edge preview {path} was not written")
    print(f"boat preview {name} edge -> {path}")
