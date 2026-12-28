import math
import random

import forge
import ground
import kit
import palette

SPAN = 48.0


def bell(mats, x, y, foot, size):
    stops = [(1.00, 0.0), (1.06, 0.06), (1.04, 0.14), (0.93, 0.22), (0.86, 0.60), (0.82, 1.10), (0.76, 1.50), (0.60, 1.78), (0.30, 1.92), (0.02, 1.96)]
    items = [kit.lathe([(r * size, h * size) for r, h in stops], (0, 0, 0), mats["bronze"], 48)]
    for level, reach in ((0.30, 0.935), (0.66, 0.875), (1.16, 0.835), (1.46, 0.785)):
        items.append(kit.lathe([(reach * size * 0.96, 0), (reach * size * 1.02, 0.03 * size), (reach * size * 0.96, 0.06 * size)], (0, 0, level * size), mats["gold"], 48))
    for row in range(3):
        for k in range(18):
            a = (k + 0.5) / 18 * math.tau
            reach = (0.84 - row * 0.022) * size
            items.append(kit.lathe([(0.055 * size, 0), (0.045 * size, 0.05 * size), (0.02, 0.07 * size)], (reach * math.cos(a), reach * math.sin(a), (1.21 + row * 0.08) * size), mats["gold"], 6))
    seal = [(0.17 * size * math.cos(k / 20 * math.tau), 0.46 * size + 0.17 * size * math.sin(k / 20 * math.tau)) for k in range(20)]
    items.append(kit.shape(seal, -0.98 * size, 0.1 * size, mats["gold"]))
    items.append(kit.ring((0, 0, 2.06 * size), 0.12 * size, 0.07 * size, 0.07 * size, mats["gold"], sides=20))
    return forge.group(items, (x, y, foot))


def gable(mats, x, y, z, wide, deep, tall, tone="dark", frost=False):
    def point(t, j, lift=0.0):
        across = t * 2 - 1
        slope = 1 - j
        reach = wide / 2 * (0.50 + 0.50 * slope ** 0.8)
        return (x + across * reach, y - deep * slope, z + lift + tall * j ** 1.5 + 0.13 * wide * abs(across) ** 4 * slope)

    forge.surface("roof", point, 36, 12, mats[tone], False, False)
    for k in range(int(wide * 1.8)):
        t = (k + 0.5) / int(wide * 1.8)
        forge.tube([point(t, j / 8, 0.05) for j in range(9)], [0.11] * 9, mats[tone], 6)
    forge.tube([point(k / 20, 0) for k in range(21)], [0.18] * 21, mats["gold"], 8)
    forge.box((x, y, z + tall), (wide * 0.54, 0.6, 0.5), mats["wood"], 0.08)
    if frost:
        for k in range(int(wide * 1.3)):
            t = 0.12 + 0.76 * (k + 0.5) / int(wide * 1.3)
            px, py, pz = point(t, 0.78 + 0.16 * math.sin(k * 2.3))
            forge.roughen(kit.lathe([(0.02, -0.1), (0.7, 0.0), (0.4, 0.22), (0.02, 0.3)], (px, py - 0.2, pz), mats["frost"], 9), 0.3, 0.5, 2)


def belfry(path):
    forge.reset(1320, 900, 36.0, 0.02, (0, 11.2), 72)
    palette.dusk_light(2.8, 3.2, 1.4)
    mats = palette.materials()
    for k in range(7):
        forge.box((0, 3.4 - k * 0.6, 2.9 - k * 0.44), (19.6 + k * 1.3, 1.2, 0.5), mats["stone"][k % 3], 0.05)
    for s in (-1, 1):
        for depth, reach in ((3.0, 7.6), (0.2, 8.6)):
            forge.tube([(s * reach, depth, 2.6), (s * reach * 0.90, depth, 17.6)], [0.62, 0.54], mats["wood"], 16)
            kit.lathe([(0.9, 0), (0.95, 0.5), (0.7, 0.8)], (s * reach, depth, 2.7), mats["stone"][1], 14)
        forge.box((s * 7.9, 0.2, 14.6), (1.0, 1.0, 1.4), mats["dark"], 0.06)
    for level, wide, thick in ((14.9, 20.4, 0.9), (17.4, 22.0, 1.1), (6.0, 15.6, 0.5)):
        forge.box((0, 0.3, level), (wide, 0.9, thick), mats["wood"], 0.08)
    for k in range(9):
        forge.box((-8 + k * 2.0, 0.0, 16.2), (0.34, 0.8, 1.6), mats["dark"], 0.04)
    gable(mats, 0, 1.0, 18.0, 28.0, 3.2, 5.0)
    bell(mats, 0, 0.6, 5.6, 4.35)
    forge.tube([(0, 0.6, 14.4), (0, 0.6, 17.0)], [0.34, 0.34], mats["gold"], 10)
    forge.tube([(6.6, -1.6, 9.0), (15.4, -1.6, 9.5)], [0.62, 0.62], mats["wood"], 16)
    for x in (7.0, 14.8):
        kit.lathe([(0.70, -0.3), (0.70, 0.3)], (x, -1.6, 9.2), mats["gold"], 14)
    for x in (8.6, 13.2):
        forge.tube([(x, -1.4, 9.4), (x * 0.72, 0.0, 17.2)], [0.12, 0.12], mats["rope"], 7)
    for s in (-1, 1):
        for k in range(4):
            sword(mats, s * (10.8 + k * 1.9), -0.8, 4.2 + 0.7 * (k % 2), s * (0.10 + 0.05 * k), k)
        for k in range(5):
            grass(mats, s * (10.0 + k * 1.9), -1.4, k * 5 + s, 1.5, 3.4)
    forge.render(path)


def sword(mats, x, y, tall, lean, seed):
    dice = random.Random(seed * 13 + 5)
    wide = tall * 0.030
    bend = tall * 0.05
    edge = [(bend * (k / 10) ** 2 - wide, tall * 0.70 * k / 10 - 0.4) for k in range(11)]
    spine = [(px + wide * 2, pz) for px, pz in reversed(edge)]
    items = [kit.shape(edge + spine, -0.03, 0.08, mats["steel"])]
    at = (bend, tall * 0.70 - 0.4)
    items.append(kit.lathe([(0.02, 0), (tall * 0.075, 0.02), (tall * 0.075, tall * 0.02), (0.02, tall * 0.025)], (at[0], 0, at[1]), mats["gold"], 16))
    items.append(forge.tube([(at[0], 0, at[1]), (at[0] + tall * 0.012, 0, at[1] + tall * 0.27)], [tall * 0.028, tall * 0.025], mats["wrap"][seed % 3], 10))
    items.append(kit.lathe([(0.02, 0), (tall * 0.034, tall * 0.008), (0.02, tall * 0.03)], (at[0] + tall * 0.012, 0, at[1] + tall * 0.265), mats["gold"], 10))
    if dice.random() < 0.6:
        flow = dice.choice((-1, 1))
        ribbon = [(at[0] + flow * tall * 0.045 * k, -0.12, at[1] + tall * 0.05 + math.sin(k * 1.3) * tall * 0.025 - k * tall * 0.012) for k in range(8)]
        items.append(forge.tube(ribbon, [tall * 0.016 * (1 - k * 0.09) for k in range(8)], mats["cloth"][seed % 2], 6))
    return forge.group(items, (x, y, 0), (0, lean, 0))


def grass(mats, x, y, seed, wide=1.0, tall=2.6):
    dice = random.Random(seed)
    for _ in range(int(11 * wide)):
        px = x + dice.gauss(0, 0.8 * wide)
        high = tall * dice.uniform(0.55, 1.15)
        lean = high * dice.uniform(0.10, 0.42)
        py = y - dice.random() * 0.8
        tone = dice.randrange(2)
        forge.tube([(px, py, -0.2), (px + lean * 0.25, py, high * 0.55), (px + lean * 0.7, py, high * 0.9)], [0.045, 0.036, 0.02], mats["straw"][tone], 5)
        plume = [(px + lean * (0.62 + 0.16 * k), py - 0.02, high * (0.86 + 0.075 * k - 0.013 * k * k)) for k in range(5)]
        forge.tube(plume, [0.04, 0.12, 0.14, 0.10, 0.02], mats["plume"][tone], 7)
        for _ in range(2):
            forge.tube([(px, py, -0.2), (px + dice.uniform(-0.4, 0.5), py, high * 0.4), (px + dice.uniform(-0.9, 1.2), py, high * dice.uniform(0.3, 0.5))], [0.05, 0.04, 0.01], mats["straw"][tone], 5)


def banner(mats, x, y, tall, seed, lean=0.0):
    dice = random.Random(seed)
    pole = forge.tube([(0, 0, -0.4), (0, 0, tall)], [0.16, 0.12], mats["wood"], 9)
    arm = forge.tube([(-0.2, 0, tall - 0.5), (2.3, 0, tall - 0.5)], [0.09, 0.07], mats["wood"], 7)

    def point(t, j):
        ragged = 0.22 * math.sin(j * 23 + seed) * t ** 6
        return (0.15 + j * 2.0 + 0.12 * math.sin(t * 7 + seed), -0.18 * math.sin(t * 6 + j * 2 + seed), tall - 0.6 - (tall * 0.62 + ragged * 3) * t)

    cloth = forge.surface("cloth", point, 26, 12, mats["cloth"][seed % 2], True, False)
    crest = [(1.15 + 0.55 * math.cos(k / 24 * math.tau), tall * 0.72 + 0.55 * math.sin(k / 24 * math.tau)) for k in range(24)]
    return forge.group([pole, arm, cloth, kit.shape(crest, -0.42, 0.06, mats["frost"])], (x, y, 0), (0, lean + dice.uniform(-0.03, 0.03), 0))


def field(path, width=1536, height=680):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2 - 2.0), 44)
    palette.dusk_light(2.6, 2.6, 1.0)
    mats = palette.materials()
    dice = random.Random(9)
    for x, tall, seed, lean in ((-20.4, 13.4, 1, 0.05), (-9.0, 11.0, 2, -0.06), (6.4, 14.2, 3, 0.04), (17.2, 10.4, 4, 0.11)):
        banner(mats, x, 5.0, tall, seed, lean)
    for k in range(20):
        x = -SPAN / 2 + (k + 0.5) * SPAN / 20 + dice.uniform(-0.7, 0.7)
        sword(mats, x, 3.4 - 1.4 * (k % 3), dice.uniform(6.6, 11.0), dice.uniform(-0.28, 0.28), k)
    for k in range(20):
        grass(mats, -SPAN / 2 + (k + 0.5) * SPAN / 20, 4.2, k + 60, 1.5, 4.2)
    for k in range(22):
        grass(mats, -SPAN / 2 + (k + 0.5) * SPAN / 22, 0.4, k, 1.3, 2.7)
    for k in range(7):
        forge.roughen(kit.lathe([(0.02, -0.2), (1.3, 0.0), (0.9, 0.8), (0.02, 1.1)], (-20.6 + k * 6.9, 1.0, 0), mats["stone"][k % 3], 9), 0.5, 0.8, 2)
        kit.lathe([(0.02, 0.84), (0.80, 0.86), (0.4, 1.12), (0.02, 1.2)], (-20.6 + k * 6.9, 0.9, 0), mats["frost"], 9)
    forge.follow_objects()
    forge.repeat(SPAN)
    forge.render(path)


def path_stones(mats, left, right):
    wide = right - left
    forge.box(((left + right) / 2, 2.35, -0.25), (wide, 3.4, 0.4), mats["earth"])
    dice = random.Random(6)
    x = left + 0.1
    while x < right - 1.6:
        long = dice.uniform(1.7, 2.7)
        long = min(long, right - 0.1 - x)
        for lane in range(3):
            width = dice.uniform(0.82, 0.98)
            forge.roughen(forge.box((x + long / 2 + dice.uniform(-0.1, 0.1), 1.1 + lane * 1.12, -0.08), (long - 0.16, width, 0.22), mats["stone"][dice.randrange(3)], 0.12, (0, 0, dice.uniform(-0.05, 0.05))), 0.05, 0.7, 2)
        if dice.random() < 0.6:
            patch = kit.lathe([(0.02, 0), (0.9, 0.01), (0.02, 0.04)], (0, 0, 0), mats["frost"], 14, 0.4)
            forge.group([patch], (x + long, dice.uniform(1.0, 3.4), 0.05), (0, 0, 0), dice.uniform(0.5, 1.0))
        x += long


def bank(mats, left, right, crumble=False):
    solid = right - (2.6 if crumble else 0.0)
    dice = random.Random(4)
    k = 0
    while left + k * 1.385 < solid - 0.05:
        x = left + k * 1.385 + 0.6925
        forge.roughen(forge.box((x, 0.42, -0.30), (1.38, 0.72, 0.50), mats["wood"], 0.10), 0.08, 0.6, 2)
        kit.lathe([(0.02, 0), (0.15, 0.03), (0.02, 0.10)], (x, 0.0, -0.36), mats["gold"], 8)
        forge.roughen(forge.box((x, 0.60, -3.0), (1.42, 0.8, 5.0), mats["earth"] if k % 3 else mats["stone"][0], 0.08), 0.42, 0.7, 3)
        if k % 2 == 0:
            for _ in range(3):
                px = x + dice.uniform(-0.5, 0.5)
                forge.tube([(px, 0.0, -0.5), (px + dice.uniform(-0.2, 0.3), -0.3, -1.2), (px + dice.uniform(-0.3, 0.5), -0.3, -dice.uniform(1.6, 2.6))], [0.07, 0.05, 0.01], mats["straw"][k % 4 // 2], 5)
        k += 1


def slab(width_world):
    rise = 1.9 * math.sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 40)
    palette.dusk_light(2.6, 1.8, 1.0)
    return width_world / ground.UNIT


def floor(path):
    span = slab(ground.TILE)
    mats = palette.materials()
    path_stones(mats, -span / 2, span / 2)
    bank(mats, -span / 2, span / 2)
    forge.follow_objects()
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = slab(ground.EDGE)
    mats = palette.materials()
    path_stones(mats, -span / 2 - 2.77, 1.0)
    bank(mats, -span / 2 - 2.77, 3.2, True)
    forge.render(path)
