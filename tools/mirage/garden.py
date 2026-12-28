import math
import random

import forge
import ground
import kit
import palette

SPAN = 48.0


def petal(material, base, long, wide, tilt, turn, curl=0.5):
    def point(t, j):
        across = j * 2 - 1
        half = wide * math.sin(math.pi * min(1.0, t * 0.96 + 0.04)) ** 0.75 * (1 - 0.35 * t)
        x = across * half
        lift = long * t
        bow = curl * long * (t * t) - 0.35 * wide * (1 - across * across)
        y, z = lift * math.sin(tilt) + bow * math.cos(tilt), lift * math.cos(tilt) - bow * math.sin(tilt)
        return (x, -y, z)

    return forge.group([forge.surface("petal", point, 20, 10, material, True, False)], base, (0, 0, turn))


def bloom(mats, at, size, rings=3, tones=(1, 0, 1)):
    for r in range(rings):
        count = 7 + r * 2
        for k in range(count):
            turn = (k + 0.5 * (r % 2)) / count * math.tau
            petal(mats["glass"][tones[r % len(tones)]], at, size * (1.0 - 0.06 * r), size * 0.27, 0.16 + 0.42 * r, turn, 0.12 + 0.10 * r)
    kit.lathe([(0.02, 0), (size * 0.16, size * 0.05), (size * 0.12, size * 0.28), (0.02, size * 0.34)], at, mats["heart"], 14)


def looking_glass(mats, x, y, z, tall, lean=0.0, cracked=False):
    wide = tall * 0.30
    rim = [(math.cos(k / 40 * math.tau) * wide, math.sin(k / 40 * math.tau) * tall * 0.5) for k in range(40)]
    items = [kit.shape(rim, 0.0, 0.16, mats["silver"])]
    items.append(forge.tube([(px, -0.05, pz) for px, pz in rim + rim[:2]], [tall * 0.030] * 42, mats["gold"], 8))
    for k in range(12):
        a = k / 12 * math.tau
        items.append(kit.lathe([(0.02, 0), (tall * 0.032, tall * 0.012), (0.02, tall * 0.05)], (math.cos(a) * wide, -0.2, math.sin(a) * tall * 0.5), mats["gold"], 8))
    crest = [(-wide * 0.5, tall * 0.50), (-wide * 0.22, tall * 0.56), (0, tall * 0.68), (wide * 0.22, tall * 0.56), (wide * 0.5, tall * 0.50)]
    items.append(kit.shape(crest, -0.1, 0.2, mats["gold"]))
    if cracked:
        for a in (0.4, 1.5, 2.7, 3.9, 5.2):
            items.append(forge.tube([(0, -0.22, tall * 0.06), (math.cos(a) * wide * 0.5, -0.22, tall * 0.06 + math.sin(a) * tall * 0.20), (math.cos(a + 0.2) * wide * 0.92, -0.22, math.sin(a + 0.2) * tall * 0.44)], [0.05, 0.04, 0.02], mats["bark"], 5))
    return forge.group(items, (x, y, z), (0, lean, 0))


def lotus(path):
    forge.reset(1240, 800, 30.0, 0.05, (0, 7.4), 72)
    palette.dawn_light(3.0, 2.8, 1.8)
    mats = palette.materials()
    bloom(mats, (0, 2.0, 1.2), 9.6, 4, (1, 0, 1, 2))
    for s in (-1, 1):
        for k, (x, tall, z) in enumerate(((6.4, 7.4, 6.8), (9.9, 6.0, 5.4), (12.7, 4.4, 4.2))):
            looking_glass(mats, s * x, 3.6 + k * 0.5, z, tall, s * (0.10 + 0.06 * k), k == 1)
            forge.tube([(s * x, 3.8 + k * 0.5, z - tall * 0.5), (s * (x - 0.2), 3.8, 0)], [0.16, 0.24], mats["gold"], 8)
    for k in range(5):
        forge.box((0, -0.4 - k * 0.5, 1.5 - k * 0.36), (6.4 + k * 1.5, 0.9, 0.4), mats["stone"][k % 3], 0.06)
    forge.render(path)


def maple(mats, x, y, tall, seed, spread=1.0):
    dice = random.Random(seed)
    lean = dice.uniform(-0.12, 0.12)
    crown = (x + lean * tall, y, tall * 0.74)
    forge.tube([(x, y, -0.4), (x + lean * tall * 0.3, y, tall * 0.34), crown], [0.52, 0.36, 0.20], mats["bark"], 10)
    tips = []
    for k in range(6):
        side = (k + 0.5) / 6 * 2 - 1
        tip = (crown[0] + side * 3.8 * spread, y - 0.3 * (k % 2), tall * (0.86 - 0.16 * abs(side)) + dice.uniform(-0.4, 0.5))
        root = (x + lean * tall * 0.4, y, tall * dice.uniform(0.40, 0.62))
        forge.tube([root, ((root[0] + tip[0]) / 2, y, (root[2] + tip[2]) / 2 + 0.5), tip], [0.20, 0.13, 0.05], mats["bark"], 7)
        tips.append(tip)
    for tip in tips + [crown]:
        for _ in range(3):
            at = (tip[0] + dice.gauss(0, 0.8), tip[1] - dice.random() * 0.9, tip[2] + dice.gauss(0.2, 0.5))
            puff = kit.lathe([(0.02, -0.55), (1.0, -0.30), (1.35, 0.1), (0.9, 0.6), (0.02, 0.85)], (0, 0, 0), mats["leaf"][dice.randrange(3)], 11)
            forge.roughen(puff, 0.75, 0.5, 3)
            forge.group([puff], at, (dice.uniform(-0.3, 0.3), dice.uniform(-0.3, 0.3), dice.random() * 6), dice.uniform(0.85, 1.3) * spread)


def bridge(mats, x, y, wide, rise):
    def deck(t):
        across = t * 2 - 1
        return (x + across * wide / 2, rise * (1 - across * across))

    for lift, thick, tone in ((0.0, 0.34, "lacquer"), (1.5, 0.20, "lacquer"), (0.95, 0.12, "gold")):
        forge.tube([(px, y, pz + lift + 0.4) for px, pz in (deck(k / 24) for k in range(25))], [thick] * 25, mats[tone], 8)
    for k in range(9):
        px, pz = deck(k / 8)
        forge.tube([(px, y, pz + 0.2), (px, y, pz + 2.1)], [0.17, 0.17], mats["lacquer"], 8)
        kit.lathe([(0.24, 0), (0.24, 0.14), (0.14, 0.24), (0.20, 0.44), (0.02, 0.70)], (px, y, pz + 2.1), mats["gold"], 8)
    for s in (-0.55, 0.55):
        px, pz = deck((s + 1) / 2)
        forge.tube([(px, y + 0.2, -0.4), (px, y + 0.2, pz + 0.3)], [0.26, 0.24], mats["lacquer"], 8)


def reeds(mats, x, y, seed):
    dice = random.Random(seed)
    for _ in range(12):
        px, tall, lean = x + dice.gauss(0, 0.9), dice.uniform(1.2, 2.9), dice.uniform(-0.5, 0.5)
        forge.tube([(px, y, 0), (px + lean * 0.3, y, tall * 0.6), (px + lean, y, tall)], [0.07, 0.05, 0.015], mats["pad"], 5)


def garden(path, width=1536, height=680):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2 - 2.0), 44)
    palette.dawn_light(2.6, 2.2, 1.2)
    mats = palette.materials()
    for x, tall, seed, spread in ((-20.0, 13.0, 1, 1.15), (-4.4, 15.0, 2, 1.3), (12.6, 12.0, 3, 1.05), (20.6, 9.4, 4, 0.85)):
        maple(mats, x, 5.0, tall, seed, spread)
    bridge(mats, -12.2, 2.6, 11.6, 2.3)
    for x, z, tall, lean, cracked in ((2.6, 5.0, 8.4, -0.07, False), (7.2, 4.0, 6.2, 0.10, True), (17.0, 4.6, 7.4, 0.05, False), (-23.0, 3.6, 5.4, -0.10, True)):
        looking_glass(mats, x, 2.0, z, tall, lean, cracked)
        forge.tube([(x, 2.2, z - tall * 0.5), (x, 2.2, -0.3)], [0.18, 0.30], mats["gold"], 8)
    dice = random.Random(3)
    for k in range(12):
        reeds(mats, -22 + k * 4.0 + dice.uniform(-1, 1), 0.6, k)
    for k, x in enumerate((-17.4, -7.0, 4.8, 10.4, 21.6)):
        bloom(mats, (x, 0.2, 0.1), 1.5 + 0.3 * (k % 2), 3)
    for k in range(9):
        forge.roughen(kit.lathe([(0.02, -0.2), (1.2, 0.0), (0.9, 0.7), (0.02, 1.0)], (-21.4 + k * 5.4, 1.2, 0), mats["stone"][k % 3], 9), 0.5, 0.8, 2)
    forge.follow_objects()
    forge.repeat(SPAN)
    forge.render(path)


def pool(mats, left, right):
    wide = right - left
    forge.box(((left + right) / 2, 2.35, -0.2), (wide, 3.3, 0.3), mats["water"])
    dice = random.Random(12)
    for k in range(int(wide / 1.7)):
        x = left + (k + 0.5) * wide / int(wide / 1.7) + dice.uniform(-0.5, 0.5)
        y = dice.uniform(1.0, 3.7)
        streak = kit.lathe([(0.02, 0), (1.0, 0.012), (0.02, 0.024)], (0, 0, 0), mats["sheen"], 20, 0.10)
        forge.group([streak], (x, y, -0.04), (0, 0, 0), dice.uniform(0.5, 1.2))
        if k % 3 == 1:
            pad = kit.lathe([(0.02, 0.03), (0.72, 0.03), (0.78, 0.08), (0.02, 0.05)], (0, 0, 0), mats["pad"], 18)
            forge.group([pad], (x + 0.8, dice.uniform(1.6, 3.6), -0.03), (0, 0, 0), dice.uniform(0.6, 1.1))


def rim(mats, left, right, crumble=False):
    solid = right - (2.6 if crumble else 0.0)
    dice = random.Random(4)
    k = 0
    while left + k * 1.385 < solid - 0.05:
        x = left + k * 1.385 + 0.6925
        forge.roughen(forge.box((x, 0.36, -0.22), (1.33, 0.78, 0.56), mats["stone"][(k * 2) % 3], 0.10), 0.10, 0.6, 2)
        forge.roughen(forge.box((x, 0.55, -3.0), (1.34, 0.8, 5.0), mats["stone"][k % 2], 0.08), 0.24, 0.6, 3)
        if k % 2:
            fall = dice.uniform(2.6, 5.0)
            forge.tube([(x, -0.06, -0.30), (x + 0.05, -0.12, -1.2), (x, -0.05, -fall)], [0.17, 0.12, 0.03], mats["silver"] if k % 4 == 1 else mats["water"], 7)
        else:
            for j in range(3):
                petal(mats["glass"][j % 2], (x + (j - 1) * 0.28, -0.10, -0.62), 0.62, 0.20, 0.5, (j - 1) * 0.7, 0.3)
        k += 1


def slab(width_world):
    rise = 1.9 * math.sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 40)
    palette.dawn_light(2.8, 1.7, 1.2)
    return width_world / ground.UNIT


def floor(path):
    span = slab(ground.TILE)
    mats = palette.materials()
    pool(mats, -span / 2, span / 2)
    rim(mats, -span / 2, span / 2)
    forge.follow_objects()
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = slab(ground.EDGE)
    mats = palette.materials()
    pool(mats, -span / 2 - 2.77, 0.8)
    rim(mats, -span / 2 - 2.77, 3.2, True)
    forge.render(path)
