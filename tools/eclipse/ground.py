import math
import random

import forge
import layers

UNIT = 20.0
TEXELS = 2.0
PITCH = math.radians(20)
TILE = 554.0
EDGE = 140.0
CAP = 40.0
SPAN = 80.0
LANES = ((0.0, 1.15), (1.2, 1.35), (2.6, 1.6))


def stage(width_world, height_world, feet_from_top, feet_depth, center_x, samples=40):
    span = width_world / UNIT
    rise = feet_depth * math.sin(PITCH)
    center = rise + (feet_from_top - height_world / 2) / UNIT
    forge.reset(round(width_world * TEXELS), round(height_world * TEXELS), max(width_world, height_world) / UNIT, PITCH, (center_x, center / math.cos(PITCH)), samples)
    forge.sun((0.35, 0.60, -0.70), (0.80, 0.66, 1.0), 2.3)
    forge.sun((-0.45, -0.80, -0.30), (1.0, 0.40, 0.20), 5.0)
    forge.sun((0.1, 0.8, 0.55), (1.0, 0.25, 0.08), 0.8)
    return span


def flagstones(mats, left, right, seed, crumble=False):
    dice = random.Random(seed)
    for lane, (depth, size) in enumerate(LANES):
        x = left - (0.9 * lane)
        while x < right - 0.2:
            wide = min(dice.choice((2.2, 2.77, 3.3)), right - x)
            if right - x - wide < 0.9:
                wide = right - x
            fall = max(0.0, (x + wide - (right - 3.6)) / 3.6) if crumble else 0.0
            if fall > 0.6 and lane != 1:
                x += wide
                continue
            sink = dice.uniform(0.0, 0.07) + fall * fall * 0.5
            tilt = (dice.uniform(-0.03, 0.03), fall * 0.22 + dice.uniform(-0.008, 0.008), 0)
            forge.box((x + wide / 2, depth + size / 2, -0.3 - sink), (wide - 0.07, size - 0.07, 0.6), dice.choice(mats["paving"]), 0.07, tilt)
            x += wide


def facade(mats, left, right, crumble=False):
    middle, wide = (left + right) / 2, right - left
    solid = right - (4.6 if crumble else 0.0)
    forge.box(((left + solid) / 2, 2.2, -0.55), (solid - left, 4.0, 0.3), mats["hot"])
    forge.box((middle, 0.0, -0.80), (wide, 0.5, 0.26), mats["gold"], 0.05)
    x, k = left, 0
    while x < right - 0.01:
        gone = crumble and x > right - 3.0
        deep = 5.6 if not gone else 5.6 - (x - right + 3.0) * 1.2
        forge.roughen(forge.box((x + 0.6925, 0.35, -0.95 - deep / 2), (1.33, 0.7, deep), mats["ember"], 0.05), 0.16, 0.6, 2)
        if k % 5 == 0:
            forge.box((x + 0.6925, -0.12, -1.75), (0.95, 0.3, 1.3), mats["block"], 0.10)
            forge.box((x + 0.6925, -0.32, -1.75), (0.40, 0.12, 0.40), mats["rune"], 0.02, (0, math.pi / 4, 0))
        x += 1.385
        k += 1


def materials():
    mats = layers.palette()
    mats["hot"] = forge.glow("hot", (1.0, 0.16, 0.03), 0.75)
    mats["rune"] = forge.glow("rune", (1.0, 0.13, 0.03), 3.0)
    mats["paving"] = [forge.stone(f"paving{k}", (0.050 * v, 0.040 * v, 0.062 * v), (0.27 * v, 0.215 * v, 0.27 * v), scale=2.6, bump=0.8, squash=0.36) for k, v in enumerate((0.8, 1.0, 1.25))]
    mats["ember"] = forge.stone("wall", (0.018, 0.012, 0.024), (0.105, 0.070, 0.100), cracks=2.6, scale=1.5, bump=0.9)
    return mats


def floor(path):
    span = stage(TILE, 128, 14, 1.9, 0)
    mats = materials()
    flagstones(mats, -span / 2, span / 2, 4)
    facade(mats, -span / 2, span / 2)
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = stage(EDGE, 128, 14, 1.9, 0)
    mats = materials()
    flagstones(mats, -span / 2 - 4, 2.1, 9, True)
    facade(mats, -span / 2 - 1.385 * 2, 2.0, True)
    dice = random.Random(3)
    for k in range(7):
        size = dice.uniform(0.15, 0.5)
        forge.roughen(forge.box((2.3 + dice.random() * 1.0, dice.uniform(0, 3), -0.6 - k * 0.7), (size, size, size), mats["block"], 0.04, (k, k * 2, k)), 0.1, 0.4)
    forge.render(path)


def slab(path):
    width = CAP * 2 + SPAN
    stage(width, 44, 7, 0.75, 0)
    mats = materials()
    half = width / UNIT / 2
    for k in range(-2, 2):
        forge.box((k * 2.0 + 1.0, 0.8, -0.18), (1.94, 1.6, 0.36), mats["paving"][k % 3], 0.06)
    forge.box((0, 0.05, -0.50), (half * 2 - 0.3, 0.3, 0.22), mats["gold"], 0.05)
    forge.box((0, 0.8, -0.42), (half * 2 - 0.4, 1.3, 0.1), mats["hot"])
    for k in range(-3, 3):
        x = k + 0.5
        inner = -2 <= k < 2
        deep = (0.75, 1.05)[k % 2] if inner else (0.55 if k in (-3, 2) else 0.28)
        forge.roughen(forge.box((x, 0.7, -0.6 - deep / 2), (0.98, 0.9, deep), mats["ember"], 0.05), 0.10, 0.4, 2)
    for s in (-1, 1):
        forge.box((s * (half - 0.55), -0.06, -0.42), (0.62, 0.25, 0.62), mats["gold"], 0.1)
        forge.box((s * (half - 0.55), -0.2, -0.42), (0.22, 0.12, 0.22), mats["rune"], 0.02, (0, math.pi / 4, 0))
    forge.render(path)


def chain(path):
    size = 0.40
    period = size * 1.45 * 2
    forge.reset(round(0.8 * UNIT * TEXELS), round(period * UNIT * TEXELS), period, 0.0, (0, 0), 64)
    forge.eclipse_light(6.0, 1.5, 1.0)
    layers.chain(materials(), 0, 0, -period * 3, period * 3, size)
    forge.render(path)
