import math
import random

import forge
import palette

SPAN = 48.0
ROBES = ((0.55, 0.10, 0.14), (0.10, 0.20, 0.55), (0.60, 0.38, 0.06), (0.10, 0.42, 0.34), (0.40, 0.12, 0.50), (0.62, 0.60, 0.66))
SIGNS = ((1.0, 0.25, 0.30), (0.15, 0.75, 1.0), (1.0, 0.70, 0.15), (0.35, 1.0, 0.55))


def scene(width, height, span, pitch=0.0, samples=48):
    forge.reset(width, height, span, pitch, (0, span * height / width / 2 / math.cos(pitch)), samples)
    palette.void_light()
    return palette.materials()


def arc(mats, key, middle, radius, sweep, low, high, thick):
    rows = [(radius, low), (radius, high), (radius + thick, high), (radius + thick, low), (radius, low)]

    def point(t, j):
        r, z = rows[round(t * 4)]
        a = math.pi / 2 + (j - 0.5) * sweep
        return (middle[0] - r * math.cos(a), middle[1] + r * math.sin(a), middle[2] + z)

    for j in (0.0, 1.0):
        forge.mesh("cap", [point(k / 4, j) for k in range(4)], [(0, 1, 2, 3)], mats[key])
    return forge.surface("arc", point, 5, 48, mats[key], False, False)


def spectator(robes, dice, spot, scale):
    robe = dice.choice(robes)
    outline = (0.27, 0.24, 0.21, 0.23, 0.33, 0.36, 0.24, 0.08)
    body = forge.surface("body", lambda t, j: (outline[round(t * 7)] * math.cos(j * math.tau), outline[round(t * 7)] * 0.62 * math.sin(j * math.tau), t * 0.98), 8, 14, robe)
    head = forge.surface("head", lambda t, j: (0.17 * math.sin(t * math.pi) * math.cos(j * math.tau), 0.17 * math.sin(t * math.pi) * math.sin(j * math.tau), 1.10 - 0.19 * math.cos(t * math.pi)), 9, 14, dice.choice(robes))
    parts = [body, head]
    if dice.random() < 0.3:
        horns = [forge.tube([(s * 0.10, 0, 1.2), (s * 0.24, 0, 1.36), (s * 0.20, 0, 1.55)], [0.05, 0.04, 0.015], robe) for s in (-1, 1)]
        parts += horns
    forge.group(parts, spot, (0, 0, 0), scale * dice.uniform(0.88, 1.15))


def emblem(mats, sign, spot, size):
    ring = lambda r: [(r * math.cos(a), 0, r * math.sin(a)) for a in (k / 24 * math.tau for k in range(25))]
    parts = [
        forge.surface("disc", lambda t, j: (size * t * math.cos(j * math.tau), 0.1, size * t * math.sin(j * math.tau)), 4, 40, mats["marble"]),
        forge.tube(ring(size), [size * 0.09] * 25, mats["gold"]),
        forge.tube(ring(size * 0.62), [size * 0.045] * 25, sign),
    ]
    for k in range(4):
        a = k * math.pi / 2 + math.pi / 4
        parts.append(forge.box((size * 0.62 * math.cos(a), -0.05, size * 0.62 * math.sin(a)), (size * 0.26,) * 3, sign, 0.02, (0, math.pi / 4, 0)))
    return forge.group(parts, spot)


def grandstand(mats, robes, sign, spot, scale, seed):
    dice = random.Random(seed)
    x, y, z = spot
    for tier in range(4):
        radius, lift = (3.4 + tier * 0.95) * scale, tier * 0.95 * scale
        arc(mats, "marble", (x, y, z), radius, 2.2, lift - 0.8 * scale, lift, 1.0 * scale)
        arc(mats, "gold", (x, y - 0.02, z), radius - 0.05 * scale, 2.2, lift - 0.13 * scale, lift + 0.03 * scale, 0.12 * scale)
        count = 7 + tier
        for k in range(count):
            if dice.random() < 0.12:
                continue
            a = math.pi / 2 + ((k + 0.5) / count - 0.5) * 2.0
            r = radius + 0.5 * scale
            spectator(robes, dice, (x - r * math.cos(a), y + r * math.sin(a), z + lift), 1.05 * scale)
    top = 3.8 * scale
    for s in (-1, 1):
        px = x + s * 4.9 * scale
        forge.tube([(px, y + 3.6 * scale, z - 1.0 * scale), (px, y + 3.6 * scale, z + 5.6 * scale)], [0.30 * scale] * 2, mats["marble"])
        forge.box((px, y + 3.6 * scale, z + 5.8 * scale), (0.95 * scale, 0.95 * scale, 0.4 * scale), mats["gold"], 0.06)
        forge.box((px, y + 3.6 * scale, z + 6.4 * scale), (0.5 * scale,) * 3, sign, 0.04, (0, math.pi / 4, 0))
    emblem(mats, sign, (x, y + 7.0 * scale, z + top + 1.7 * scale), 1.75 * scale)

    def keel(t, j):
        a = j * math.tau
        r = (1 - t) ** 0.65 * (1 + 0.16 * math.sin(a * 5 + seed) + 0.08 * math.sin(a * 11 + seed))
        return (r * math.cos(a) * 5.4 * scale, r * math.sin(a) * 3.0 * scale, -t * 3.6 * scale)

    base = forge.surface("keel", keel, 26, 70, mats["wall"], False)
    base.location = (x, y + 4.2 * scale, z - 0.75 * scale)
    forge.roughen(base, 0.8 * scale, 1.0, 1)


def stands(path, width=1536, height=640):
    mats = scene(width, height, SPAN, 0.16)
    robes = [forge.stone(f"robe{k}", tuple(c * 0.12 for c in color), tuple(c * 0.42 for c in color), scale=2.0, bump=0.2) for k, color in enumerate(ROBES)]
    signs = [forge.glow(f"sign{k}", color, 2.0) for k, color in enumerate(SIGNS)]
    grandstand(mats, robes, signs[0], (-17.6, 4, 7.2), 1.02, 5)
    grandstand(mats, robes, signs[1], (-5.2, 14, 11.6), 0.70, 6)
    grandstand(mats, robes, signs[2], (7.2, 4, 6.6), 1.08, 7)
    grandstand(mats, robes, signs[3], (18.4, 14, 11.2), 0.72, 8)
    forge.repeat(SPAN)
    forge.render(path)


def orb(mats, amber, star, spot, radius, points):
    x, y, z = spot
    ball = forge.surface("orb", lambda t, j: (radius * math.sin(t * math.pi) * math.cos(j * math.tau), radius * math.sin(t * math.pi) * math.sin(j * math.tau), -radius * math.cos(t * math.pi)), 48, 72, amber)
    ball.location = spot
    ring = 0.0 if points == 1 else 0.40 * radius
    for k in range(points):
        a = math.pi / 2 + k * math.tau / points
        cx, cz = x + ring * math.cos(a), z + ring * math.sin(a)
        size = radius * (0.34 if points == 1 else 0.19)
        rim = [(cx + size * (1 if i % 2 == 0 else 0.42) * math.cos(math.pi / 2 + i * math.pi / 5), y - radius * 1.02, cz + size * (1 if i % 2 == 0 else 0.42) * math.sin(math.pi / 2 + i * math.pi / 5)) for i in range(10)]
        forge.mesh("star", rim + [(cx, y - radius * 1.02, cz)], [(i, (i + 1) % 10, 10) for i in range(10)], star)


def orbs(path, width=1536, height=448):
    mats = scene(width, height, SPAN)
    amber = forge.stone("amber", (0.62, 0.17, 0.01), (1.0, 0.50, 0.05), scale=0.35, bump=0.05, rough=0.16)
    star = forge.glow("star", (0.85, 0.05, 0.03), 1.0)
    spots = [(-20.5, 6.4, 2.5), (-13.6, 10.2, 1.7), (-6.6, 7.0, 2.0), (0.6, 10.9, 1.5), (7.6, 5.6, 2.9), (14.6, 10.0, 1.9), (20.4, 6.2, 1.6)]
    for k, (x, z, radius) in enumerate(spots):
        orb(mats, amber, star, (x, 10, z), radius, k + 1)
    forge.render(path)


def pillar(path, width=224, height=1024):
    span = 32.0
    forge.reset(width, height, span, 0.0, (0, span / 2), 48)
    palette.void_light()
    mats = palette.materials()

    def shaft(t, j):
        a = j * math.tau
        r = 1.75 * (1 - 0.05 * abs(math.sin(a * 9)) ** 0.6)
        return (r * math.cos(a), r * math.sin(a), t * 27.5)

    forge.surface("shaft", shaft, 60, 144, mats["marble"])
    for k in range(10):
        z = 1.4 + k * 2.8
        ring = [(1.95 * math.cos(a), 1.95 * math.sin(a), z) for a in (i / 24 * math.tau for i in range(25))]
        forge.tube(ring, [0.26] * 25, mats["gold"])
        for s in (-0.9, 0.0, 0.9):
            forge.box((s, -1.9, z + 1.4), (0.34, 0.3, 0.34 if s else 0.9), mats["rune"], 0.02, (0, math.pi / 4 if s else 0, 0))
    for radius, z, tall, key in ((2.5, 27.7, 0.7, "gold"), (3.0, 28.4, 0.7, "marble"), (3.3, 28.95, 0.25, "gold")):
        forge.surface("cap", lambda t, j, r=radius, h=tall, z=z: ((0, r, r, 0)[round(t * 3)] * math.cos(j * math.tau), (0, r, r, 0)[round(t * 3)] * math.sin(j * math.tau), z + (0, 0, h, h)[round(t * 3)]), 4, 48, mats[key], False)
    flame = forge.surface("flame", lambda t, j: (0.8 * math.sin(t * math.pi) ** 0.8 * (1 - 0.5 * t) * math.cos(j * math.tau), 0.8 * math.sin(t * math.pi) ** 0.8 * math.sin(j * math.tau), 29.3 + t * 2.3), 20, 30, mats["flare"])
    flame.name = "flame"
    forge.render(path)


def rubble(path, width=1536, height=448):
    mats = scene(width, height, SPAN, 0.10)
    dice = random.Random(44)
    for k in range(16):
        x, tall = -SPAN / 2 + (k + dice.random()) * SPAN / 16, dice.uniform(1.6, 6.4)
        lean = dice.uniform(-0.55, 0.55)
        plate = forge.box((x, dice.uniform(3, 9), tall * 0.35), (dice.uniform(1.6, 3.6), 0.9, tall), mats["wall" if k % 3 == 0 else "block"], 0.10, (dice.uniform(-0.2, 0.2), lean, dice.uniform(-0.4, 0.4)))
        forge.roughen(plate, 0.35, 0.8, 3)
        if k % 3 != 0:
            forge.box((x + math.sin(lean) * tall * 0.42, plate.location.y - 0.5, tall * 0.35 + math.cos(lean) * tall * 0.46), (1.5, 0.8, 0.28), mats["paving"][k % 3], 0.05, (0, lean, 0))
    for x, height_units in ((-15.0, 9.4), (-9.2, 5.2), (4.0, 7.8), (16.4, 10.4)):
        column(mats, x, 6.0, height_units, dice)
    for _ in range(46):
        size = dice.uniform(0.3, 1.3)
        chunk = forge.box((dice.uniform(-SPAN / 2, SPAN / 2), dice.uniform(0.5, 5), size * 0.25), (size * 1.4, size, size), mats["block"], 0.08, (dice.uniform(-0.5, 0.5), dice.uniform(-0.6, 0.6), dice.random() * 3))
        forge.roughen(chunk, 0.3, 0.5)
    forge.repeat(SPAN)
    forge.render(path)


def column(mats, x, y, tall, dice):
    forge.box((x, y, 0.45), (3.0, 3.0, 0.9), mats["marble"], 0.12)
    forge.tube([(x, y, 0.8), (x, y, tall)], [0.95, 0.90], mats["marble"], 24)
    for z in (1.3, tall * 0.55):
        ring = [(x + 1.05 * math.cos(a), y + 1.05 * math.sin(a), z) for a in (i / 20 * math.tau for i in range(21))]
        forge.tube(ring, [0.16] * 21, mats["gold"])
    forge.box((x, y - 0.95, tall * 0.32), (0.30, 0.2, 1.5), mats["rune"], 0.02)
    for k in range(4):
        forge.roughen(forge.box((x + (k - 1.5) * 0.48, y, tall), (0.62, 1.4, dice.uniform(0.4, 1.8)), mats["marble"], 0.06, (0, dice.uniform(-0.3, 0.3), 0)), 0.2, 0.5)
