import math
import os
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector
from PIL import Image, ImageChops, ImageEnhance, ImageFilter

PIXELS_PER_METRE = 114
SUPERSAMPLE = 4
FLOOR_MARGIN = 7
INK = (26, 18, 30, 255)
SOURCES = Path(os.environ.get("STREET_LIFE_SOURCES", "sources"))


def source(pattern):
    found = sorted(SOURCES.glob(pattern))
    if not found:
        raise SystemExit(f"missing source model: {pattern}")
    return str(found[0])


def linear(rgb):
    def channel(value):
        value /= 255
        return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4

    return (*map(channel, rgb), 1)


def paint(material, rgb, glow=0):
    material.use_nodes = True
    tree = material.node_tree
    tree.nodes.clear()
    kind = "ShaderNodeEmission" if glow else "ShaderNodeBsdfDiffuse"
    surface = tree.nodes.new(kind)
    surface.inputs[0].default_value = linear(rgb)
    if glow:
        surface.inputs[1].default_value = glow
    output = tree.nodes.new("ShaderNodeOutputMaterial")
    tree.links.new(surface.outputs[0], output.inputs[0])
    return material


def colour(rgb, glow=0):
    return paint(bpy.data.materials.new("paint"), rgb, glow)


def shape(kind, at, size, material, turn=(0, 0, 0)):
    add = {
        "box": lambda: bpy.ops.mesh.primitive_cube_add(size=1),
        "ball": lambda: bpy.ops.mesh.primitive_uv_sphere_add(radius=0.5, segments=16, ring_count=10),
        "rod": lambda: bpy.ops.mesh.primitive_cylinder_add(radius=0.5, depth=1, vertices=18),
        "cone": lambda: bpy.ops.mesh.primitive_cone_add(radius1=0.5, depth=1, vertices=14),
        "tyre": lambda: bpy.ops.mesh.primitive_torus_add(major_radius=0.42, minor_radius=0.08),
    }[kind]
    add()
    thing = bpy.context.object
    thing.location, thing.scale = at, size
    thing.rotation_euler = [math.radians(angle) for angle in turn]
    thing.data.materials.append(material)
    return thing


def bring(path):
    before = set(bpy.data.objects)
    if path.lower().endswith(".blend"):
        with bpy.data.libraries.load(path) as (inside, wanted):
            wanted.objects, wanted.actions = inside.objects, inside.actions
        for thing in wanted.objects:
            if thing and thing.type in ("MESH", "ARMATURE", "EMPTY"):
                bpy.context.scene.collection.objects.link(thing)
    elif path.lower().endswith(".fbx"):
        bpy.ops.import_scene.fbx(filepath=path)
    else:
        raise SystemExit(f"unknown model format: {path}")
    return [thing for thing in bpy.context.scene.objects if thing not in before]


def act(things, name, clips=None):
    pool = clips or list(bpy.data.actions)
    action = next(a for a in pool if a.name.split(".")[0] == name)
    for thing in things:
        if thing.type == "ARMATURE":
            data = thing.animation_data or thing.animation_data_create()
            data.action = action
            if action.slots:
                data.action_slot = action.slots[0]
    return action


def bounds(things):
    graph = bpy.context.evaluated_depsgraph_get()
    points = []
    for thing in things:
        if thing.type == "MESH":
            evaluated = thing.evaluated_get(graph)
            mesh = evaluated.to_mesh()
            points += [evaluated.matrix_world @ v.co for v in mesh.vertices]
            evaluated.to_mesh_clear()
    points = np.array([tuple(p) for p in points])
    return points.min(0), points.max(0)


def stand(things, tall=None, long=None, turn=0):
    root = bpy.data.objects.new("root", None)
    bpy.context.scene.collection.objects.link(root)
    for thing in things:
        if thing.parent is None:
            thing.parent = root
    root.rotation_euler = (0, 0, math.radians(turn))
    bpy.context.view_layer.update()
    low, high = bounds(things)
    size = tall / (high[2] - low[2]) if tall else long / (high[1] - low[1])
    root.scale = (size,) * 3
    middle = (low + high) / 2 * size
    root.location = (-middle[0], -middle[1], -low[2] * size)
    bpy.context.view_layer.update()
    return root


def stage(width, height, yaw=-80, pitch=9, middle=0.0, margin=FLOOR_MARGIN, scale=1.0):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples, scene.cycles.max_bounces = 12, 2
    scene.cycles.use_denoising = False
    scene.render.film_transparent = True
    scene.render.filter_size = 0.6
    scene.render.resolution_x, scene.render.resolution_y = width * SUPERSAMPLE, height * SUPERSAMPLE
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    metre = PIXELS_PER_METRE * scale
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    scene.collection.objects.link(camera)
    scene.camera = camera
    camera.data.type, camera.data.clip_end = "ORTHO", 200
    camera.data.ortho_scale = max(width, height) / metre
    tilt, around = math.radians(pitch), math.radians(yaw)
    way = Vector((math.sin(around) * math.cos(tilt), -math.cos(around) * math.cos(tilt), math.sin(tilt)))
    rise = (height / 2 - margin) / metre / math.cos(tilt)
    camera.location = Vector((0, middle, rise)) + way * 40
    camera.rotation_euler = (-way).to_track_quat("-Z", "Y").to_euler()
    for angles, energy, tint in (((40, 0, -120), 3.5, (1, 0.95, 0.86)), ((62, 0, -20), 1.0, (0.62, 0.7, 1))):
        light = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
        light.data.energy, light.data.color, light.data.angle = energy, tint, 0.02
        light.rotation_euler = [math.radians(a) for a in angles]
        scene.collection.objects.link(light)
    world = bpy.data.worlds.new("world")
    scene.world, world.use_nodes = world, True
    sky = world.node_tree.nodes.get("Background") or world.node_tree.nodes.new("ShaderNodeBackground")
    sky.inputs[0].default_value, sky.inputs[1].default_value = (0.55, 0.52, 0.72, 1), 0.6


def shoot():
    path = os.path.join(bpy.app.tempdir, "cell.png")
    bpy.context.scene.render.filepath = path
    bpy.context.view_layer.update()
    bpy.ops.render.render(write_still=True)
    full = np.asarray(Image.open(path).convert("RGBA")).astype(float)
    tall, wide = full.shape[0] // SUPERSAMPLE, full.shape[1] // SUPERSAMPLE
    blocks = full.reshape(tall, SUPERSAMPLE, wide, SUPERSAMPLE, 4)
    weight = blocks[..., 3:] / 255
    cover = weight.sum((1, 3))
    rgb = (blocks[..., :3] * weight).sum((1, 3)) / np.maximum(cover, 1e-6)
    alpha = (cover / SUPERSAMPLE**2 > 0.45) * 255
    return Image.fromarray(np.dstack([rgb, alpha]).clip(0, 255).astype("uint8"), "RGBA")


def outlined(cell):
    alpha = cell.getchannel("A")
    edge = ImageChops.subtract(alpha.filter(ImageFilter.MaxFilter(3)), alpha)
    cell.paste(Image.new("RGBA", cell.size, INK), (0, 0), edge)
    return cell


def sheet(cells, colours=28):
    wide, tall = cells[0].size
    strip = Image.new("RGBA", (wide * len(cells), tall))
    for i, cell in enumerate(cells):
        strip.paste(cell, (i * wide, 0))
    alpha = strip.getchannel("A")
    rgb = ImageEnhance.Color(ImageEnhance.Contrast(strip.convert("RGB")).enhance(1.12)).enhance(1.14)
    seen = np.asarray(rgb)[np.asarray(alpha) > 0].reshape(-1, 1, 3)
    palette = Image.fromarray(seen).quantize(colours, method=Image.Quantize.MEDIANCUT, dither=0, kmeans=3)
    flat = rgb.quantize(palette=palette, dither=0).convert("RGBA")
    flat.putalpha(alpha)
    for i in range(len(cells)):
        box = (i * wide, 0, (i + 1) * wide, tall)
        flat.paste(outlined(flat.crop(box)), box)
    return flat


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
