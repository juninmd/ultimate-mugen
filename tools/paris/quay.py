import math

import bpy
import numpy as np

import kit
from batch import Batch, puddled, tinted
from kit import forge

EDGE, WATER, FAR = 9.45, -1.5, 62.0
WAVES = (("swell", 0.30, 1), ("chop", 0.13, -1))
LEFT, RIGHT = (-5.0, -12.0), (5.2, 14.0)


def bank(line, y):
    return line[0] + (line[1] - line[0]) * (y - EDGE) / (FAR - EDGE)


def paving(material, inside, front, back, seed, wide=0.205, deep=0.205, half=22.0):
    rng = np.random.default_rng(seed)
    b, fan = Batch(), 2.7

    def arc(x):
        phase = (x + fan / 2) % fan - fan / 2
        return 0.46 * (1 - (2 * phase / fan) ** 2)

    for row in range(int(front / deep) - 4, int(back / deep) + 1):
        for column in range(int(2 * half / wide)):
            x = -half + (column + 0.5 * (row % 2)) * wide
            if not (front <= row * deep + arc(x) <= back) or not inside(x, row * deep):
                continue
            w, d, verts = wide / 2 - 0.003, deep / 2 - 0.009, []
            for k, z in ((1.0, -0.03), (0.93, rng.uniform(0.0, 0.007))):
                for a, e in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    verts.append((x + a * w * (0.8 + 0.2 * k), row * deep + arc(x + a * w * 0.98) + e * d * k, z))
            b.add(material, verts, [(4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], float(np.clip(rng.normal(1.0, 0.24), 0.5, 1.7)))
    b.build("paving")


def ripple(material, turn):
    angle = turn * kit.TAU
    for name, radius, spin in WAVES:
        material.node_tree.nodes[name].inputs[2].default_value = (radius * math.cos(angle), spin * radius * math.sin(angle), 0)


def water():
    material = kit.plain("water", (0.62, 0.60, 0.72), 0.06, 0.82)
    nodes, link = material.node_tree.nodes, material.node_tree.links.new
    shader = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    where = nodes.new("ShaderNodeNewGeometry").outputs["Position"]
    heights = []
    for (name, _, _), scale, stretch in zip(WAVES, (0.55, 1.9), (0.36, 0.30)):
        move = nodes.new("ShaderNodeVectorMath")
        move.name, move.operation = name, "MULTIPLY_ADD"
        move.inputs[1].default_value = (stretch, 1.0, 1.0)
        link(where, move.inputs[0])
        noise = nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value, noise.inputs["Detail"].default_value = scale, 2
        link(move.outputs[0], noise.inputs["Vector"])
        heights.append(noise.outputs[0])
    total = nodes.new("ShaderNodeMath")
    total.operation = "MULTIPLY_ADD"
    link(heights[1], total.inputs[0])
    total.inputs[1].default_value = 0.35
    link(heights[0], total.inputs[2])
    relief = nodes.new("ShaderNodeBump")
    relief.inputs["Strength"].default_value, relief.inputs["Distance"].default_value = 0.40, 0.45
    link(total.outputs[0], relief.inputs["Height"])
    link(relief.outputs[0], shader.inputs["Normal"])
    forge.mesh("river", [(-700, EDGE, WATER), (700, EDGE, WATER), (700, 845, WATER), (-700, 845, WATER)], [(0, 1, 2, 3)], material)
    ripple(material, 0.0)
    return material


def walls():
    stone = tinted(forge.stone("quay", (0.34, 0.27, 0.23), (0.62, 0.50, 0.40), scale=1.1, bump=0.3))
    rim = tinted(forge.stone("rim", (0.52, 0.43, 0.35), (0.82, 0.69, 0.53), scale=1.5, bump=0.12))
    rng = np.random.default_rng(6)
    b = Batch()
    for line, side in ((LEFT, -1), (RIGHT, 1)):
        y = EDGE
        while y < FAR:
            step = 1.3
            x, turn = bank(line, y + step / 2), -math.atan((line[1] - line[0]) / (FAR - EDGE))
            b.box(rim, (x + side * 0.28, y + step / 2, 0.02), (0.6, step - 0.03, 0.22), rng.uniform(0.8, 1.15), turn)
            for row in range(3):
                b.box(stone, (x + side * 0.34, y + step / 2 + (row % 2) * 0.4, -0.35 - row * 0.5), (0.56, step - 0.05, 0.46), rng.uniform(0.7, 1.2), turn)
            y += step
    x = -9.0
    while x < 9:
        b.box(rim, (x + 0.6, EDGE - 0.23, 0.0), (1.17, 0.46, 0.10), rng.uniform(0.85, 1.12))
        x += 1.2
    b.build("walls")


def shore():
    soil = forge.stone("shore", (0.30, 0.23, 0.20), (0.48, 0.38, 0.31), scale=0.4)
    for side, line in ((-1, LEFT), (1, RIGHT)):
        xs = [bank(line, EDGE), bank(line, FAR), side * 400, side * 400]
        forge.mesh("ground", [(xs[0] + side * 0.3, EDGE, -0.012), (xs[1] + side * 0.3, FAR, -0.012), (xs[2], FAR, -0.012), (xs[3], EDGE, -0.012)], [(0, 1, 2, 3)], soil)
        forge.mesh("bank", [(side * 34, FAR, -1.4), (side * 60, 260, 3.5), (side * 700, 260, 3.5), (side * 700, FAR, 3.0)], [(0, 1, 2, 3)], soil)
    forge.box((0, 262, 0), (1400, 6, 9.0), forge.stone("embankment", (0.40, 0.30, 0.24), (0.62, 0.48, 0.38), scale=0.2))


def ground():
    seam = kit.plain("seam", (0.21, 0.155, 0.15), 0.8)
    stone = puddled(tinted(forge.stone("cobble", (0.25, 0.185, 0.175), (0.52, 0.40, 0.34), scale=3.0, bump=0.25)), 0.50, 0.10, 0.55)
    forge.mesh("seam", [(-22, 1, -0.011), (22, 1, -0.011), (22, EDGE, -0.011), (-22, EDGE, -0.011)], [(0, 1, 2, 3)], seam)
    paving(stone, lambda x, y: abs(x) < 2.2 + y * 0.92, 3.3, EDGE - 0.46, 1)
    paving(stone, lambda x, y: -17 < x < bank(LEFT, y) - 0.6, EDGE - 0.40, 26, 2)
    paving(stone, lambda x, y: bank(RIGHT, y) + 0.6 < x < 20, EDGE - 0.40, 26, 3)


def moorings():
    iron = kit.plain("bollard", (0.030, 0.034, 0.046), 0.35, 0.7)
    spots = [-6.6, -4.4, -2.2, 2.2, 4.4, 6.6]
    for x in spots:
        kit.lathe([(0.0, 0.0), (0.17, 0.0), (0.17, 0.08), (0.10, 0.14), (0.085, 0.52), (0.13, 0.58), (0.15, 0.68), (0.10, 0.78), (0.0, 0.82)], (x, EDGE - 0.24, 0.05), iron, 14)
    for a, c in zip(spots, spots[1:]):
        if c - a > 3:
            continue
        links = [(a + (c - a) * t, EDGE - 0.24, 0.60 - 0.30 * math.sin(math.pi * t)) for t in np.linspace(0, 1, 15)]
        for k, (p, q) in enumerate(zip(links, links[1:])):
            forge.tube([p, q], [0.030 if k % 2 else 0.018] * 2, iron, 8)
