"""Rotland HQ model kit: free colours, real Blender modelling, faceted per-face tones.

Parts are normal Blender objects, each with a material named after its hex colour.
`export()` applies modifiers, joins, flat-shades, then writes a small "face atlas"
texture: every face gets its own pixel (the part colour with a tiny tone shift) and
its UVs point at that pixel. The baker samples the texture at each triangle centre,
so the game shows exactly these colours.

Coordinates: metres, +Y forward, +Z up, origin on the ground (Blender space).
"""
import math
import os
import random

import bmesh
import bpy
from mathutils import Matrix, Vector

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
MODELS_DIR = os.path.join(ROOT, "assets", "models")
PREVIEW_DIR = os.path.join(MODELS_DIR, "_previews")


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


# ---------------------------------------------------------------- colours / materials
def rgb(hex_str):
    h = hex_str.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4))


def mat(hex_str, tone=0.05, smooth=False):
    """Material named after the colour; `tone` = per-face brightness jitter (0 = none); `smooth` = smooth shading."""
    name = f"c_{hex_str.lstrip('#').lower()}_{int(tone * 1000)}{'_s' if smooth else ''}"
    m = bpy.data.materials.get(name)
    if m is None:
        m = bpy.data.materials.new(name)
        r, g, b = rgb(hex_str)
        m.diffuse_color = (r, g, b, 1.0)
        m["tone"] = tone
        m["smooth"] = smooth
    return m


# ---------------------------------------------------------------- object helpers
def _link(name, mesh):
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def mesh_obj(name, verts, faces, color, tone=0.05, smooth=False):
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(v) for v in verts], [], faces)
    me.validate()
    me.materials.append(mat(color, tone, smooth))
    obj = _link(name, me)
    _fix_normals(obj)
    return obj


def bm_obj(name, bm, color, tone=0.05):
    me = bpy.data.meshes.new(name)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.to_mesh(me)
    bm.free()
    me.materials.append(mat(color, tone))
    return _link(name, me)


def _fix_normals(obj):
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.to_mesh(obj.data)
    bm.free()


def bevel(obj, width, segments=1, angle=30.0):
    mod = obj.modifiers.new("bevel", "BEVEL")
    mod.width = width
    mod.segments = segments
    mod.limit_method = "ANGLE"
    mod.angle_limit = math.radians(angle)
    mod.harden_normals = False
    return obj


def subsurf(obj, levels=1):
    mod = obj.modifiers.new("sub", "SUBSURF")
    mod.levels = levels
    mod.render_levels = levels
    return obj


def apply_mods(obj):
    bpy.context.view_layer.objects.active = obj
    for mod in list(obj.modifiers):
        with bpy.context.temp_override(object=obj, active_object=obj):
            bpy.ops.object.modifier_apply(modifier=mod.name)


def place(obj, loc=(0, 0, 0), rot=(0, 0, 0), scale=(1, 1, 1)):
    obj.location = loc
    obj.rotation_euler = rot
    obj.scale = scale
    return obj


def mirror_x(obj):
    mod = obj.modifiers.new("mirror", "MIRROR")
    mod.use_axis[0] = True
    mod.use_clip = False
    mod.use_mirror_merge = False
    return obj


def copy(obj, name=None):
    new = obj.copy()
    new.data = obj.data.copy()
    new.name = name or obj.name + "_c"
    bpy.context.scene.collection.objects.link(new)
    return new


# ---------------------------------------------------------------- primitives
def box(name, size, loc=(0, 0, 0), rot=(0, 0, 0), color="#808080", bev=0.0, segs=1, tone=0.05):
    sx, sy, sz = (s / 2 for s in size)
    v = [(-sx, -sy, -sz), (sx, -sy, -sz), (sx, sy, -sz), (-sx, sy, -sz),
         (-sx, -sy, sz), (sx, -sy, sz), (sx, sy, sz), (-sx, sy, sz)]
    f = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    obj = mesh_obj(name, v, f, color, tone)
    if bev > 0:
        bevel(obj, bev, segs)
    return place(obj, loc, rot)


def cyl(name, r, depth, loc=(0, 0, 0), rot=(0, 0, 0), color="#808080", segs=12, r2=None,
        bev=0.0, cap=True, tone=0.05):
    """Cylinder/frustum along local Z, centred."""
    r2 = r if r2 is None else r2
    v, f = [], []
    for i in range(segs):
        a = 2 * math.pi * i / segs
        v.append((r * math.cos(a), r * math.sin(a), -depth / 2))
    for i in range(segs):
        a = 2 * math.pi * i / segs
        v.append((r2 * math.cos(a), r2 * math.sin(a), depth / 2))
    for i in range(segs):
        j = (i + 1) % segs
        f.append((i, j, segs + j, segs + i))
    if cap:
        f.append(tuple(reversed(range(segs))))
        f.append(tuple(range(segs, 2 * segs)))
    obj = mesh_obj(name, v, f, color, tone)
    if bev > 0:
        bevel(obj, bev, 1)
    return place(obj, loc, rot)


def cyl_x(name, r, depth, center, color, segs=16, **kw):
    """Cylinder whose axis is X (wheel style)."""
    return cyl(name, r, depth, loc=center, rot=(0, math.pi / 2, 0), color=color, segs=segs, **kw)


def tube(name, p0, p1, r, color, segs=10, r1=None, cap=True, tone=0.05):
    """Cylinder from point p0 to p1."""
    a, b = Vector(p0), Vector(p1)
    d = b - a
    obj = cyl(name, r, d.length, color=color, segs=segs, r2=r1, cap=cap, tone=tone)
    quat = Vector((0, 0, 1)).rotation_difference(d.normalized())
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = quat
    obj.location = (a + b) / 2
    return obj


def pipe(name, points, r, color, segs=10, tone=0.05):
    """Swept round pipe through a polyline (joints are mitred by averaging)."""
    pts = [Vector(p) for p in points]
    rings = []
    for i, p in enumerate(pts):
        if i == 0:
            t = (pts[1] - p).normalized()
        elif i == len(pts) - 1:
            t = (p - pts[i - 1]).normalized()
        else:
            t = ((p - pts[i - 1]).normalized() + (pts[i + 1] - p).normalized()).normalized()
        up = Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))
        n1 = t.cross(up).normalized()
        n2 = t.cross(n1).normalized()
        rings.append([p + (n1 * math.cos(2 * math.pi * k / segs) + n2 * math.sin(2 * math.pi * k / segs)) * r
                      for k in range(segs)])
    v = [c for ring in rings for c in ring]
    f = []
    for i in range(len(rings) - 1):
        for k in range(segs):
            k2 = (k + 1) % segs
            f.append((i * segs + k, i * segs + k2, (i + 1) * segs + k2, (i + 1) * segs + k))
    f.append(tuple(reversed(range(segs))))
    last = (len(rings) - 1) * segs
    f.append(tuple(range(last, last + segs)))
    return mesh_obj(name, v, f, color, tone)


def prism(name, profile, hw, color, bev=0.0, segs=1, tone=0.05, x0=0.0):
    """Side-profile shape: `profile` = [(y, z), ...] (any winding), extruded across X.
    `hw(y, z)` gives the half width at each profile point (taper/crown). Centred on x0."""
    n = len(profile)
    v = [(x0 - hw(y, z), y, z) for y, z in profile] + [(x0 + hw(y, z), y, z) for y, z in profile]
    f = [tuple(range(n)), tuple(range(n, 2 * n))]
    for i in range(n):
        j = (i + 1) % n
        f.append((i, j, n + j, n + i))
    obj = mesh_obj(name, v, f, color, tone)
    if bev > 0:
        bevel(obj, bev, segs)
    return obj


def loft(name, sections, color, closed_ends=True, tone=0.05, smooth=False):
    """Skin between rings of equal length (list of lists of xyz)."""
    m = len(sections[0])
    v = [p for s in sections for p in s]
    f = []
    for i in range(len(sections) - 1):
        for k in range(m):
            k2 = (k + 1) % m
            f.append((i * m + k, i * m + k2, (i + 1) * m + k2, (i + 1) * m + k))
    if closed_ends:
        f.append(tuple(reversed(range(m))))
        last = (len(sections) - 1) * m
        f.append(tuple(range(last, last + m)))
    return mesh_obj(name, v, f, color, tone, smooth)


def plate_on_x(name, side, x, y, z, w, h, color, rivet_color, rot=0.0, th=0.006, rivets=True):
    """A bolted scrap plate on a side face (side = +1 right / -1 left) with corner rivets."""
    objs = [box(name, (th, w, h), loc=(side * (x + th / 2), y, z), rot=(rot, 0, 0), color=color, tone=0.08)]
    if rivets:
        c, s = math.cos(rot), math.sin(rot)
        for dy, dz in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
            oy, oz = dy * (w / 2 - 0.014), dz * (h / 2 - 0.014)
            ry, rz = oy * c - oz * s, oy * s + oz * c
            objs.append(cyl(name + "_r", 0.007, 0.006, loc=(side * (x + th + 0.002), y + ry, z + rz),
                            rot=(0, math.pi / 2, 0), color=rivet_color, segs=6, tone=0.0))
    return objs


def jitter_verts(obj, amount, seed=1):
    """Random small offsets: hand-made faceted surfaces instead of perfect planes."""
    rnd = random.Random(seed)
    for v in obj.data.vertices:
        v.co += Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-1, 1))) * amount


# ---------------------------------------------------------------- export
def join(objs, name):
    for o in objs:
        apply_transform(o)
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.name = name
    obj.data.name = name
    return obj


def apply_transform(obj):
    apply_mods(obj)
    bpy.context.view_layer.update()
    mw = obj.matrix_world.copy()
    obj.data.transform(mw)
    if mw.determinant() < 0:
        obj.data.flip_normals()
    obj.matrix_world = Matrix.Identity(4)


def atlas(obj, seed=7):
    """Bake material colours (+ per-face tone jitter) into a face-atlas texture."""
    me = obj.data
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bm.to_mesh(me)
    bm.free()
    nf = len(me.polygons)
    size = 4
    while size * size < nf:
        size *= 2
    img = bpy.data.images.new(obj.name + "_atlas", size, size, alpha=False)
    px = [0.0] * (size * size * 4)
    rnd = random.Random(seed)
    uv = me.uv_layers.new(name="UVMap") if not me.uv_layers else me.uv_layers[0]
    mats = list(me.materials)
    for i, poly in enumerate(me.polygons):
        m = mats[poly.material_index]
        r, g, b, _ = m.diffuse_color
        t = float(m.get("tone", 0.05))
        k = 1.0 + rnd.uniform(-t, t)
        col = (min(r * k, 1), min(g * k, 1), min(b * k, 1))
        x, y = i % size, i // size
        o = (y * size + x) * 4
        px[o:o + 4] = [col[0], col[1], col[2], 1.0]
        u, w = (x + 0.5) / size, (y + 0.5) / size
        for li in poly.loop_indices:
            uv.data[li].uv = (u, w)
        poly.use_smooth = bool(m.get("smooth", False))
    # a smooth triangle whose averaged corner normals point against its face (tiny folds) is shaded flat instead
    me.update()
    cn = me.corner_normals
    for poly in me.polygons:
        if poly.use_smooth:
            acc = Vector((0.0, 0.0, 0.0))
            for li in poly.loop_indices:
                acc += Vector(cn[li].vector)
            if acc.dot(poly.normal) <= 1e-6:
                poly.use_smooth = False
    img.pixels.foreach_set(px)
    img.file_format = "PNG"
    img.pack()
    out = bpy.data.materials.new(obj.name + "_mat")
    out.use_nodes = True
    nodes, links = out.node_tree.nodes, out.node_tree.links
    nodes.clear()
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = img
    tex.interpolation = "Closest"
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = 0.9
    o_node = nodes.new("ShaderNodeOutputMaterial")
    links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    links.new(bsdf.outputs["BSDF"], o_node.inputs["Surface"])
    me.materials.clear()
    me.materials.append(out)
    return nf


def empty(name, loc):
    e = bpy.data.objects.new(name, None)
    e.empty_display_type = "PLAIN_AXES"
    e.empty_display_size = 0.05
    e.location = loc
    bpy.context.scene.collection.objects.link(e)
    return e


def export_glb(path, objs=None):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for o in (objs or bpy.context.scene.objects):
        o.select_set(True)
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True,
                              export_yup=True, export_apply=True)


def tri_count(obj):
    return sum(len(p.vertices) - 2 for p in obj.data.polygons)


# ---------------------------------------------------------------- previews
def render(path, objs, view=(1, -1, 0.5), size=900, lens=50, margin=0.9, bg=(0.62, 0.62, 0.64), target=None):
    """Workbench texture render (matches game colours) with a studio light."""
    scene = bpy.context.scene
    for o in bpy.context.scene.objects:
        if o.type == "MESH":
            o.hide_render = o not in objs
    pts = [o.matrix_world @ Vector(c) for o in objs for c in o.bound_box]
    lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    center = (lo + hi) / 2
    radius = (hi - lo).length / 2
    if target is not None:
        center, radius = Vector(target[0]), target[1]
    for n in ("HQCam",):
        if n in bpy.data.objects:
            bpy.data.objects.remove(bpy.data.objects[n], do_unlink=True)
    cd = bpy.data.cameras.new("HQCam")
    cd.lens = lens
    cam = bpy.data.objects.new("HQCam", cd)
    scene.collection.objects.link(cam)
    d = Vector(view).normalized()
    fov = 2 * math.atan(18 / lens)
    cam.location = center + d * (radius / math.sin(fov / 2) * margin)
    cam.rotation_euler = (center - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    scene.render.engine = "BLENDER_WORKBENCH"
    sh = scene.display.shading
    sh.light = "STUDIO"
    sh.color_type = "TEXTURE"
    sh.show_cavity = False
    sh.background_type = "WORLD"
    world = bpy.data.worlds.get("HQWorld") or bpy.data.worlds.new("HQWorld")
    world.use_nodes = False
    world.color = bg
    scene.world = world
    scene.display.render_aa = "8"
    scene.view_settings.view_transform = "Standard"
    scene.render.resolution_x = size
    scene.render.resolution_y = size
    scene.render.image_settings.file_format = "PNG"
    scene.render.filepath = path
    os.makedirs(os.path.dirname(path), exist_ok=True)
    bpy.ops.render.render(write_still=True)
