"""Model picture sheets (R72): 4 angles, triangle count, height in metres, a dot at the origin.

Run one group of models per Blender process (no window, nothing is saved in the repo):
  blender -b --factory-startup --python tools/blender/model_sheet.py -- <list.txt> <out_dir>
<list.txt> has one .glb path per line. For each model the script writes
  <out_dir>/<name>_<angle>.png  (angles: front, right, back, left; 1 per 90 degrees)
  <out_dir>/<name>.json         {"name", "path", "triangles", "height_m", "size_m": [x, y, z]}
tools/model_sheets.sh runs this for every group and tools/model_sheet.py packs the pictures.
"""
import json
import math
import os
import sys

import bpy
from mathutils import Vector

PIC_SIZE = 256
BACKGROUND = (0.80, 0.82, 0.84)  # light grey picture background
ANGLES = [("front", 0.0), ("right", 90.0), ("back", 180.0), ("left", 270.0)]
CAM_ELEVATION_DEG = 18.0
CAM_FOV_DEG = 35.0
FRAME_FILL = 1.0  # room around the model, 1.0 = touching the edge
DOT_RADIUS_FRACTION = 0.035  # origin dot size as a share of the model's largest side


def script_args():
    if "--" not in sys.argv:
        raise SystemExit("usage: blender -b --python model_sheet.py -- <list.txt> <out_dir>")
    tail = sys.argv[sys.argv.index("--") + 1 :]
    if len(tail) != 2:
        raise SystemExit("model_sheet: need <list.txt> and <out_dir>")
    with open(tail[0], encoding="utf-8") as f:
        paths = [line.strip() for line in f if line.strip()]
    return paths, tail[1]


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    shading = scene.display.shading
    shading.light = "STUDIO"
    shading.color_type = "TEXTURE"  # R73: the palette is an image texture, not a flat colour
    shading.show_object_outline = False
    shading.background_type = "VIEWPORT"
    shading.background_color = BACKGROUND
    scene.render.resolution_x = PIC_SIZE
    scene.render.resolution_y = PIC_SIZE
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"
    world = bpy.data.worlds.new("sheet_world")
    world.use_nodes = True
    background = world.node_tree.nodes.get("Background")
    if background is not None:
        background.inputs["Color"].default_value = (*BACKGROUND, 1.0)
        background.inputs["Strength"].default_value = 1.0
    scene.world = world
    return scene


def import_glb(path):
    bpy.ops.import_scene.gltf(filepath=path)
    return imported_meshes_after_import()


def imported_meshes_after_import():
    bpy.context.view_layer.update()
    meshes = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    copy_base_colours(meshes)
    return meshes


def copy_base_colours(meshes):
    """R73: the Workbench view shows each material's viewport colour, which the glTF import leaves grey.
    Copy the Principled base colour into it so the sheets show the model's real colours."""
    for obj in meshes:
        for slot in obj.material_slots:
            mat = slot.material
            if mat is None:
                continue
            colour = (0.8, 0.8, 0.8)
            if mat.use_nodes and mat.node_tree is not None:
                for node in mat.node_tree.nodes:
                    if node.type == "BSDF_PRINCIPLED":
                        c = node.inputs["Base Color"].default_value
                        colour = (c[0], c[1], c[2])
                        break
            mat.diffuse_color = (colour[0], colour[1], colour[2], 1.0)


def model_stats(meshes):
    """Triangle count (polygons split into triangles), world bounding box and height."""
    tris = 0
    lo = Vector((math.inf, math.inf, math.inf))
    hi = Vector((-math.inf, -math.inf, -math.inf))
    for obj in meshes:
        mesh = obj.data
        tris += sum(max(len(p.vertices) - 2, 0) for p in mesh.polygons)
        for corner in obj.bound_box:
            world = obj.matrix_world @ Vector(corner)
            lo = Vector((min(lo.x, world.x), min(lo.y, world.y), min(lo.z, world.z)))
            hi = Vector((max(hi.x, world.x), max(hi.y, world.y), max(hi.z, world.z)))
    size = hi - lo
    return tris, lo, hi, size


def add_origin_dot(radius):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=radius, segments=12, ring_count=6, location=(0, 0, 0))
    dot = bpy.context.active_object
    mat = bpy.data.materials.new("origin_dot")
    mat.diffuse_color = (1.0, 0.0, 0.0, 1.0)
    mat.use_nodes = True
    shader = mat.node_tree.nodes.get("Principled BSDF")
    if shader is not None:
        shader.inputs["Base Color"].default_value = (1.0, 0.0, 0.0, 1.0)
        shader.inputs["Emission Color"].default_value = (1.0, 0.0, 0.0, 1.0)
        shader.inputs["Emission Strength"].default_value = 1.0
    dot.data.materials.append(mat)
    dot.show_in_front = True  # Workbench draws it over the model, so the origin always shows
    dot.name = "origin_dot"
    return dot


def add_camera_and_light(center, distance):
    cam_data = bpy.data.cameras.new("cam")
    cam_data.angle = math.radians(CAM_FOV_DEG)
    cam = bpy.data.objects.new("cam", cam_data)
    bpy.context.scene.collection.objects.link(cam)
    bpy.context.scene.camera = cam
    light_data = bpy.data.lights.new("sun", type="SUN")
    light_data.energy = 3.0
    sun = bpy.data.objects.new("sun", light_data)
    sun.rotation_euler = (math.radians(50), 0, math.radians(35))
    bpy.context.scene.collection.objects.link(sun)
    return cam


def place_camera(cam, center, distance, azimuth_deg):
    az = math.radians(azimuth_deg)
    el = math.radians(CAM_ELEVATION_DEG)
    offset = Vector((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)))
    cam.location = center + offset * distance
    direction = center - cam.location
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def render_model(path, out_dir):
    name = os.path.splitext(os.path.basename(path))[0]
    reset_scene()
    meshes = import_glb(path)
    if not meshes:
        return {"name": name, "path": path, "error": "no mesh"}
    tris, lo, hi, size = model_stats(meshes)
    center = (lo + hi) / 2
    radius = max(size.x, size.y, size.z, 0.05) / 2
    add_origin_dot(max(radius * 2 * DOT_RADIUS_FRACTION, 0.002))
    distance = radius * FRAME_FILL / math.sin(math.radians(CAM_FOV_DEG) / 2)
    cam = add_camera_and_light(center, distance)
    for angle_name, azimuth in ANGLES:
        place_camera(cam, center, distance, azimuth)
        bpy.context.scene.render.filepath = os.path.join(out_dir, f"{name}_{angle_name}.png")
        bpy.ops.render.render(write_still=True)
    info = {
        "name": name,
        "path": path,
        "triangles": tris,
        "height_m": round(size.z, 3),
        "size_m": [round(size.x, 3), round(size.y, 3), round(size.z, 3)],
    }
    with open(os.path.join(out_dir, f"{name}.json"), "w", encoding="utf-8") as f:
        json.dump(info, f, indent=1)
    return info


def main():
    paths, out_dir = script_args()
    os.makedirs(out_dir, exist_ok=True)
    for path in paths:
        info = render_model(path, out_dir)
        print("MODEL", info.get("name"), info.get("triangles"), info.get("height_m"), info.get("error", ""))
    print("SHEET DONE", len(paths))


if __name__ == "__main__":
    main()
