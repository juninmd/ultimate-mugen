import math
import random

import forge
import layers
import palette

SPAN = 48.0


def scene(width, height, span=SPAN, samples=40):
    forge.reset(width, height, span, 0.0, (0, span * height / width / 2), samples)
    palette.void_light()
    return palette.materials()


def rope(mats, left, right, y, z, sag, thick):
    points = [(left + (right - left) * t, y, z - sag * math.sin(t * math.pi)) for t in (k / 10 for k in range(11))]
    forge.tube(points, [thick * (0.7 + 0.6 * math.sin(k / 10 * math.pi)) for k in range(11)], mats["rope"])
    for k in (2, 4, 6, 8):
        x, _, top = points[k]
        for fold in range(3):
            forge.box((x + (0.16 if fold % 2 else -0.16) * thick * 4, y - 0.1, top - thick * 1.6 - fold * thick * 2.1), (thick * 2.1, 0.05, thick * 2.0), mats["paper"], 0.0, (0, 0.25 if fold % 2 else -0.25, 0))


def torii(mats, spot, half, tall, lean=0.0, broken=False, turn=0.0):
    thick = half * 0.115
    items = []
    keep = items.append
    for side in (-1, 1):
        reach = tall * (0.52 if broken and side == 1 else 1.0)
        keep(forge.tube([(side * half * 1.04, 0, 0), (side * half * 0.96, 0, reach)], [thick * 1.12, thick * 0.92], mats["wood"], 24))
        keep(forge.box((side * half * 1.04, 0, thick * 0.9), (thick * 3.2, thick * 3.2, thick * 1.8), mats["cap"], thick * 0.2))
        for k in range(4 if broken and side == 1 else 0):
            keep(forge.box((side * half + (k - 1.5) * thick * 0.5, 0, reach + thick * (0.2 + 0.4 * (k % 2))), (thick * 0.45, thick * 1.2, thick * (1.2 + k % 3)), mats["wood"], 0.03, (0, 0.1 * (k - 1.5), 0)))
    if broken:
        keep(forge.box((-half * 0.42, 0, tall * 0.99), (half * 1.7, thick * 1.7, thick * 1.7), mats["wood"], thick * 0.15, (0, 0.10, 0)))
        keep(forge.box((-half * 0.46, 0, tall * 1.06), (half * 1.9, thick * 2.4, thick * 0.9), mats["cap"], thick * 0.15, (0, 0.10, 0)))
    else:
        keep(forge.box((0, 0, tall * 0.80), (half * 2.34, thick * 1.1, thick * 1.5), mats["wood"], thick * 0.12))
        keep(forge.box((0, -0.05, tall * 0.90), (thick * 2.0, thick * 1.0, tall * 0.13), mats["gold"], thick * 0.1))
        for layer, key, wide in ((0.0, "wood", 1.32), (1.35, "cap", 1.46)):
            curve = [(half * wide * t, 0, tall + thick * (0.35 + layer) + tall * 0.055 * abs(t) ** 2.4) for t in (k / 8 - 1 for k in range(17))]
            for a, b in zip(curve, curve[1:]):
                keep(forge.box(((a[0] + b[0]) / 2, 0, (a[2] + b[2]) / 2), (abs(b[0] - a[0]) * 1.12, thick * (1.7 + 0.5 * layer), thick * 1.3), mats[key], 0.02, (0, -math.atan2(b[2] - a[2], b[0] - a[0]), 0)))
    pivot = forge.group(items, spot, (0, lean, turn))
    return pivot


def pinnacle(mats, x, y, width, height, seed):
    def point(t, j):
        angle = j * math.tau
        r = (0.62 + 0.38 * (1 - t) ** 1.5) * (1 + 0.16 * math.sin(angle * 3 + seed) + 0.08 * math.sin(angle * 8 + seed * 2)) * (1 if t < 0.999 else 0.05)
        return (r * math.cos(angle) * width, r * math.sin(angle) * width * 0.6, t * height)

    item = forge.surface("pinnacle", point, 40, 80, mats["rock"], False)
    item.location = (x, y, 0)
    return forge.roughen(item, 0.8, 1.1, 1)


def gates(path, width=1536, height=640):
    mats = scene(width, height)
    for k, (x, y, wide, tall, half, gate, lean) in enumerate([(-18.5, 6, 3.6, 4.6, 2.8, 7.6, -0.05), (-8.0, 12, 2.6, 7.4, 1.7, 4.6, 0.09), (1.5, 6, 4.4, 3.0, 3.7, 10.6, 0.03), (12.2, 12, 2.4, 8.2, 1.5, 4.2, -0.12), (20.0, 8, 2.9, 5.4, 2.0, 5.6, 0.06)]):
        pinnacle(mats, x, y, wide, tall, k * 2 + 1)
        torii(mats, (x, y - 0.4, tall - 0.2), half, gate, lean)
        if k in (0, 2):
            rope(mats, x - half, x + half, y - 0.8, tall + gate * 0.74, gate * 0.09, half * 0.075)
    dice = random.Random(8)
    for k in range(16):
        layers.mound(mats, -24 + k * 3.1 + dice.uniform(-1, 1), 3 + k % 3, dice.uniform(1.8, 3.4), dice.uniform(0.7, 2.0), k + 2)
    forge.repeat(SPAN)
    forge.render(path)


def lantern(mats, x, y, tall, lean=0.0):
    w = tall * 0.13
    parts = [
        forge.box((0, 0, w * 0.5), (w * 3.4, w * 3.4, w), mats["block"], w * 0.15),
        forge.tube([(0, 0, w), (0, 0, tall * 0.60)], [w * 0.75, w * 0.62], mats["block"], 16),
        forge.box((0, 0, tall * 0.63), (w * 3.0, w * 3.0, w * 0.7), mats["block"], w * 0.15),
        forge.box((0, 0, tall * 0.76), (w * 1.9, w * 1.9, tall * 0.19), mats["block"], w * 0.1),
        forge.box((0, -w * 0.96, tall * 0.76), (w * 0.95, 0.06, tall * 0.11), mats["lamp"]),
        forge.surface("roof", lambda t, j: (w * (2.5 * (1 - t) ** 1.6 + 0.25) * math.cos(j * math.tau), w * (2.5 * (1 - t) ** 1.6 + 0.25) * math.sin(j * math.tau), tall * 0.86 + t * tall * 0.17), 12, 6, mats["cap"], False),
    ]
    return forge.group(parts, (x, y, 0), (0, lean, 0.3))


def wreck(path, width=1536, height=560):
    mats = scene(width, height)
    torii(mats, (-14.5, 5, -0.2), 4.3, 12.4, 0.05, True)
    torii(mats, (9.6, 6, -0.3), 3.1, 8.8, -0.13)
    rope(mats, 6.0, 12.2, 5.4, 6.2, 1.1, 0.24)
    for x, tall, lean in ((-22.0, 4.2, 0.0), (-6.4, 4.8, 0.06), (1.6, 4.0, -0.22), (17.4, 4.9, 0.0)):
        lantern(mats, x, 3, tall, lean)
    dice = random.Random(21)
    for k in range(12):
        x = -23 + k * 4 + dice.uniform(-1.4, 1.4)
        plate = forge.box((x, dice.uniform(3, 8), 0.7), (dice.uniform(1.4, 3.0), 0.9, dice.uniform(1.8, 4.4)), mats["wall" if k % 3 == 0 else "block"], 0.10, (0, dice.uniform(-0.6, 0.6), dice.uniform(-0.4, 0.4)))
        forge.roughen(plate, 0.35, 0.8, 3)
    for _ in range(44):
        size = dice.uniform(0.3, 1.2)
        forge.roughen(forge.box((dice.uniform(-24, 24), dice.uniform(0.5, 5), size * 0.25), (size * 1.4, size, size), mats["block"], 0.08, (dice.uniform(-0.5, 0.5), dice.uniform(-0.6, 0.6), dice.random() * 3)), 0.3, 0.5)
    forge.repeat(SPAN)
    forge.render(path)


def rod(path, width=192, height=640):
    span = 20.0
    forge.reset(width, height, span, 0.0, (0, span / 2), 64)
    palette.void_light(5.0, 2.6, 1.2)
    mats = palette.materials()
    forge.roughen(forge.box((0, 0, 0.55), (4.4, 3.0, 1.1), mats["block"], 0.16), 0.12, 0.6)
    forge.box((0, 0, 1.45), (3.2, 2.4, 0.7), mats["cap"], 0.14)
    forge.box((0, -1.2, 1.45), (0.7, 0.2, 0.7), mats["rune"], 0.03, (0, math.pi / 4, 0))
    forge.tube([(0, 0, 1.7), (0, 0, 15.2)], [0.46, 0.26], mats["bronze"], 20)
    for z, radius in ((3.4, 0.86), (6.6, 0.76), (9.8, 0.70), (13.0, 0.95)):
        ring = [(radius * math.cos(a), radius * math.sin(a), z) for a in (i / 24 * math.tau for i in range(25))]
        forge.tube(ring, [0.17] * 25, mats["gold"])
        forge.box((0, -0.55, z - 1.0), (0.30, 0.2, 0.62), mats["rune"], 0.02)
    for side in (-1, 1):
        prong = [(0, 0, 14.0), (side * 1.3, 0, 14.4), (side * 1.75, 0, 15.8), (side * 1.45, 0, 17.8)]
        forge.tube(prong, [0.26, 0.24, 0.19, 0.03], mats["gold"])
    forge.tube([(0, 0, 15.0), (0, 0, 16.4), (0, 0, 19.6)], [0.30, 0.40, 0.03], mats["gold"])
    forge.render(path)
