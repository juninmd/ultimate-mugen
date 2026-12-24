import math
import pathlib
import sys

import bpy
import numpy as np
from mathutils import Vector

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "eclipse"))
import forge
import skies

TAU = math.tau
FIGHT = dict(at=(0, -8, 1.18), look=(0, 40, 1.18), lens=34, shift=0.056)


def scene(size, eye, ambient, power, samples=72):
    made = forge.reset(*size, 10, samples=samples)
    made.cycles.max_bounces = 5
    made.cycles.sample_clamp_indirect = 4
    made.render.film_transparent = False
    background = next(n for n in made.world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs[0].default_value, background.inputs[1].default_value = (*ambient, 1), power
    lens = made.camera
    lens.data.type, lens.data.lens = "PERSP", eye["lens"]
    lens.data.clip_start, lens.data.clip_end = 0.05, 900
    lens.data.shift_y = eye.get("shift", 0.0)
    lens.location = eye["at"]
    aim = Vector(eye["look"]) - Vector(eye["at"])
    lens.rotation_euler = aim.to_track_quat("-Z", "Y").to_euler()
    if eye.get("roll"):
        lens.rotation_euler.rotate_axis("Z", math.radians(eye["roll"]))
    return made


def plain(name, color, rough=0.5, metal=0.0):
    material = bpy.data.materials.new(name)
    if material.node_tree is None:
        material.use_nodes = True
    shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Base Color"].default_value = (*color, 1)
    shader.inputs["Roughness"].default_value = rough
    shader.inputs["Metallic"].default_value = metal
    return material


def lathe(stops, center, material, sides=20, squash=1.0):
    x, y, z = center

    def point(t, j):
        radius, height = stops[round(t * (len(stops) - 1))]
        angle = j * TAU
        return (x + radius * math.cos(angle), y + radius * math.sin(angle) * squash, z + height)

    return forge.surface("lathe", point, len(stops), sides, material, smooth=False)


def ring(center, radius, thick, deep, material, start=0.0, end=1.0, sides=72):
    x, y, z = center
    verts, faces = [], []
    for i in range(sides + 1):
        angle = (start + (end - start) * i / sides) * TAU
        for r, d in ((radius, -deep), (radius + thick, -deep), (radius + thick, deep), (radius, deep)):
            verts.append((x + r * math.cos(angle), y + d, z + r * math.sin(angle)))
    for i in range(sides):
        a, b = i * 4, i * 4 + 4
        faces += [(a + k, a + (k + 1) % 4, b + (k + 1) % 4, b + k) for k in range(4)]
    return forge.mesh("ring", verts, faces, material)


def shape(points, y, deep, material):
    n = len(points)
    verts = [(x, y, z) for x, z in points] + [(x, y + deep, z) for x, z in points]
    faces = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
    faces += [(i, i + n, (i + 1) % n + n, (i + 1) % n) for i in range(n)]
    return forge.mesh("shape", verts, faces, material)


def lamp(at, color, power, size=0.4):
    data = bpy.data.lights.new("p", "POINT")
    data.color, data.energy, data.shadow_soft_size = color, power, size
    light = bpy.data.objects.new("p", data)
    light.location = at
    bpy.context.scene.collection.objects.link(light)


def heavens(paint, eye):
    if "sky" in eye:
        x, z, radius, wide = eye["sky"]
        tall, floor = wide * skies.H / skies.W, -60
        backdrop(paint((0.5 + x / wide, 1 - (z - floor) / tall), radius=radius / tall), 120, wide, floor)
    else:
        backdrop(paint(), 120, 260, -55)


def panel(at, look, color, power, size):
    data = bpy.data.lights.new("a", "AREA")
    data.color, data.energy, data.size = color, power, size
    light = bpy.data.objects.new("a", data)
    light.location = at
    light.rotation_euler = (Vector(look) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    light.visible_camera = False
    light.visible_glossy = False
    bpy.context.scene.collection.objects.link(light)


def backdrop(pixels, y, width, bottom, strength=1.0):
    height, across = pixels.shape[:2]
    image = bpy.data.images.new("sky", across, height, float_buffer=True)
    image.colorspace_settings.name = "Non-Color"
    solid = np.ones((height, across, 4), np.float32)
    solid[..., :3] = pixels[::-1]
    image.pixels.foreach_set(solid.ravel())
    material = bpy.data.materials.new("sky")
    if material.node_tree is None:
        material.use_nodes = True
    nodes, link = material.node_tree.nodes, material.node_tree.links.new
    nodes.clear()
    texture, light, out = (nodes.new(k) for k in ("ShaderNodeTexImage", "ShaderNodeEmission", "ShaderNodeOutputMaterial"))
    texture.image = image
    light.inputs[1].default_value = strength
    link(texture.outputs[0], light.inputs[0])
    link(light.outputs[0], out.inputs[0])
    material["clear"] = True
    tall = width * height / across
    half = width / 2
    item = forge.mesh("sky", [(-half, y, bottom), (half, y, bottom), (half, y, bottom + tall), (-half, y, bottom + tall)], [(0, 1, 2, 3)], material)
    layer = item.data.uv_layers.new()
    for slot, uv in zip(layer.data, ((0, 0), (1, 0), (1, 1), (0, 1))):
        slot.uv = uv


def haze(color, near, far, most, low=-2.0, high=14.0):
    for material in bpy.data.materials:
        if material.node_tree is None or material.get("clear"):
            continue
        nodes, link = material.node_tree.nodes, material.node_tree.links.new
        out = next(n for n in nodes if n.type == "OUTPUT_MATERIAL")
        if not out.inputs[0].links:
            continue
        surface = out.inputs[0].links[0].from_socket
        depth, level = nodes.new("ShaderNodeMapRange"), nodes.new("ShaderNodeMapRange")
        depth.inputs["From Min"].default_value, depth.inputs["From Max"].default_value = near, far
        depth.inputs["To Max"].default_value = most
        link(nodes.new("ShaderNodeCameraData").outputs["View Distance"], depth.inputs[0])
        level.inputs["From Min"].default_value, level.inputs["From Max"].default_value = low, high
        level.inputs["To Min"].default_value, level.inputs["To Max"].default_value = 1.0, 0.45
        split = nodes.new("ShaderNodeSeparateXYZ")
        link(nodes.new("ShaderNodeNewGeometry").outputs["Position"], split.inputs[0])
        link(split.outputs[2], level.inputs[0])
        amount = nodes.new("ShaderNodeMath")
        amount.operation = "MULTIPLY"
        link(depth.outputs[0], amount.inputs[0])
        link(level.outputs[0], amount.inputs[1])
        mist, mix = nodes.new("ShaderNodeEmission"), nodes.new("ShaderNodeMixShader")
        mist.inputs[0].default_value = (*color, 1)
        link(amount.outputs[0], mix.inputs[0])
        link(surface, mix.inputs[1])
        link(mist.outputs[0], mix.inputs[2])
        link(mix.outputs[0], out.inputs[0])


def tiles(material, seam, half, front, back, size, gap=0.035, lift=0.0, missing=None, wobble=0.0, seed=4):
    rng = np.random.default_rng(seed)
    forge.box((0, (front + back) / 2, lift - 0.33), (half * 2, back - front, 0.6), seam)
    y, row = front, 0
    while y < back - 0.01:
        x = -half + (row % 2) * size / 2 - size / 2
        while x < half:
            if missing is None or not missing(x + size / 2, y + size / 2, rng):
                turn = tuple(rng.normal(0, wobble, 3)) if wobble else (0, 0, 0)
                forge.box((x + size / 2, y + size / 2, lift - 0.1 + rng.uniform(-1, 1) * wobble * 0.6), (size - gap, size - gap, 0.2), material, 0.025, turn)
            x += size
        y, row = y + size, row + 1
