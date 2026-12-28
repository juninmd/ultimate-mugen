import pathlib
import sys

import bpy
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "finale"))
import kit
from kit import forge

CORNERS = np.array([(a, b, c) for a in (-0.5, 0.5) for b in (-0.5, 0.5) for c in (-0.5, 0.5)])
SIDES = np.array([(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)])


class Batch:
    def __init__(self, place=lambda points: points):
        self.place = place
        self.parts = {}

    def add(self, material, verts, faces, tint=1.0):
        points, polygons, tints = self.parts.setdefault(material, ([], [], []))
        start = sum(len(p) for p in points)
        points.append(self.place(np.asarray(verts, float)))
        polygons.extend(tuple(int(i) + start for i in face) for face in faces)
        tints.append(np.full(len(verts), tint))

    def box(self, material, center, size, tint=1.0, turn=0.0):
        corners = CORNERS * np.asarray(size, float)
        if turn:
            c, s = np.cos(turn), np.sin(turn)
            corners = corners @ np.array([(c, s, 0), (-s, c, 0), (0, 0, 1)])
        self.add(material, corners + np.asarray(center, float), SIDES, tint)

    def build(self, name, smooth=False):
        made = []
        for material, (points, polygons, tints) in self.parts.items():
            item = forge.mesh(name, np.concatenate(points).tolist(), polygons, material, smooth)
            shade = item.data.attributes.new("tint", "FLOAT", "POINT")
            shade.data.foreach_set("value", np.concatenate(tints).astype(np.float32))
            made.append(item)
        return made


def tinted(material, amount=1.0):
    nodes, link = material.node_tree.nodes, material.node_tree.links.new
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    slot = shader.inputs["Base Color"]
    tint = nodes.new("ShaderNodeAttribute")
    tint.attribute_name = "tint"
    scale = nodes.new("ShaderNodeVectorMath")
    scale.operation = "SCALE"
    if slot.links:
        link(slot.links[0].from_socket, scale.inputs[0])
    else:
        scale.inputs[0].default_value = tuple(slot.default_value)[:3]
    link(tint.outputs["Fac"], scale.inputs["Scale"])
    link(scale.outputs[0], slot)
    return material


def puddled(material, dry=0.75, wet=0.12, scale=0.5):
    nodes, link = material.node_tree.nodes, material.node_tree.links.new
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    noise = nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value, noise.inputs["Detail"].default_value = scale, 3
    link(nodes.new("ShaderNodeNewGeometry").outputs["Position"], noise.inputs["Vector"])
    ramp = nodes.new("ShaderNodeMapRange")
    ramp.inputs["From Min"].default_value, ramp.inputs["From Max"].default_value = 0.40, 0.54
    ramp.inputs["To Min"].default_value, ramp.inputs["To Max"].default_value = dry, wet
    link(noise.outputs[0], ramp.inputs[0])
    link(ramp.outputs[0], shader.inputs["Roughness"])
    return material


def leafy(name, color):
    material = tinted(kit.plain(name, color, 0.7))
    nodes, link = material.node_tree.nodes, material.node_tree.links.new
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    out = next(n for n in nodes if n.type == "OUTPUT_MATERIAL")
    through, mix = nodes.new("ShaderNodeBsdfTranslucent"), nodes.new("ShaderNodeMixShader")
    link(shader.inputs["Base Color"].links[0].from_socket, through.inputs[0])
    mix.inputs[0].default_value = 0.45
    link(shader.outputs[0], mix.inputs[1])
    link(through.outputs[0], mix.inputs[2])
    link(mix.outputs[0], out.inputs[0])
    return material
