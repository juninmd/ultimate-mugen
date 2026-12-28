import math
import random

import forge
import ground
import kit
import palette

SPAN = 48.0


def cherry(mats, at, tall, spread, seed, puffs=4, thick=0.9, bare=False, glow=0.0):
    dice = random.Random(seed)
    x, y, z = at
    bend = dice.uniform(-0.10, 0.10) * tall
    knee = (x + bend, y, z + tall * 0.34)
    fork = (x + bend * 0.4, y, z + tall * 0.52)
    forge.tube([(x, y, z - 0.3), knee, fork], [thick, thick * 0.74, thick * 0.56], mats["bark"], 14)
    for k in range(6):
        a = k / 6 * math.tau + 0.3
        forge.tube([(x, y, z + thick * 1.1), (x + math.cos(a) * thick * 1.5, y + math.sin(a) * thick * 0.9, z + thick * 0.2), (x + math.cos(a) * thick * 2.6, y + math.sin(a) * thick * 1.3, z - 0.3)], [thick * 0.42, thick * 0.30, thick * 0.10], mats["bark"], 7)
    tips = []
    for k in range(9):
        side = (k + 0.5) / 9 * 2 - 1
        rise = 0.98 - 0.40 * abs(side) ** 1.6 + dice.uniform(-0.05, 0.05)
        tip = (fork[0] + side * spread, y + dice.uniform(-0.6, 0.8), z + tall * rise)
        middle = ((fork[0] + tip[0]) / 2 + dice.uniform(-0.3, 0.3), y, (fork[2] + tip[2]) / 2 + tall * 0.05)
        forge.tube([fork, middle, tip], [thick * 0.42, thick * 0.24, thick * 0.07], mats["bark"], 8)
        tips += [tip, middle]
        for _ in range(3):
            twig = (tip[0] + dice.gauss(0, spread * 0.12), tip[1] - 0.3, tip[2] + dice.uniform(-0.04, 0.10) * tall)
            forge.tube([middle, twig], [thick * 0.12, thick * 0.03], mats["bark"], 5)
    if bare:
        for tip in tips[::2]:
            for _ in range(4):
                fleck = kit.lathe([(0.02, 0), (0.16, 0.05), (0.02, 0.12)], (0, 0, 0), mats["bloom"][1], 6)
                forge.group([fleck], (tip[0] + dice.gauss(0, 0.4), tip[1] - 0.4, tip[2] + dice.gauss(0, 0.4)))
        return
    size = spread * 0.155
    for tip in tips:
        for _ in range(puffs):
            place = (tip[0] + dice.gauss(0, size * 0.75), tip[1] - dice.random() * size, tip[2] + dice.gauss(size * 0.2, size * 0.45))
            puff = kit.lathe([(0.02, -0.52), (0.95, -0.32), (1.28, 0.06), (0.88, 0.56), (0.02, 0.82)], (0, 0, 0), mats["bloom"][dice.choice((0, 0, 1, 1, 2))], 11)
            forge.roughen(puff, 0.85, 0.42, 3)
            forge.group([puff], place, (dice.uniform(-0.3, 0.3), dice.uniform(-0.3, 0.3), dice.random() * 6), size * dice.uniform(0.7, 1.15))
        if dice.random() < glow:
            fleck = kit.lathe([(0.02, 0), (0.20, 0.07), (0.02, 0.16)], (0, 0, 0), mats["petal"], 6)
            forge.group([fleck], (tip[0] + dice.gauss(0, size), tip[1] - size * 1.6, tip[2] + dice.gauss(0, size * 0.6)), scale=size * 0.8)


def blade(mats, x, y, foot, tall, lean=0.0, tone="blade"):
    wide = tall * 0.022
    edge = [(-wide, 0.0), (-wide, tall * 0.93), (wide * 1.0, tall), (wide, 0.0)]
    items = [kit.shape(edge, -0.05, 0.10, mats[tone])]
    items.append(kit.lathe([(0.02, 0), (tall * 0.055, 0.02), (tall * 0.055, tall * 0.014), (0.02, tall * 0.02)], (0, 0, 0), mats["gold"], 12))
    items.append(forge.tube([(0, 0, 0), (0, 0, -tall * 0.20)], [tall * 0.024, tall * 0.022], mats["wrap"], 8))
    return forge.group(items, (x, y, foot), (0, lean, 0))


def rope(mats, x, y, z, half, thick):
    sag = [(x + (k / 10 * 2 - 1) * half, y, z - 0.35 * half * (1 - (k / 5 - 1) ** 2)) for k in range(11)]
    forge.tube(sag, [thick] * 11, mats["rope"], 8)
    for k in (3, 5, 7):
        px, py, pz = sag[k]
        s = half * 0.16
        kit.shape([(px - s, pz), (px + s, pz), (px + s, pz - s * 2), (px + s * 2, pz - s * 2), (px + s * 2, pz - s * 4.4), (px, pz - s * 4.4), (px, pz - s * 2.2), (px - s, pz - s * 2.2)], py - 0.15, 0.04, mats["paper"])


def elder(path):
    forge.reset(1320, 900, 40.0, 0.02, (0, 12.6), 72)
    palette.night_light(2.8, 2.8, 1.4)
    mats = palette.materials()
    hill = kit.lathe([(16.5, 0), (14.0, 1.2), (9.0, 2.6), (4.0, 3.4), (0.02, 3.6)], (0, 4.0, 0), mats["moss"], 40, 0.5)
    forge.roughen(hill, 0.8, 1.6, 3)
    cherry(mats, (0, 1.6, 2.8), 19.0, 13.4, 8, 5, 1.7, glow=0.8)
    rope(mats, 0.2, -0.6, 7.6, 1.9, 0.26)
    for ring, (count, reach, foot, tall) in enumerate(((13, 17.6, 3.4, 9.6), (11, 14.2, 1.4, 6.6))):
        for k in range(count):
            a = math.pi * (k + 0.5) / count
            px = -math.cos(a) * reach
            if abs(px) < 5.0:
                continue
            blade(mats, px, -1.0 - ring, foot + 3.0 * math.sin(a) + ring * 0.4, tall, px / reach * 0.10)
    forge.render(path)


def grove(path, width=1536, height=680):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2 - 2.0), 44)
    palette.night_light(2.4, 2.0, 1.0)
    mats = palette.materials()
    dice = random.Random(5)
    for k in range(24):
        x = -SPAN / 2 + (k + 0.5) * SPAN / 24
        blade(mats, x, 6.4, 1.6 + 0.5 * (k % 2), 6.4 + 2.2 * ((k * 7) % 4) / 3, dice.uniform(-0.04, 0.04), "blade" if k % 3 else "steel")
    for x, tall, spread, seed in ((-19.6, 12.6, 5.0, 3), (-3.0, 14.4, 6.0, 5), (13.4, 12.0, 4.8, 9)):
        cherry(mats, (x, 4.0, 0), tall, spread, seed, 4, 0.62, glow=0.4)
    for k in range(8):
        forge.roughen(kit.lathe([(0.02, -0.2), (1.5, 0.0), (1.1, 0.9), (0.02, 1.3)], (-21 + k * 6.0, 1.0, 0), mats["stone"][k % 3], 9), 0.5, 0.8, 2)
    for x in (-11.4, 5.6, 20.6):
        kit.lathe([(0.95, 0), (0.95, 0.35), (0.40, 0.55), (0.34, 2.4), (0.75, 2.8), (0.80, 3.0), (0.2, 3.05)], (x, 1.8, -0.1), mats["stone"][1], 6)
        kit.lathe([(0.52, 3.0), (0.52, 3.9), (0.1, 3.92)], (x, 1.8, -0.1), mats["petal"], 6)
        kit.lathe([(1.30, 3.84), (1.12, 4.1), (0.40, 4.7), (0.2, 5.0), (0.02, 5.4)], (x, 1.8, -0.1), mats["stone"][2], 6)
    for k in range(70):
        fleck = kit.lathe([(0.02, 0), (0.17, 0.05), (0.02, 0.12)], (0, 0, 0), mats["bloom"][1], 6)
        forge.group([fleck], (dice.uniform(-SPAN / 2, SPAN / 2), 0.2, dice.uniform(-0.1, 0.5)), (dice.random(), dice.random(), 0), dice.uniform(0.7, 1.3))
    forge.follow_objects()
    forge.repeat(SPAN)
    forge.render(path)


def litter(mats, left, right, count, seed):
    dice = random.Random(seed)
    for _ in range(count):
        fleck = kit.lathe([(0.02, 0), (0.15, 0.02), (0.02, 0.05)], (0, 0, 0), mats["bloom"][dice.randrange(2)], 6, 0.6)
        forge.group([fleck], (dice.uniform(left, right), dice.uniform(0.8, 3.9), 0.02), (0, 0, dice.random() * 6), dice.uniform(0.7, 1.4))


def court(mats, left, right):
    step, x, k = 2.77, left, 0
    while x < right - 0.05:
        for lane in range(3):
            forge.box((x + step / 2 + (lane % 2) * 0.7, 0.66 + lane * 1.36, -0.25), (step - 0.07, 1.30, 0.5), mats["slate"], 0.05)
        x, k = x + step, k + 1
    litter(mats, left, right, int((right - left) * 5), 7)
    for lane in range(4):
        drift = [(left + (right - left) * t / 12, 1.3 + lane * 0.75 + 0.16 * math.sin(t * 2.1 + lane), 0.0) for t in range(13)]
        for px, py, pz in drift[lane % 2 :: 2]:
            heap = kit.lathe([(0.02, 0), (0.95, 0.015), (0.02, 0.10)], (0, 0, 0), mats["bloom"][lane % 2], 12, 0.35)
            forge.group([heap], (px, py, pz))


def rim(mats, left, right, crumble=False):
    solid = right - (2.6 if crumble else 0.0)
    dice = random.Random(4)
    k = 0
    while left + k * 1.385 < solid - 0.05:
        x = left + k * 1.385 + 0.6925
        forge.roughen(forge.box((x, 0.36, -0.40), (1.34, 0.78, 0.60), mats["stone"][(k * 2) % 3], 0.10), 0.10, 0.6, 2)
        forge.roughen(forge.box((x, 0.55, -3.1), (1.36, 0.8, 4.9), mats["stone"][k % 2], 0.08), 0.26, 0.6, 3)
        if k % 2 == 0:
            blade(mats, x, -0.10, -4.4, 3.2, 0.0, "blade" if k % 4 else "steel")
        else:
            forge.tube([(x, 0.0, -0.7), (x + dice.uniform(-0.5, 0.5), -0.08, -2.0), (x + dice.uniform(-0.7, 0.7), 0.0, -dice.uniform(3.0, 4.6))], [0.16, 0.11, 0.03], mats["bark"], 7)
        k += 1


def slab(width_world):
    rise = 1.9 * math.sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 40)
    palette.night_light(2.8, 1.6, 1.0)
    return width_world / ground.UNIT


def floor(path):
    span = slab(ground.TILE)
    mats = palette.materials()
    court(mats, -span / 2, span / 2)
    rim(mats, -span / 2, span / 2)
    forge.follow_objects()
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = slab(ground.EDGE)
    mats = palette.materials()
    court(mats, -span / 2 - 2.77, 1.0)
    rim(mats, -span / 2 - 2.77, 3.2, True)
    forge.render(path)
