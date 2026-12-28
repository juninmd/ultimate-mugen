import math
import random

import forge
import ground
import kit
import palette
import valdric

SPAN = 48.0


def rocks(mats, x, y, z, wide, deep, seed, count=16):
    dice = random.Random(seed)
    for k in range(count):
        along = (k + 0.5) / count * 2 - 1
        fall = deep * (1 - along * along) ** 0.7 * dice.uniform(0.55, 1.0)
        size = wide / count * 2.6
        forge.roughen(forge.box((x + along * wide / 2, y + dice.uniform(-0.6, 0.8), z - fall / 2), (size, 2.6, fall + 0.4), mats["rubble"], 0.2, (dice.uniform(-0.1, 0.1), dice.uniform(-0.12, 0.12), dice.uniform(-0.3, 0.3))), 0.5, 1.0, 3)


def seat(path):
    forge.reset(1280, 1100, 30.0, 0.03, (0, 4.4), 72)
    palette.sky_light(3.0, 2.6, 2.6)
    mats = palette.materials()
    valdric.throne(0, mats["marble"][1], mats["gold"], mats["cloth"], mats["black"], mats["star"])
    rocks(mats, 0, 2.0, 0.1, 17.0, 6.0, 3, 20)
    for s, tall in ((-1, 5.2), (1, 7.6)):
        valdric.column(s * 6.6, 2.4, tall, mats["marble"][1], mats["gold"])
    forge.render(path)


def drape(mats, x, y, top, wide, tall, phase):
    def cloth(t, j):
        wave = 0.55 * math.sin(t * 7 + phase) * t
        return (x + (j - 0.5) * wide * (1 - 0.12 * t) + wave, y - 0.35 * math.sin(j * 9 + t * 5 + phase), top + t * tall)

    def seam(side):
        return [(x + side * wide / 2 * (1 - 0.12 * t) + 0.55 * math.sin(t * 7 + phase) * t, y - 0.35 * math.sin((side + 1) / 2 * 9 + t * 5 + phase) - 0.05, top + t * tall) for t in (k / 14 for k in range(15))]

    forge.surface("cloth", cloth, 40, 26, mats["cloth"], True, False)
    for side in (-1, 1):
        forge.tube(seam(side), [0.10] * 15, mats["gold"], 8)
    kit.shape([(x + 0.55 * math.sin(0.45 * 7 + phase) * 0.45 + a, top + tall * 0.45 + b) for a, b in valdric.star(0.95)], y - 0.75, 0.10, mats["gold"])


def ruins(path, width=1536, height=680):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2 - 2.0), 44)
    palette.sky_light(2.8, 2.6, 2.0)
    mats = palette.materials()
    dice = random.Random(6)
    for x, tall, lean in ((-20.5, 13.0, -0.05), (-12.6, 8.4, 0.09), (-2.8, 14.6, 0.03), (7.4, 6.2, -0.13), (14.6, 12.0, 0.06)):
        before = set(forge.bpy.context.scene.objects)
        valdric.column(0, 0, tall, mats["marble"][dice.randrange(3)], mats["gold"])
        fresh = [o for o in forge.bpy.context.scene.objects if o not in before]
        forge.group(fresh, (x, 4.0, dice.uniform(-0.4, 0.4)), (0, lean, 0), 1.25)
        rocks(mats, x, 4.0, 0.2, 5.2, 2.2, int(tall * 10), 7)
    for left, right, tall, lean in ((-21.8, -13.0, 15.2, 0.10), (-3.6, 5.0, 17.4, 0.05)):
        beam = forge.box(((left + right) / 2, 4.0, tall), (right - left, 2.0, 1.3), mats["marble"][1], 0.12, (0, lean, 0))
        forge.roughen(beam, 0.18, 0.7, 3)
        forge.box(((left + right) / 2, 2.9, tall + 0.1), (right - left - 0.4, 0.2, 0.34), mats["gold"], 0.04, (0, lean, 0))
    for x, top, wide, tall, phase in ((-16.6, 3.6, 2.7, 8.2, 0.4), (-7.4, 1.4, 2.4, 6.8, 2.0), (3.0, 4.6, 2.9, 8.8, 3.4), (11.0, 2.0, 2.3, 6.4, 5.0), (20.0, 3.0, 2.7, 8.0, 1.2)):
        drape(mats, x, 2.0, top, wide, tall, phase)
    for k in range(48):
        if k % 9 in (3, 4):
            continue
        parts = [kit.lathe([(0.30, 0), (0.30, 0.16), (0.12, 0.3), (0.27, 0.8), (0.14, 1.5), (0.26, 1.8), (0.26, 2.0)], (0, 0, 0), mats["marble"][1], 14)]
        forge.group(parts, (-23.5 + k, 2.6, 0), (0, dice.uniform(-0.06, 0.06), 0))
    for run in range(5):
        left = -23.5 + run * 9 + 4.6
        rail = forge.box((left + 3.0, 2.6, 2.15), (7.0, 0.7, 0.34), mats["marble"][2], 0.08, (0, dice.uniform(-0.02, 0.02), 0))
        forge.roughen(rail, 0.07, 0.5, 3)
        forge.box((left + 3.0, 2.2, 2.15), (6.8, 0.06, 0.10), mats["gold"], 0.02)
    forge.repeat(SPAN)
    forge.render(path)


def checker(mats, left, right, crumble=False):
    dice = random.Random(8)
    step, k = 1.385, 0
    x = left
    while x < right - 0.05:
        fall = max(0.0, (x + step - (right - 3.6)) / 3.6) if crumble else 0.0
        for lane in range(3):
            if fall > 0.55 and dice.random() < 0.55:
                continue
            tone = mats["marble"][1 + (dice.random() < 0.3)] if (k + lane) % 2 == 0 else mats["slate"][dice.randrange(2)]
            tilt = (dice.uniform(-0.012, 0.012), fall * 0.25 * dice.random(), 0)
            forge.box((x + step / 2, 0.70 + lane * 1.40, -0.25 - fall * fall * 0.5 * dice.random()), (step - 0.05, 1.36, 0.5), tone, 0.04, tilt)
        x += step
        k += 1


def cornice(mats, left, right, crumble=False):
    solid = right - (2.6 if crumble else 0.0)
    middle, wide = (left + solid) / 2, solid - left
    forge.box((middle, -0.10, -0.62), (wide, 0.6, 0.30), mats["gold"], 0.07)
    forge.box((middle, 0.25, -1.15), (wide, 0.7, 0.80), mats["marble"][1], 0.06)
    forge.box((middle, -0.02, -1.62), (wide, 0.5, 0.16), mats["gold"], 0.04)
    x, k = left + 1.385, 0
    while x < solid - 0.5:
        if k % 2 == 0:
            kit.shape([(x + a, -2.55 + b) for a, b in valdric.star(0.66)], -0.42, 0.14, mats["star"])
            kit.ring((x, -0.30, -2.55), 0.84, 0.12, 0.10, mats["gold"], sides=36)
        x += 2.77
        k += 1
    dice = random.Random(4)
    k = 0
    while left + k * 0.92 < solid:
        deep = dice.uniform(2.6, 4.9)
        forge.roughen(forge.box((left + k * 0.92 + 0.46, 0.55, -1.6 - deep / 2), (1.02, 0.9, deep), mats["rubble"], 0.08, (0, dice.uniform(-0.06, 0.06), 0)), 0.30, 0.6, 3)
        k += 1


def slab(width_world):
    rise = 1.9 * math.sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 40)
    palette.sky_light(3.0, 1.7, 1.5)
    return width_world / ground.UNIT


def floor(path):
    span = slab(ground.TILE)
    mats = palette.materials()
    checker(mats, -span / 2, span / 2)
    cornice(mats, -span / 2, span / 2)
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = slab(ground.EDGE)
    mats = palette.materials()
    checker(mats, -span / 2 - 1.385, 2.2, True)
    cornice(mats, -span / 2 - 1.385, 3.2, True)
    forge.render(path)
