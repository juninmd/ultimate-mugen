import math
import random

import forge
import ground
import kit
import palette

SPAN = 48.0


def spire(material, x, y, z, tall, wide, lean=0.0, turn=0.0, sides=6):
    stops = [(wide * 0.92, 0.0), (wide, tall * 0.16), (wide * 0.70, tall * 0.62), (0.02, tall)]
    item = kit.lathe(stops, (0, 0, 0), material, sides)
    return forge.group([item], (x, y, z), (0, lean, turn))


def cluster(mats, x, y, tall, seed, count=6):
    dice = random.Random(seed)
    spire(mats["ice"][1], x, y, -0.3, tall, tall * 0.155, dice.uniform(-0.08, 0.08), dice.random())
    for k in range(count):
        side = (k + 0.5) / count * 2 - 1
        spire(mats["ice"][k % 3], x + side * tall * 0.30, y - 0.5 - dice.random(), -0.3, tall * dice.uniform(0.28, 0.62) * (1.15 - abs(side) * 0.4), tall * 0.10, side * dice.uniform(0.18, 0.5), dice.random() * 2)


def bank(mats, x, y, wide, tall, seed):
    dice = random.Random(seed)
    phase = dice.random() * 6

    def point(t, j):
        across = (t - 0.5) * 2
        rise = tall * max(0.0, 1 - across * across) ** 0.8 * (1 + 0.16 * math.sin(across * 5 + phase))
        angle = j * math.pi
        return (x + across * wide / 2, y - math.cos(angle) * wide * 0.16, rise * math.sin(angle) - 0.2)

    forge.surface("bank", point, 40, 14, mats["snow"], True, False)


def palace(path):
    forge.reset(1280, 900, 34.0, 0.02, (0, 9.4), 72)
    palette.polar_light(3.0, 3.0, 1.8)
    mats = palette.materials()
    dice = random.Random(11)
    for k in range(-6, 7):
        away = abs(k)
        tall = 21.0 - away * 2.1 + dice.uniform(-1.4, 1.4)
        spire(mats["ice"][away % 3], k * 1.55, 4.0 + away * 0.3, 0, tall, 1.35, k * 0.045, dice.random())
    for k in range(-9, 10):
        spire(mats["ice"][(k + 9) % 3], k * 1.62 + dice.uniform(-0.3, 0.3), 1.6, 0, dice.uniform(3.0, 7.0), 0.95, k * 0.05, dice.random())
    kit.ring((0, 2.2, 11.4), 3.5, 0.46, 0.4, mats["silver"], sides=64)
    kit.ring((0, 2.0, 11.4), 2.9, 0.12, 0.3, mats["frost"], sides=64)
    for k in range(12):
        a = k / 12 * math.tau
        long = 3.1 if k % 3 == 0 else 1.7
        tip = [(math.cos(a) * r + math.cos(a + math.pi / 2) * w, 11.4 + math.sin(a) * r + math.sin(a + math.pi / 2) * w) for r, w in ((3.8, -0.42), (3.8 + long, 0.0), (3.8, 0.42))]
        kit.shape(tip, 2.0, 0.4, mats["ice"][2])
    kit.lathe([(0.02, -1.9), (1.05, -0.3), (1.05, 0.3), (0.02, 1.9)], (0, 1.6, 11.4), mats["heart"], 6)
    for s in (-1, 1):
        for k in range(3):
            forge.tube([(s * 1.0, 2.0, 11.4 + (k - 1) * 0.5), (s * 2.0, 1.8, 11.4 + (k - 1) * 1.5), (s * 2.9, 2.0, 11.4 + (k - 1) * 1.9)], [0.10, 0.08, 0.05], mats["frost"], 8)
    for k in range(7):
        forge.box((0, 0.4 - k * 0.5, 2.7 - k * 0.42), (5.0 + k * 1.2, 0.8, 0.5), mats["ice"][k % 2 + 1], 0.06)
    kit.shape([(-1.5, 2.8), (-1.5, 5.6), (0, 7.6), (1.5, 5.6), (1.5, 2.8)], 0.6, 0.4, mats["frost"])
    kit.shape([(-1.1, 2.8), (-1.1, 5.4), (0, 6.9), (1.1, 5.4), (1.1, 2.8)], 0.4, 0.2, mats["cloth"])
    for x, wide, tall, seed in ((-11, 11, 2.6, 1), (11, 11, 2.8, 2), (-4.6, 7, 1.4, 3), (5.0, 7, 1.5, 4)):
        bank(mats, x, -1.4, wide, tall, seed)
    forge.render(path)


def standard(mats, x, y, tall, lean, seed):
    dice = random.Random(seed)
    pole = [forge.tube([(0, 0, -0.4), (0, 0, tall)], [0.13, 0.10], mats["wood"], 10), kit.lathe([(0.02, 0), (0.22, 0.4), (0.02, 1.2)], (0, 0, tall), mats["silver"], 6)]
    phase = dice.random() * 6

    def cloth(t, j):
        torn = 1 - 0.18 * t * (0.5 + 0.5 * math.sin(j * 17 + phase))
        return (0.1 + (1 - math.cos(j * 0.6)) * 0.3 + j * 2.3, -0.3 * math.sin(j * 6 + t * 4 + phase), tall - 0.3 - t * 3.8 * torn - 0.25 * j)

    pole.append(forge.surface("cloth", cloth, 30, 24, mats["cloth"], True, False))
    pole.append(kit.shape([(1.2 + 0.62 * math.cos(k / 12 * math.tau) * (1 if k % 2 == 0 else 0.45), tall - 2.2 + 0.62 * math.sin(k / 12 * math.tau) * (1 if k % 2 == 0 else 0.45)) for k in range(12)], -0.5, 0.1, mats["silver"]))
    forge.group(pole, (x, y, 0), (0, lean, 0))


def wall(mats, left, right, tall, seed):
    dice = random.Random(seed)
    row, z = 0, 0.0
    while z < tall:
        x = left + (row % 2) * 0.8
        while x < right:
            edge = min(x - left, right - x) / (right - left)
            if z < tall * (0.45 + 1.5 * edge) or dice.random() < 0.25:
                forge.roughen(forge.box((x + 0.8, 3.6, z + 0.5), (1.54, 1.5, 0.96), mats["stone"][dice.randrange(2)], 0.07, (0, dice.uniform(-0.02, 0.02), 0)), 0.14, 0.5, 2)
            x += 1.6
        row, z = row + 1, z + 1.0
    for k in range(int((right - left) / 1.1)):
        spire(mats["ice"][k % 3], left + 0.6 + k * 1.1, 2.7, tall * 0.62 - dice.random(), -dice.uniform(1.0, 3.2), 0.26, 0, dice.random())
    for k in range(3):
        bank(mats, left + (right - left) * (k + 0.5) / 3, 3.5, (right - left) / 2.2, 0.8, seed + k)


def rampart(path, width=1536, height=680):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2 - 2.0), 44)
    palette.polar_light(2.8, 2.4, 1.6)
    mats = palette.materials()
    wall(mats, -22.0, -13.5, 6.4, 5)
    wall(mats, 5.0, 12.4, 5.0, 9)
    for x, tall, seed in ((-10.4, 12.5, 3), (0.2, 16.0, 7), (16.6, 13.6, 12), (22.6, 8.0, 15), (-16.0, 9.0, 18)):
        cluster(mats, x, 4.6, tall, seed)
    for x, tall, lean, seed in ((-6.2, 9.0, 0.10, 1), (-19.4, 11.0, -0.05, 2), (8.6, 10.4, 0.06, 3), (13.4, 7.2, -0.22, 4)):
        standard(mats, x, 1.6, tall, lean, seed)
    dice = random.Random(8)
    for k in range(16):
        x = -23 + k * 3.0 + dice.uniform(-0.8, 0.8)
        forge.group([forge.tube([(0, 0, -0.3), (0, 0, dice.uniform(2.4, 4.4))], [0.09, 0.07], mats["wood"], 8), kit.shape([(-0.24, 0), (0.24, 0), (0, 1.0)], -0.05, 0.1, mats["silver"])][:1], (x, 0.6, 0), (0, dice.uniform(-0.5, 0.5), 0))
    for k in range(9):
        bank(mats, -21.4 + k * 5.4, 0.2, dice.uniform(6.5, 9.5), dice.uniform(1.0, 2.1), k)
    forge.repeat(SPAN)
    forge.render(path)


def slabs(mats, left, right, crumble=False):
    dice = random.Random(8)
    step, x, k = 2.77, left, 0
    while x < right - 0.05:
        fall = max(0.0, (x + step - (right - 3.6)) / 3.6) if crumble else 0.0
        for lane in range(2):
            if fall > 0.55 and dice.random() < 0.55:
                continue
            forge.box((x + step / 2 + (lane % 2) * 0.6, 1.0 + lane * 2.1, -0.25 - fall * fall * 0.5 * dice.random()), (step - 0.07, 2.04, 0.5), mats["ice"][(k + lane) % 3], 0.05, (dice.uniform(-0.01, 0.01), fall * 0.25 * dice.random(), 0))
        x, k = x + step, k + 1


def cliff(mats, left, right, crumble=False):
    solid = right - (2.4 if crumble else 0.0)
    dice = random.Random(4)

    def lip(t, j):
        x = left + (solid - left) * t
        sag = 0.34 + 0.20 * math.sin(x / 13.85 * 2 * math.tau) + 0.12 * math.sin(x / 13.85 * 5 * math.tau)
        angle = j * math.pi
        return (x, 0.05 - math.sin(angle) * 0.62, 0.10 - (1 - math.cos(angle)) * (0.42 + sag) * 0.5)

    forge.surface("lip", lip, 120, 14, mats["snow"], True, False)
    k = 0
    while left + k * 0.92 < solid:
        deep = dice.uniform(2.6, 5.2)
        forge.roughen(forge.box((left + k * 0.92 + 0.46, 0.55, -0.6 - deep / 2), (1.02, 0.9, deep), mats["stone"][k % 2] if k % 3 else mats["ice"][0], 0.08, (0, dice.uniform(-0.06, 0.06), 0)), 0.30, 0.6, 3)
        spire(mats["ice"][k % 3], left + k * 0.92 + 0.46, -0.25, -0.7, -dice.uniform(0.9, 3.0), 0.22, 0, dice.random())
        k += 1


def slab(width_world):
    rise = 1.9 * math.sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 40)
    palette.polar_light(2.8, 1.5, 1.2)
    return width_world / ground.UNIT


def floor(path):
    span = slab(ground.TILE)
    mats = palette.materials()
    slabs(mats, -span / 2, span / 2)
    cliff(mats, -span / 2, span / 2)
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = slab(ground.EDGE)
    mats = palette.materials()
    slabs(mats, -span / 2 - 2.77, 2.2, True)
    cliff(mats, -span / 2 - 2.77, 3.2, True)
    forge.render(path)
