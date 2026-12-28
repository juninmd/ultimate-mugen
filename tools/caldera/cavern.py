import math
import random

import forge
import ground
import heart
import layers
import palette

SPAN = 48.0


def scene(width, height, span=SPAN, samples=40):
    forge.reset(width, height, span, 0.0, (0, span * height / width / 2), samples)
    palette.void_light()
    return palette.materials()


def column(material, x, y, radius, height, lean=0.0):
    def point(t, j):
        angle = math.floor(j * 6 + 1e-6) / 6 * math.tau
        r = radius if t < 0.97 else radius * (1 - (t - 0.97) * 30)
        return (r * math.cos(angle), r * math.sin(angle), t * height)

    item = forge.surface("column", point, 34, 6, material, False)
    item.location, item.rotation_euler = (x, y, -0.4), (0, lean, 0.3)
    return item


def cluster(mats, x, y, count, tall, seed, spread=2.4):
    dice = random.Random(seed)
    for k in range(count):
        a, b = dice.gauss(0, spread), dice.gauss(0, 1.2)
        height = max(0.9, tall * math.exp(-(a * a) / (spread * spread * 2.4)) * dice.uniform(0.7, 1.14))
        column(mats["wall" if k % 4 == 1 else "basalt"], x + a, y + b, dice.uniform(0.72, 0.98), height, dice.uniform(-0.03, 0.03))


def pour(mats, x, y, wide, top):
    def point(t, j):
        return (x + (j - 0.5) * wide * (0.7 + 0.5 * t) + 0.12 * math.sin(t * 7), y + 0.25 * math.sin(j * 9 + t * 5) + (1 - t) ** 3 * 1.6, top * (1 - t) - 0.4)

    forge.surface("pour", point, 40, 16, mats["lava"], True, False)
    for k in range(3):
        column(mats["basalt"], x + (k - 1) * wide * 0.62, y + 1.6 + 0.2 * (k % 2), wide * 0.52, top + 0.3 + 0.7 * (k % 2))
    forge.roughen(forge.box((x, y + 0.5, top - 0.45), (wide * 1.5, 1.5, 0.7), mats["wall"], 0.12), 0.2, 0.5)


def spires(path, width=1536, height=640):
    mats = scene(width, height)
    for k, (x, count, tall, spread) in enumerate(((-19.5, 17, 14.5, 2.4), (-9.0, 11, 7.0, 2.0), (0.8, 12, 9.4, 2.0), (10.4, 16, 16.2, 2.3), (19.6, 10, 6.4, 2.0))):
        cluster(mats, x, 8 + k % 2 * 3, count, tall, k * 7 + 2, spread)
    pour(mats, -14.8, 8.4, 1.9, 8.6)
    pour(mats, 5.6, 9.0, 1.5, 7.6)
    pour(mats, 14.9, 8.4, 1.3, 6.4)
    dice = random.Random(8)
    for k in range(15):
        layers.mound(mats, -24 + k * 3.3 + dice.uniform(-1, 1), 3 + k % 3, dice.uniform(1.8, 3.2), dice.uniform(0.6, 1.7), k + 2)
    forge.repeat(SPAN)
    forge.render(path)


def skull(mats, spot, size, lean, turn):
    def head(t, j):
        tilt, angle = t * math.pi, j * math.tau
        x, y, z = math.sin(tilt) * math.cos(angle), math.sin(tilt) * math.sin(angle), math.cos(tilt)
        jaw = 1 - 0.30 * max(0.0, -z)
        return (1.9 * x * jaw, 2.0 * y, 1.85 * z)

    parts = [forge.roughen(forge.surface("skull", head, 40, 60, mats["bone"]), 0.22, 0.7, 0)]
    for s in (-1, 1):
        parts.append(ball((s * 0.78, -1.60, 0.10), (0.52, 0.45, 0.46), mats["rock"]))
        parts.append(ball((s * 0.78, -1.86, 0.06), (0.22, 0.22, 0.20), mats["rune"]))
        parts.append(ball((s * 0.80, -1.62, 0.66), (0.86, 0.50, 0.26), mats["bone"], (0, s * -0.36, 0)))
        parts.append(forge.tube([(s * 1.3, -0.2, 1.1), (s * 2.7, -0.3, 1.5), (s * 3.5, -0.5, 2.8), (s * 3.2, -0.8, 4.4)], [0.56, 0.50, 0.32, 0.03], mats["gold"], 20))
        parts.append(forge.tube([(s * 0.92, -1.75, -1.0), (s * 0.98, -2.0, -1.7), (s * 0.80, -2.1, -2.5)], [0.26, 0.20, 0.02], mats["bone"], 12))
    for k in range(5):
        x = (k - 2) * 0.34
        parts.append(forge.tube([(x, -1.80, -1.0), (x, -1.95, -1.3), (x, -1.95, -1.65)], [0.15, 0.12, 0.02], mats["bone"], 10))
    parts.append(ball((0, -1.92, -0.45), (0.22, 0.2, 0.34), mats["rock"]))
    return forge.group(parts, spot, (0, lean, turn), size)


def ball(center, size, material, turn=(0, 0, 0)):
    item = forge.surface("ball", lambda t, j: (size[0] * math.sin(t * math.pi) * math.cos(j * math.tau), size[1] * math.sin(t * math.pi) * math.sin(j * math.tau), size[2] * math.cos(t * math.pi)), 20, 28, material)
    item.location, item.rotation_euler = center, turn
    return item


def stake(mats, x, y, tall, lean):
    parts = [
        forge.tube([(0, 0, -1), (0, 0, tall * 0.7), (0, 0, tall)], [0.52, 0.46, 0.34], mats["iron"], 18),
        forge.box((0, 0, 0.5), (2.0, 1.8, 1.3), mats["block"], 0.16),
        forge.tube([(-0.02, 0, tall), (0, 0, tall + 0.8), (0, 0, tall + 1.9)], [0.62, 0.40, 0.02], mats["gold"], 14),
    ]
    for z in (1.6, tall * 0.58, tall * 0.9):
        parts.append(forge.tube([(0.66 * math.cos(a), 0.66 * math.sin(a), z) for a in (k / 16 * math.tau for k in range(17))], [0.17] * 17, mats["gold"]))
    return forge.group(parts, (x, y, 0), (0, lean, 0))


def shackles(path, width=1536, height=560):
    mats = scene(width, height)
    posts = ((-21.0, 9.4, -0.05), (-9.5, 7.6, 0.07), (4.0, 10.4, -0.03), (15.5, 8.0, 0.06))
    for x, tall, lean in posts:
        stake(mats, x, 5, tall, lean)
    tops = [(x + math.sin(lean) * tall, 4.6, tall * 0.9) for x, tall, lean in posts]
    tops.append((tops[0][0] + SPAN, 4.6, tops[0][2]))
    for k, (start, end) in enumerate(zip(tops, tops[1:])):
        heart.chain(mats["iron"], start, end, (2.6, 3.4, 2.4, 1.6)[k], 0.44)
    skull(mats, (-2.6, 4.0, 1.9), 1.35, 0.20, 0.35)
    skull(mats, (22.0, 5.0, 1.1), 0.95, -0.34, -0.45)
    dice = random.Random(21)
    for k in range(11):
        x = -23 + k * 4.3 + dice.uniform(-1.2, 1.2)
        slab = forge.box((x, dice.uniform(3, 8), 0.5), (dice.uniform(1.4, 3.2), 0.9, dice.uniform(1.2, 3.0)), mats["wall" if k % 2 else "block"], 0.10, (0, dice.uniform(-0.6, 0.6), dice.uniform(-0.4, 0.4)))
        forge.roughen(slab, 0.35, 0.8, 3)
    for _ in range(40):
        size = dice.uniform(0.3, 1.1)
        forge.roughen(forge.box((dice.uniform(-24, 24), dice.uniform(0.5, 5), size * 0.25), (size * 1.4, size, size), mats["block"], 0.08, (dice.uniform(-0.5, 0.5), dice.uniform(-0.6, 0.6), dice.random() * 3)), 0.3, 0.5)
    forge.repeat(SPAN)
    forge.render(path)


def vent(path):
    wide, tall = 150.0, 44.0
    rise = 1.4 * math.sin(ground.PITCH)
    center = rise + (22 - tall / 2) / ground.UNIT
    forge.reset(round(wide * 4), round(tall * 4), wide / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 64)
    palette.void_light(4.6, 2.4, 1.6)
    mats = palette.materials()

    def lip(t, j):
        angle = j * math.tau
        jag = 1 + 0.07 * math.sin(angle * 5 + 1) + 0.05 * math.sin(angle * 11)
        r = 2.15 + 1.15 * t
        return (r * jag * math.cos(angle), 1.4 + r * jag * math.sin(angle) * 0.46, 0.55 * math.sin(min(1.0, t * 1.5) * math.pi) ** 0.8 * jag - 0.05)

    forge.roughen(forge.surface("lip", lip, 16, 90, mats["wall"], False), 0.20, 0.5, 1)
    forge.surface("pool", lambda t, j: (2.4 * t * math.cos(j * math.tau), 1.4 + 1.12 * t * math.sin(j * math.tau), 0.10), 8, 60, mats["lava"])
    dice = random.Random(5)
    for k in range(17):
        a = k / 17 * math.tau + dice.uniform(-0.1, 0.1)
        size = dice.uniform(0.22, 0.52)
        forge.roughen(forge.box((3.1 * math.cos(a), 1.4 + 1.42 * math.sin(a), size * 0.35), (size * 1.3, size, size * 1.2), mats["block"], 0.06, (dice.uniform(-0.4, 0.4), 0.5 * math.cos(a), dice.random() * 3)), 0.14, 0.35)
    forge.render(path)
