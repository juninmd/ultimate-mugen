import math
import random

import forge
import ground
import palette

UNIT, TEXELS, PITCH = ground.UNIT, ground.TEXELS, ground.PITCH


def stage(width_world, height_world, feet_from_top, feet_depth, samples=40):
    rise = feet_depth * math.sin(PITCH)
    center = rise + (feet_from_top - height_world / 2) / UNIT
    size = (round(width_world * TEXELS), round(height_world * TEXELS))
    forge.reset(*size, max(width_world, height_world) / UNIT, PITCH, (0, center / math.cos(PITCH)), samples)
    palette.void_light(4.2, 1.8, 0.9)
    return width_world / UNIT


def floor(path):
    span = stage(ground.TILE, 128, 14, 1.9)
    mats = court_materials()
    ground.flagstones(mats, -span / 2, span / 2, 21)
    ground.facade(mats, -span / 2, span / 2)
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = stage(ground.EDGE, 128, 14, 1.9)
    mats = court_materials()
    ground.flagstones(mats, -span / 2 - 4, 2.1, 9, True)
    ground.facade(mats, -span / 2 - 1.385 * 2, 2.0, True)
    dice = random.Random(3)
    for k in range(7):
        size = dice.uniform(0.15, 0.5)
        chunk = forge.box((2.3 + dice.random() * 1.0, dice.uniform(0, 3), -0.6 - k * 0.7), (size, size, size), mats["block"], 0.04, (k, k * 2, k))
        forge.roughen(chunk, 0.1, 0.4)
    forge.render(path)


def court_materials():
    mats = palette.materials()
    mats["ember"] = mats["wall"]
    return mats


def slab(path):
    width = ground.CAP * 2 + ground.SPAN
    stage(width, 60, 7, 0.75)
    mats = court_materials()
    half = width / UNIT / 2
    for k in range(-2, 2):
        forge.box((k * 2.0 + 1.0, 0.8, -0.18), (1.94, 1.6, 0.36), mats["paving"][k % 3], 0.06)
    forge.box((0, 0.05, -0.48), (half * 2 - 0.3, 0.3, 0.20), mats["gold"], 0.05)
    forge.box((0, 0.8, -0.42), (half * 2 - 0.4, 1.3, 0.1), mats["hot"])
    for k in range(-4, 4):
        inner = -2 <= k < 2
        deep = (1.15, 1.55)[k % 2] if inner else (0.35, 0.62, 0.90)[min(k + 4, 3 - k)]
        forge.roughen(forge.box((k + 0.5, 0.7, -0.55 - deep / 2), (0.98, 0.9, deep), mats["ember"], 0.05), 0.16, 0.45, 2)
    for s in (-1, 1):
        forge.box((s * (half - 0.55), -0.06, -0.40), (0.62, 0.25, 0.56), mats["gold"], 0.1)
        forge.box((s * (half - 0.55), -0.2, -0.40), (0.22, 0.12, 0.22), mats["rune"], 0.02, (0, math.pi / 4, 0))
    forge.render(path)


def rocks(path):
    cells, side = 4, 4.0
    forge.reset(cells * 96, 96, cells * side, 0.12, (0, 0), 48)
    palette.void_light(5.0, 3.0, 2.0)
    mats = palette.materials()
    dice = random.Random(31)
    for k in range(cells):
        x = (k - (cells - 1) / 2) * side
        size = (1.35, 0.95, 1.15, 0.7)[k]
        lumps = [forge.roughen(forge.box((x + dice.uniform(-0.3, 0.3), 0, dice.uniform(-0.2, 0.1)), (size * 1.5, size, size * dice.uniform(0.6, 0.9)), mats["wall" if k % 2 else "rock"], 0.12, (dice.random(), dice.random() * 0.5, dice.random() * 3)), 0.45, 0.8, 3)]
        if k in (0, 2):
            lumps.append(forge.box((x, 0, size * 0.55), (size * 1.25, size * 0.9, 0.16), mats["paving"][1], 0.04, (0.05, 0.14 * (k - 1), 0)))
    forge.render(path)
