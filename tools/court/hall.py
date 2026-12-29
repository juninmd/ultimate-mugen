import random

import forge
import ground
import kit
import palette
import valdric

SPAN = 48.0


def halberd(mats, x, y, lean):
    parts = [forge.tube([(0, 0, 0.6), (0, 0, 9.6)], [0.09, 0.08], mats["wood"], 8)]
    parts.append(kit.shape([(-0.10, 8.6), (0.10, 8.6), (0.16, 9.8), (0, 11.6), (-0.16, 9.8)], -0.06, 0.12, mats["edge"]))
    parts.append(kit.shape([(0.08, 8.2), (0.95, 7.8), (1.25, 8.8), (0.95, 9.7), (0.08, 9.3)], -0.05, 0.10, mats["edge"]))
    parts.append(kit.shape([(-0.08, 8.5), (-0.80, 8.9), (-0.08, 9.2)], -0.05, 0.10, mats["edge"]))
    forge.group(parts, (x, y, 0), (0, lean, 0))


def pier(mats, x):
    valdric.column(x, 3.0, 24.0, mats["ashlar"][1], mats["gold"])
    kit.lathe([(1.02, 6.4), (1.16, 6.6), (1.02, 6.8)], (x, 3.0, 0), mats["iron"], 24)
    for s in (-1, 1):
        forge.tube([(x + s * 0.9, 2.2, 6.5), (x + s * 1.7, 1.9, 6.6), (x + s * 1.8, 1.9, 7.1)], [0.10, 0.10, 0.08], mats["iron"], 8)
        kit.lathe([(0.10, 0), (0.42, 0.35), (0.42, 0.5), (0.05, 0.5)], (x + s * 1.8, 1.9, 7.0), mats["iron"], 12)
        kit.lathe([(0.02, 0), (0.30, 0.35), (0.20, 0.8), (0.02, 1.5)], (x + s * 1.8, 1.8, 7.4), mats["flame"], 10)


def stall(mats, x):
    dice = random.Random(5)
    for k in range(6):
        halberd(mats, x - 3.6 + k * 1.44, 3.4, dice.uniform(-0.03, 0.03))
    forge.box((x, 3.1, 1.0), (9.0, 1.0, 0.3), mats["wood"], 0.06)
    forge.box((x, 3.1, 4.6), (9.0, 0.7, 0.26), mats["wood"], 0.06)
    for s in (-1, 1):
        forge.box((x + s * 4.4, 3.1, 2.6), (0.36, 0.9, 5.2), mats["iron"], 0.06)
    valdric.banner(x, 4.4, 20.5, mats["cloth"], mats["gold"], 9.4, 3.6)


def rail(mats, left, right):
    k, x = 0, left + 0.5
    while x < right:
        kit.lathe([(0.26, 0), (0.26, 0.14), (0.11, 0.3), (0.20, 0.8), (0.11, 1.4), (0.24, 1.7), (0.24, 1.9)], (x, 2.6, 0), mats["iron"], 12)
        x += 1.0
        k += 1
    forge.box(((left + right) / 2, 2.6, 2.0), (right - left, 0.7, 0.28), mats["ashlar"][2], 0.07)
    forge.box(((left + right) / 2, 2.2, 2.0), (right - left, 0.06, 0.09), mats["gold"], 0.02)


def arcade(path, width=1536, height=680):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2 - 2.0), 48)
    palette.hall_light(2.4, 2.2, 1.2)
    mats = palette.materials()
    for s in (-1, 1):
        pier(mats, s * 14.0)
        kit.lamp((s * 14.0, 0.2, 8.4), (1.0, 0.50, 0.20), 420, 0.6)
    stall(mats, 24.0)
    rail(mats, -24 + 11.6, -24 + 34.4 + 2.0)
    forge.box((0, 3.4, -1.4), (SPAN, 3.0, 2.8), mats["slate"][1], 0.0)
    forge.follow_objects()
    forge.repeat(SPAN)
    forge.render(path)


def flags(mats, left, right):
    dice = random.Random(8)
    step, k, x = 1.385, 0, left
    while x < right - 0.05:
        for lane in range(3):
            tone = mats["ashlar"][1 + (dice.random() < 0.25)] if (k // 2 + lane) % 2 == 0 else mats["slate"][dice.randrange(2)]
            forge.box((x + step / 2, 0.70 + lane * 1.40, -0.25), (step - 0.05, 1.36, 0.5), tone, 0.04, (dice.uniform(-0.010, 0.010), 0, 0))
        x += step
        k += 1


def cornice(mats, left, right, beat=0):
    middle, wide = (left + right) / 2, right - left
    forge.box((middle, 2.6, -4.6), (wide, 4.2, 8.2), mats["black"])
    forge.box((middle, -0.10, -0.62), (wide, 0.6, 0.30), mats["edge"], 0.07)
    forge.box((middle, 0.25, -1.15), (wide, 0.7, 0.80), mats["iron"], 0.05)
    forge.box((middle, -0.02, -1.62), (wide, 0.5, 0.16), mats["gold"], 0.04)
    x, k = left + 1.385, 0
    while x < right - 0.5:
        if k % 4 == beat:
            kit.shape([(x + a, -2.55 + b) for a, b in valdric.star(0.56)], -0.42, 0.14, mats["blood"])
            kit.ring((x, -0.30, -2.55), 0.74, 0.12, 0.10, mats["gold"], sides=36)
        elif k % 2 == beat % 2:
            for dz in (-2.0, -3.1):
                kit.lathe([(0.02, 0.16), (0.16, 0.08), (0.18, 0)], (x, -0.30, dz), mats["edge"], 10)
        x += 1.385
        k += 1
    k = 0
    while left + k * 2.77 < right - 0.01:
        forge.box((left + k * 2.77 + 1.385, 0.55, -5.0), (2.70, 0.9, 6.6), mats["ashlar"][k % 2], 0.08)
        k += 1


def slab(width_world):
    from math import cos, sin

    rise = 1.9 * sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / cos(ground.PITCH)), 40)
    palette.hall_light(2.7, 1.6, 1.0)
    return width_world / ground.UNIT


def floor(path):
    span = slab(ground.TILE)
    mats = palette.materials()
    flags(mats, -span / 2, span / 2)
    cornice(mats, -span / 2, span / 2)
    forge.follow_objects()
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = slab(ground.EDGE)
    mats = palette.materials()
    flags(mats, -span / 2 - 1.385, 2.2)
    cornice(mats, -span / 2 - 1.385, 2.2, 3)
    forge.box((2.5, 2.0, -2.4), (0.9, 4.6, 5.8), mats["ashlar"][2], 0.10)
    forge.box((2.5, 2.0, 0.6), (1.1, 4.8, 0.3), mats["gold"], 0.06)
    forge.render(path)
