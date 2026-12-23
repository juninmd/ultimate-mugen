import math
import random

import forge
import titan


ARCH_HEIGHT = 12.5


def palette():
    return {
        "cloth": forge.stone("cloth", (0.020, 0.012, 0.030), (0.085, 0.045, 0.085), scale=1.1, bump=0.25),
        "iron": forge.stone("iron", (0.05, 0.04, 0.06), (0.20, 0.15, 0.19), scale=2.4, bump=0.3, metal=0.75, rough=0.42),
        "steel": forge.stone("steel", (0.10, 0.08, 0.11), (0.34, 0.27, 0.31), scale=1.8, bump=0.25, metal=0.8, rough=0.36),
        "gold": forge.stone("gold", (0.20, 0.08, 0.03), (0.60, 0.29, 0.10), scale=3.0, bump=0.2, metal=0.85, rough=0.38),
        "grip": forge.stone("grip", (0.05, 0.015, 0.015), (0.14, 0.04, 0.04), scale=5.0),
        "bone": forge.stone("bone", (0.12, 0.08, 0.08), (0.34, 0.24, 0.21), scale=2.5),
        "rock": forge.stone("rock", (0.030, 0.020, 0.036), (0.15, 0.095, 0.125), scale=0.9, bump=0.7),
        "block": forge.stone("block", (0.045, 0.030, 0.050), (0.21, 0.135, 0.165), scale=1.5, bump=0.5),
        "ember": forge.stone("ember", (0.020, 0.012, 0.022), (0.10, 0.055, 0.070), cracks=3.0, scale=1.3, bump=0.7),
        "void": forge.stone("void", (0.001, 0.001, 0.002), (0.002, 0.001, 0.003)),
        "eye": forge.glow("eye", (1.0, 0.10, 0.02), 2.2),
        "fire": forge.glow("fire", (1.0, 0.36, 0.08), 7.0),
    }


def mound(mats, x, y, width, height, seed):
    dice = random.Random(seed)

    def point(t, j):
        angle = j * math.tau
        r = math.sin(t * math.pi / 2) * (1 + 0.18 * math.sin(angle * 3 + seed) + 0.10 * math.sin(angle * 7 + seed * 2))
        return (r * math.cos(angle) * width, r * math.sin(angle) * width * 0.5, math.cos(t * math.pi / 2) ** 0.8 * height)

    item = forge.surface("mound", point, 40, 90, mats["rock"], False)
    item.location = (x, y, dice.uniform(-0.2, 0.0))
    return forge.roughen(item, 0.7, 0.9, 1)


def planted(mats, x, y, z, scale, lean, turn=0.0, length=7.4):
    pivot = forge.group(titan.sword(mats["steel"], mats["gold"], mats["grip"], length), (x, y, z), (0, lean, turn), scale)
    return pivot


def colossi(path, width=1536, height=640):
    span = 48.0
    scene_height = span * height / width
    forge.reset(width, height, span, 0.0, (0, scene_height / 2))
    mats = palette()
    forge.eclipse_light(11.0, 0.8, 1.6)
    titan.guardian(mats, (-12.5, 4, 0.2), 1.38, 0.22)
    titan.guardian(mats, (12.5, 4, 0.2), 1.38, -0.22)
    planted(mats, 0.4, 5, 7.2, 1.25, 0.16)
    planted(mats, -4.8, 7, 5.2, 0.85, -0.30)
    planted(mats, 5.6, 7, 4.6, 0.80, 0.38, 0.3)
    planted(mats, 22.4, 6, 7.6, 1.2, -0.20, -0.2)
    planted(mats, -20.3, 7, 4.8, 0.8, 0.25)
    for k, (x, w, h) in enumerate([(-22, 5, 1.8), (-13, 6, 1.3), (-4.5, 5, 1.9), (1.5, 4, 2.4), (7, 5, 1.5), (13, 6, 1.3), (21, 5, 2.4)]):
        mound(mats, x, 2.4 if k % 2 else 6.5, w, h, k + 3)
    forge.repeat(span)
    forge.render(path)


def drum(mats, x, y, z, radius, height, seed, flutes=16):
    def point(t, j):
        angle = j * math.tau
        groove = 1 - 0.07 * abs(math.sin(angle * flutes / 2)) ** 0.6
        lip = 1 - 0.05 * (abs(t - 0.5) * 2) ** 12
        return (radius * groove * lip * math.cos(angle), radius * groove * lip * math.sin(angle), t * height)

    item = forge.surface("drum", point, 20, flutes * 8, mats["block"])
    item.location, item.rotation_euler = (x, y, z), (0, 0, seed * 0.7)
    return forge.roughen(item, 0.10, 0.5, 0)


def pillar(mats, x, y, height, radius, broken, seed):
    dice = random.Random(2 if height == ARCH_HEIGHT else seed)
    forge.box((x, y, 0.45), (radius * 3.1, radius * 3.1, 0.9), mats["block"], 0.12)
    forge.box((x, y, 1.15), (radius * 2.6, radius * 2.6, 0.5), mats["gold"], 0.12)
    z = 1.4
    while z < height:
        tall = dice.uniform(1.5, 2.1)
        drum(mats, x + dice.uniform(-0.05, 0.05), y, z, radius * (1 - 0.012 * z), tall, dice.random() * 9)
        z += tall
    if broken:
        for k in range(4):
            forge.roughen(forge.box((x + (k - 1.5) * radius * 0.5, y, z + 0.1), (radius * 0.7, radius * 1.2, dice.uniform(0.3, 1.5)), mats["block"], 0.08, (0, dice.uniform(-0.3, 0.3), dice.random())), 0.25, 0.5)
    else:
        forge.box((x, y, z + 0.2), (radius * 2.5, radius * 2.5, 0.5), mats["gold"], 0.10)
        forge.box((x, y, z + 0.75), (radius * 3.1, radius * 3.1, 0.7), mats["block"], 0.12)
    return z + 1.1


def gothic(mats, left, right, base, rise, y, thick=0.75):
    middle, half = (left + right) / 2, (right - left) / 2
    for side in (-1, 1):
        for depth, size, key in ((0, thick, "block"), (-0.55, thick * 0.42, "gold")):
            points = [(middle + side * half * math.cos(a) ** 0.85, y + depth, base + rise * math.sin(a) ** 0.92 * (1 + 0.16 * (a / (math.pi / 2)) ** 3)) for a in (k / 9 * math.pi / 2 for k in range(9))]
            points.append((middle, y + depth, base + rise * 1.17))
            forge.tube(points, [size] * len(points), mats[key])
    forge.box((middle, y - 0.1, base + rise * 1.2), (1.5, 1.7, 1.9), mats["gold"], 0.2, (0, math.pi / 4, 0))


def chain(mats, x, y, bottom, top, size=0.42):
    z, k = bottom, 0
    while z < top:
        ring = [(size * math.cos(a) * 0.62, 0, size * math.sin(a)) for a in (j / 10 * math.tau for j in range(11))]
        link = forge.tube(ring, [size * 0.20] * 11, mats["iron"])
        link.location, link.rotation_euler = (x, y, z), (0, 0, (k % 2) * math.pi / 2 + 0.4)
        z += size * 1.45
        k += 1


def brazier(mats, x, y, height):
    forge.tube([(x, y, 0), (x, y, height * 0.5), (x, y, height)], [0.34, 0.20, 0.30], mats["iron"])
    bowl = forge.surface("bowl", lambda t, j: ((0.35 + 1.0 * t**0.6) * math.cos(j * math.tau), (0.35 + 1.0 * t**0.6) * math.sin(j * math.tau), t * 1.0), 10, 32, mats["gold"])
    bowl.location = (x, y, height)
    coal = forge.surface("coal", lambda t, j: (1.2 * t * math.cos(j * math.tau), 1.2 * t * math.sin(j * math.tau), 0.35 * (1 - t * t)), 8, 24, mats["fire"])
    coal.location = (x, y, height + 0.9)


def ruins(path, width=1536, height=640):
    span = 48.0
    forge.reset(width, height, span, 0.0, (0, span * height / width / 2))
    mats = palette()
    forge.eclipse_light(6.0, 1.5, 1.0)
    pillar(mats, -20, 4, ARCH_HEIGHT, 1.15, False, 1)
    pillar(mats, -10, 4, ARCH_HEIGHT, 1.15, False, 2)
    gothic(mats, -20, -10, 13.9, 3.7, 4)
    pillar(mats, 1.5, 4.5, 6.5, 1.1, True, 3)
    pillar(mats, 11.5, 4, 15.0, 1.2, True, 4)
    pillar(mats, 18.0, 5, 3.6, 1.1, True, 6)
    chain(mats, -15, 3.6, 12.2, 17.4)
    forge.group(titan.sword(mats["steel"], mats["gold"], mats["grip"], 6.0, 0.7), (-15, 3.5, 10.2), (0, 0, 0.0), 0.82)
    brazier(mats, -4.3, 2.5, 3.0)
    brazier(mats, 6.6, 2.5, 3.0)
    dice = random.Random(12)
    for k in range(26):
        size = dice.uniform(0.4, 1.5)
        forge.roughen(forge.box((dice.uniform(-23, 23), dice.uniform(0.5, 5), size * 0.25), (size * 1.4, size, size), mats["block"], 0.08, (dice.uniform(-0.5, 0.5), dice.uniform(-0.6, 0.6), dice.random() * 3)), 0.3, 0.5)
    forge.repeat(span)
    forge.render(path)
