import math

import bpy

TAU = math.tau


def reset(width, height, scale, pitch=0.0, center=(0, 0), samples=48):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 3
    scene.render.film_transparent = True
    scene.render.resolution_x, scene.render.resolution_y = width, height
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.color_mode = "RGBA"
    world = bpy.data.worlds.new("w")
    scene.world = world
    background = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    background.inputs[0].default_value = (0.10, 0.045, 0.14, 1)
    background.inputs[1].default_value = 0.55
    data = bpy.data.cameras.new("c")
    data.type = "ORTHO"
    data.ortho_scale = scale
    data.clip_end = 500
    camera = bpy.data.objects.new("c", data)
    x, z = center
    camera.location = (x, -100 * math.cos(pitch), z + 100 * math.sin(pitch))
    camera.rotation_euler = (math.pi / 2 - pitch, 0, 0)
    scene.collection.objects.link(camera)
    scene.camera = camera
    return scene


def sun(direction, color, strength, angle=0.12):
    from mathutils import Vector

    data = bpy.data.lights.new("s", "SUN")
    data.color, data.energy, data.angle = color, strength, angle
    light = bpy.data.objects.new("s", data)
    light.rotation_euler = Vector(direction).to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.collection.objects.link(light)


def eclipse_light(back=6.0, front=0.9, under=1.3):
    sun((0.25, -0.75, -0.62), (1.0, 0.42, 0.20), back)
    sun((-0.75, -0.35, -0.35), (1.0, 0.25, 0.22), back * 0.35)
    sun((0.35, 0.9, -0.45), (0.55, 0.38, 0.85), front)
    sun((0.0, 0.45, 0.9), (1.0, 0.22, 0.05), under)


def stone(name, dark, light, cracks=0.0, scale=1.6, bump=0.35, metal=0.0, rough=0.8, squash=1.0):
    material = bpy.data.materials.new(name)
    tree = material.node_tree
    if tree is None:
        material.use_nodes = True
        tree = material.node_tree
    nodes, link = tree.nodes, tree.links.new
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    where = nodes.new("ShaderNodeNewGeometry").outputs["Position"]
    if squash != 1.0:
        where = squashed(nodes, link, where, squash)
    noise = nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value, noise.inputs["Detail"].default_value = scale, 9
    noise.inputs["Roughness"].default_value = 0.65
    link(where, noise.inputs["Vector"])
    tone = nodes.new("ShaderNodeValToRGB")
    tone.color_ramp.elements[0].position, tone.color_ramp.elements[1].position = 0.36, 0.68
    tone.color_ramp.elements[0].color, tone.color_ramp.elements[1].color = (*dark, 1), (*light, 1)
    link(noise.outputs[0], tone.inputs[0])
    link(tone.outputs[0], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = rough
    shader.inputs["Metallic"].default_value = metal
    relief = nodes.new("ShaderNodeBump")
    relief.inputs["Strength"].default_value, relief.inputs["Distance"].default_value = bump, 0.25
    link(noise.outputs[0], relief.inputs["Height"])
    link(relief.outputs[0], shader.inputs["Normal"])
    if cracks > 0:
        veins(nodes, link, shader, where, noise, cracks, scale)
    return material


def squashed(nodes, link, where, amount):
    flat = nodes.new("ShaderNodeVectorMath")
    flat.operation = "MULTIPLY"
    flat.inputs[1].default_value = (1.0, amount, 1.0)
    link(where, flat.inputs[0])
    return flat.outputs[0]


def veins(nodes, link, shader, where, noise, strength, scale):
    shifted = nodes.new("ShaderNodeVectorMath")
    shifted.operation = "MULTIPLY_ADD"
    shifted.inputs[1].default_value = (0.5, 0.5, 0.5)
    link(noise.outputs[1], shifted.inputs[0])
    link(where, shifted.inputs[2])
    cells = nodes.new("ShaderNodeTexVoronoi")
    cells.feature = "DISTANCE_TO_EDGE"
    cells.inputs["Scale"].default_value = scale * 0.55
    link(shifted.outputs[0], cells.inputs["Vector"])
    heat = nodes.new("ShaderNodeValToRGB")
    heat.color_ramp.elements[0].position, heat.color_ramp.elements[1].position = 0.0, 0.030
    heat.color_ramp.elements[0].color, heat.color_ramp.elements[1].color = (1.0, 0.17, 0.025, 1), (0, 0, 0, 1)
    link(cells.outputs["Distance"], heat.inputs[0])
    link(heat.outputs[0], shader.inputs["Emission Color"])
    patches = nodes.new("ShaderNodeTexNoise")
    patches.inputs["Scale"].default_value, patches.inputs["Detail"].default_value = scale * 0.22, 3
    link(where, patches.inputs["Vector"])
    fade = nodes.new("ShaderNodeMapRange")
    fade.inputs["From Min"].default_value, fade.inputs["From Max"].default_value = 0.46, 0.68
    fade.inputs["To Max"].default_value = strength
    link(patches.outputs[0], fade.inputs[0])
    link(fade.outputs[0], shader.inputs["Emission Strength"])


def glow(name, color, strength):
    material = bpy.data.materials.new(name)
    if material.node_tree is None:
        material.use_nodes = True
    shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    shader.inputs["Base Color"].default_value = (0, 0, 0, 1)
    shader.inputs["Emission Color"].default_value = (*color, 1)
    shader.inputs["Emission Strength"].default_value = strength
    return material


def mesh(name, verts, faces, material, smooth=False):
    data = bpy.data.meshes.new(name)
    data.from_pydata(verts, [], faces)
    data.materials.append(material)
    if smooth:
        data.polygons.foreach_set("use_smooth", [True] * len(data.polygons))
    data.update()
    item = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(item)
    return item


def surface(name, point, rows, columns, material, smooth=True, closed=True):
    verts = [point(i / (rows - 1), j / columns) for i in range(rows) for j in range(columns + (not closed))]
    span = columns if closed else columns + 1
    faces = [
        (i * span + j, i * span + (j + 1) % span, (i + 1) * span + (j + 1) % span, (i + 1) * span + j)
        for i in range(rows - 1)
        for j in range(columns)
    ]
    return mesh(name, verts, faces, material, smooth)


def tube(points, radii, material, sides=14):
    curve = bpy.data.curves.new("t", "CURVE")
    curve.dimensions, curve.bevel_depth, curve.bevel_resolution = "3D", 1.0, sides // 4
    curve.use_fill_caps = True
    spline = curve.splines.new("NURBS")
    spline.points.add(len(points) - 1)
    for slot, point, radius in zip(spline.points, points, radii):
        slot.co, slot.radius = (*point, 1), radius
    spline.use_endpoint_u, spline.order_u = True, min(4, len(points))
    curve.materials.append(material)
    item = bpy.data.objects.new("t", curve)
    bpy.context.scene.collection.objects.link(item)
    return item


def box(center, size, material, bevel=0.0, turn=(0, 0, 0)):
    x, y, z = (s / 2 for s in size)
    verts = [(a * x, b * y, c * z) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
    faces = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    item = mesh("b", verts, faces, material)
    item.location, item.rotation_euler = center, turn
    if bevel:
        edge = item.modifiers.new("e", "BEVEL")
        edge.width, edge.segments = bevel, 2
    return item


def roughen(item, strength, size=1.2, levels=2):
    if levels:
        detail = item.modifiers.new("s", "SUBSURF")
        detail.subdivision_type, detail.levels, detail.render_levels = "SIMPLE", levels, levels
    texture = bpy.data.textures.new("d", "CLOUDS")
    texture.noise_scale, texture.noise_depth = size, 3
    push = item.modifiers.new("d", "DISPLACE")
    push.texture, push.strength, push.texture_coords = texture, strength, "GLOBAL"
    return item


def group(items, location=(0, 0, 0), turn=(0, 0, 0), scale=1.0):
    pivot = bpy.data.objects.new("g", None)
    bpy.context.scene.collection.objects.link(pivot)
    for item in items:
        item.parent = pivot
    pivot.location, pivot.rotation_euler, pivot.scale = location, turn, (scale,) * 3
    return pivot


def follow_objects():
    for material in bpy.data.materials:
        tree = material.node_tree
        for node in [n for n in tree.nodes if n.type == "NEW_GEOMETRY"] if tree else []:
            local = tree.nodes.new("ShaderNodeTexCoord").outputs["Object"]
            for link in list(node.outputs["Position"].links):
                tree.links.new(local, link.to_socket)


def repeat(period, copies=1):
    scene = bpy.context.scene
    source = [o for o in scene.objects if o.type in ("MESH", "CURVE", "EMPTY")]
    for step in range(-copies, copies + 1):
        if step == 0:
            continue
        twins = {}
        for item in source:
            twins[item] = item.copy()
            scene.collection.objects.link(twins[item])
        for item, twin in twins.items():
            if item.parent in twins:
                twin.parent = twins[item.parent]
            else:
                twin.location.x += step * period


def render(path):
    scene = bpy.context.scene
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
