import math
import random

import forge
import ground
import kit
import palette

SPAN = 48.0


def torii(mats, x, y, wide, tall, thick, lean=0.0, rope=True):
    half = wide / 2
    items = []
    for s in (-1, 1):
        items.append(forge.tube([(s * half * 1.08, 0, -0.4), (s * half * 0.935, 0, tall * 1.045)], [thick, thick * 0.84], mats["lacquer"], 18))
        items.append(kit.lathe([(thick * 1.3, 0), (thick * 1.35, thick * 0.9), (thick * 1.05, thick * 1.2)], (s * half * 1.08, 0, 0), mats["dark"], 18))

    def beam(level, reach, rise, deep, tone, high):
        def point(t, j):
            across = t * 2 - 1
            lift = rise * abs(across) ** 2.4
            corner = (j * 4) % 4
            side = -1 if corner < 1 or corner >= 3 else 1
            up = 0 if corner < 2 else 1
            return (across * reach, side * deep, level + lift + up * high)

        items.append(forge.surface("beam", point, 36, 5, mats[tone], False, True))

    beam(tall - thick * 0.2, half * 1.42, tall * 0.085, thick * 1.05, "lacquer", thick * 1.2)
    beam(tall + thick * 1.0, half * 1.50, tall * 0.095, thick * 1.35, "dark", thick * 0.75)
    items.append(forge.box((0, 0, tall * 0.80), (wide * 1.22, thick * 1.1, thick * 1.05), mats["lacquer"], 0.04))
    items.append(forge.box((0, -0.05, tall * 0.90), (thick * 2.0, thick * 1.2, tall * 0.13), mats["dark"], 0.04))
    if rope:
        sag = [((k / 12 * 2 - 1) * half * 0.92, -thick * 1.1, tall * 0.76 - 0.13 * wide * (1 - (k / 6 - 1) ** 2)) for k in range(13)]
        items.append(forge.tube(sag, [thick * (0.26 + 0.26 * (1 - (k / 6 - 1) ** 2)) for k in range(13)], mats["rope"], 12))
        for k in (3, 6, 9):
            px, py, pz = sag[k]
            size = wide * 0.055
            zig = [(px - size, pz - size * 0.4), (px + size, pz - size * 0.4), (px + size, pz - size * 1.8), (px + size * 1.9, pz - size * 1.8), (px + size * 1.9, pz - size * 3.4), (px, pz - size * 3.4), (px, pz - size * 1.9), (px - size, pz - size * 1.9)]
            items.append(kit.shape(zig, py - 0.2, 0.04, mats["paper"]))
    return forge.group(items, (x, y, 0), (0, lean, 0))


def roof(mats, x, y, z, wide, deep, tall):
    def point(t, j):
        across = t * 2 - 1
        slope = 1 - j
        reach = wide / 2 * (0.42 + 0.58 * slope ** 0.8)
        return (x + across * reach, y - deep * slope, z + tall * j ** 1.5 + 0.18 * wide * abs(across) ** 4 * slope)

    forge.surface("roof", point, 34, 12, mats["tile"], False, False)
    for k in range(int(wide * 1.6)):
        t = (k + 0.5) / int(wide * 1.6)
        ridge = [point(t, j / 8) for j in range(9)]
        forge.tube([(px, py - 0.06, pz + 0.05) for px, py, pz in ridge], [0.10] * 9, mats["tile"], 6)
    forge.tube([point(k / 20, 0) for k in range(21)], [0.17] * 21, mats["bronze"], 8)
    forge.box((x, y, z + tall), (wide * 0.46, 0.5, 0.42), mats["dark"], 0.08)


def pagoda(mats, x, y, scale, floors=4):
    z = 0.0
    for k in range(floors):
        wide = (7.6 - k * 1.05) * scale
        forge.box((x, y + 1.0, z + 1.2 * scale), (wide * 0.62, 1.4, 2.5 * scale), mats["dark"], 0.05)
        for s in (-1, 0, 1):
            forge.box((x + s * wide * 0.19, y + 0.25, z + 1.2 * scale), (wide * 0.10, 0.1, 1.2 * scale), mats["ember"], 0.02)
        roof(mats, x, y + 0.6, z + 2.3 * scale, wide * 1.18, 1.8 * scale, 1.15 * scale)
        z += 3.25 * scale
    forge.tube([(x, y + 0.6, z), (x, y + 0.6, z + 3.4 * scale)], [0.16 * scale, 0.05], mats["bronze"], 8)
    for k in range(5):
        kit.lathe([(0.02, 0), (0.42 * scale * (1 - k * 0.13), 0.08), (0.02, 0.16)], (x, y + 0.6, z + (0.7 + k * 0.42) * scale), mats["bronze"], 14)


def gate(path):
    forge.reset(1320, 860, 36.0, 0.02, (0, 9.6), 72)
    palette.black_moon(2.6, 3.0, 1.4)
    mats = palette.materials()
    for k in range(11):
        forge.box((0, 3.4 - k * 0.5, 4.4 - k * 0.42), (7.6 + k * 1.05, 0.9, 0.46), mats["stone"][k % 3], 0.05)
    torii(mats, 0, 1.6, 12.4, 16.4, 0.80)
    pagoda(mats, -13.2, 4.6, 1.0, 4)
    pagoda(mats, 13.2, 4.6, 0.86, 4)
    for s in (-1, 1):
        for k in range(3):
            lantern(mats, s * (6.8 + k * 2.5), -1.0 - k * 0.3, 1.0 + 0.12 * k)
        for k in range(5):
            bank(mats, s * (4.6 + k * 3.4), -1.8, 1.0 + 0.4 * (k % 2), k * 7 + s)
    forge.render(path)


def lantern(mats, x, y, scale, lean=0.0):
    items = [
        kit.lathe([(0.95, 0), (0.95, 0.35), (0.42, 0.55), (0.34, 2.2), (0.75, 2.55), (0.80, 2.8), (0.2, 2.85)], (0, 0, 0), mats["stone"][1], 6),
        kit.lathe([(0.52, 2.8), (0.52, 3.7), (0.1, 3.72)], (0, 0, 0), mats["stone"][0], 6),
        forge.box((0, -0.46, 3.25), (0.42, 0.12, 0.5), mats["dark"], 0.02),
        kit.lathe([(1.25, 3.62), (1.12, 3.86), (0.40, 4.40), (0.16, 4.5), (0.24, 4.8), (0.02, 5.15)], (0, 0, 0), mats["stone"][2], 6),
    ]
    return forge.group(items, (x, y, -0.1), (0, lean, 0), scale)


def lily(mats, x, y, tall, dice):
    lean = dice.uniform(-0.3, 0.3)
    forge.tube([(x, y, 0), (x + lean * 0.4, y, tall * 0.6), (x + lean, y, tall)], [0.045, 0.04, 0.035], mats["stem"], 5)
    for k in range(9):
        a = k / 9 * math.tau + dice.random()
        reach = 0.44 + 0.12 * dice.random()
        c, s = math.cos(a), math.sin(a) * 0.6
        forge.tube([(x + lean, y, tall), (x + lean + c * reach, y - abs(s) * 0.4, tall + 0.18 + s * reach), (x + lean + c * reach * 1.15, y - abs(s) * 0.5, tall + 0.46 + s * reach * 0.7)], [0.055, 0.050, 0.012], mats["lily"], 5)


def bank(mats, x, y, wide, seed):
    dice = random.Random(seed)
    for _ in range(int(9 * wide)):
        lily(mats, x + dice.gauss(0, 1.1 * wide), y - dice.random() * 0.8, dice.uniform(0.7, 1.7), dice)


def bamboo(mats, x, y, tall, lean, seed):
    dice = random.Random(seed)
    items, z = [], 0.0
    while z < tall:
        step = 1.5 + 0.02 * z
        thick = 0.25 * (1.0 - 0.72 * z / tall)
        items.append(forge.tube([(0, 0, z), (0, 0, z + step - 0.08)], [thick, thick * 0.95], mats["bamboo"][seed % 2], 10))
        items.append(kit.lathe([(0.02, 0), (thick * 1.2, 0.03), (0.02, 0.1)], (0, 0, z + step - 0.08), mats["bamboo"][1], 10))
        if z > tall * 0.35 and dice.random() < 0.85:
            side = dice.choice((-1, 1))
            tip = (side * dice.uniform(1.0, 2.0), -0.3, z + dice.uniform(0.8, 1.6))
            items.append(forge.tube([(0, 0, z), tip], [0.05, 0.02], mats["bamboo"][1], 5))
            for k in range(6):
                lx, lz = tip[0] * (0.4 + 0.12 * k), z + (tip[2] - z) * (0.4 + 0.12 * k)
                items.append(kit.shape([(lx, lz), (lx + side * 0.42, lz - 0.16 - 0.1 * (k % 2)), (lx + side * 1.0, lz - 0.50 - 0.1 * (k % 3)), (lx + side * 0.36, lz - 0.34)], -0.3 - 0.02 * k, 0.02, mats["bamboo"][k % 2]))
        z += step
    return forge.group(items, (x, y, -0.3), (0, lean, dice.random()))


def grove(path, width=1536, height=680):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2 - 2.0), 44)
    palette.black_moon(2.4, 2.4, 1.0)
    mats = palette.materials()
    dice = random.Random(4)
    for k in range(30):
        x = -SPAN / 2 + (k + 0.5) * SPAN / 30 + dice.uniform(-0.5, 0.5)
        if abs(x - 1.0) < 4.6 or abs(x + 15.6) < 2.6:
            continue
        bamboo(mats, x, 5.4 + dice.random() * 3, dice.uniform(11.5, 17.2), dice.uniform(-0.07, 0.07), k)
    torii(mats, 1.0, 3.4, 7.2, 12.6, 0.48)
    torii(mats, -15.6, 4.4, 4.6, 8.6, 0.32, 0.04, False)
    torii(mats, 17.4, 4.4, 5.0, 9.4, 0.34, -0.05)
    for x, scale, lean in ((-8.2, 1.30, 0), (-20.8, 1.12, 0.05), (9.4, 1.36, 0), (12.6, 1.0, -0.20), (22.0, 1.24, 0)):
        lantern(mats, x, 1.0, scale, lean)
    for k in range(6):
        forge.roughen(forge.box((-12.6 + k * 1.4, 2.0, 0.7), (1.34, 0.9, 1.5 - 0.2 * (k % 2)), mats["stone"][k % 3], 0.1), 0.12, 0.6, 2)
    for k in range(12):
        bank(mats, -22 + k * 4.0 + dice.uniform(-0.8, 0.8), 0.2, dice.uniform(0.9, 1.6), k)
    forge.repeat(SPAN)
    forge.render(path)


def slabs(mats, left, right, crumble=False):
    dice = random.Random(8)
    step, x, k = 2.77, left, 0
    while x < right - 0.05:
        fall = max(0.0, (x + step - (right - 3.6)) / 3.6) if crumble else 0.0
        for lane in range(3):
            if fall > 0.55 and dice.random() < 0.55:
                continue
            forge.box((x + step / 2 + (lane % 2) * 0.7, 0.66 + lane * 1.36, -0.25 - fall * fall * 0.5 * dice.random()), (step - 0.09, 1.28, 0.5), mats["stone"][(k * 2 + lane) % 3], 0.07, (dice.uniform(-0.015, 0.015), fall * 0.25 * dice.random(), 0))
        x, k = x + step, k + 1


def cliff(mats, left, right, crumble=False):
    solid = right - (2.6 if crumble else 0.0)
    dice = random.Random(4)
    forge.box(((left + solid) / 2, 0.05, -0.62), (solid - left, 0.5, 0.42), mats["lacquer"], 0.05)
    k = 0
    while left + k * 1.385 < solid - 0.05:
        x = left + k * 1.385 + 0.6925
        forge.roughen(forge.box((x, 0.5, -3.1), (1.34, 0.8, 4.4), mats["stone"][k % 2], 0.08), 0.24, 0.6, 3)
        if k % 2 == 0:
            forge.box((x, -0.24, -0.62), (0.34, 0.12, 0.34), mats["bronze"], 0.03, (0, math.pi / 4, 0))
            forge.tube([(x, 0.0, -0.9), (x + dice.uniform(-0.4, 0.4), -0.05, -2.4), (x + dice.uniform(-0.6, 0.6), 0.0, -dice.uniform(3.2, 5.0))], [0.13, 0.09, 0.02], mats["wood"], 7)
        k += 1
    count = int((solid - left) / 1.385)
    for k in range(count):
        if k % 5 in (0, 1):
            for _ in range(4):
                lily(mats, left + (k + dice.random()) * 1.385, 3.9, dice.uniform(0.5, 0.9), dice)


def slab(width_world):
    rise = 1.9 * math.sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 40)
    palette.black_moon(2.8, 1.6, 0.9)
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
