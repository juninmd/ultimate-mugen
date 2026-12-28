import math
import random

import beast
import forge
import ground
import palette

SPAN = 48.0


def scene(width, height, samples=40):
    forge.reset(width, height, SPAN, 0.0, (0, SPAN * height / width / 2), samples)
    palette.night_light()
    return palette.materials()


def arms(path, width=1536, height=640):
    mats = scene(width, height)
    for x, tall, sway, hook, thick, turns in ((-19.0, 11.5, 2.2, -2.2, 1.55, 1.15), (-6.5, 7.0, -1.4, 1.7, 1.15, 1.2), (6.0, 12.5, -2.4, 2.3, 1.65, 1.1), (17.0, 8.0, 1.8, -1.8, 1.25, 1.2)):
        way = 1 if hook > 0 else -1
        forge.group(beast.arm(mats, beast.curl(x, 6.0, tall, sway, hook, turns), thick, -way, 18), (0, 0, -1.2))
    dice = random.Random(4)
    for k in range(26):
        x = -24 + k * 1.85 + dice.uniform(-0.5, 0.5)
        beast.disc(mats["pale"], (x, 4.0 + k % 3, dice.uniform(-0.6, 0.5)), dice.uniform(0.25, 0.75), (0, 0, 0))
    forge.repeat(SPAN)
    forge.render(path)


def ring(material, center, radius, thick, turn=(0, 0, 0)):
    item = forge.tube([(radius * math.cos(a), 0, radius * math.sin(a)) for a in (k / 18 * math.tau for k in range(19))], [thick] * 19, material)
    item.location, item.rotation_euler = center, turn
    return item


def lantern(mats, x, y, z, size=1.0):
    parts = [
        forge.box((0, 0, 0), (0.90, 0.90, 1.20), mats["ghost"], 0.10),
        forge.box((0, 0, 0.78), (1.30, 1.30, 0.26), mats["gold"], 0.08),
        forge.box((0, 0, -0.74), (1.20, 1.20, 0.22), mats["gold"], 0.08),
        forge.tube([(0, 0, 0.8), (0, 0, 1.15), (0, 0, 1.55)], [0.50, 0.28, 0.05], mats["gold"]),
        ring(mats["iron"], (0, 0, 1.75), 0.24, 0.06),
    ]
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(forge.tube([(sx * 0.48, sy * 0.48, -0.7), (sx * 0.48, sy * 0.48, 0.7)], [0.08, 0.08], mats["gold"]))
    return forge.group(parts, (x, y, z), (0, 0.10, 0.4), size)


def mast(mats, x, tall, lean, sail):
    parts = [forge.tube([(0, 0, -1), (0, 0, tall * 0.5), (0, 0, tall)], [0.78, 0.66, 0.50], mats["mast"], 22)]
    for z in (1.4, 4.2, 7.4, 11.0):
        parts.append(ring(mats["iron"], (0, 0, z), 0.74, 0.13, (math.pi / 2, 0, 0)))
    yard = tall * 0.90
    parts.append(forge.tube([(-6.6, -0.6, yard - 0.4), (0, -0.7, yard), (6.6, -0.6, yard + 0.4)], [0.20, 0.40, 0.20], mats["mast"], 18))
    dice = random.Random(sail)
    ends = [dice.uniform(0.35, 1.0) for _ in range(17)]

    def cloth(t, j):
        spot = j * 16
        low = ends[int(spot)] * (1 - spot % 1) + ends[min(16, int(spot) + 1)] * (spot % 1)
        fall = t * 6.2 * low
        return ((j - 0.5) * 12.4 * (1 - 0.10 * math.sin(t * math.pi)), -0.7 - 1.5 * math.sin(t * math.pi) * math.sin(j * math.pi) + 0.18 * math.sin(j * 40), yard - 0.2 - fall)

    parts.append(forge.surface("cloth", cloth, 26, 96, mats["sail"], True, False))
    for s in (-1, 1):
        for k in range(4):
            parts.append(forge.tube([(s * 0.4, 0, tall * 0.84), (s * (2.6 + k * 1.05), 0.4, 0.8)], [0.075, 0.075], mats["rope"]))
        for k in range(7):
            z = 1.6 + k * 1.35
            near, far = (1 - (z - 0.8) / (tall * 0.84 - 0.8)), 0.4
            parts.append(forge.tube([(s * (far + 2.2 * near), 0.35, z), (s * (far + 5.35 * near), 0.35, z)], [0.055, 0.055], mats["rope"]))
    return forge.group(parts, (x, 5, 0), (0, lean, 0))


def barrel(mats, x, y, size, turn=(0, 0, 0)):
    def side(t, j):
        r = 0.78 + 0.24 * math.sin(t * math.pi)
        return (r * math.cos(j * math.tau), r * math.sin(j * math.tau), (t - 0.5) * 2.3)

    parts = [forge.surface("barrel", side, 16, 26, mats["mast"], False), forge.surface("lid", lambda t, j: (0.78 * t * math.cos(j * math.tau), 0.78 * t * math.sin(j * math.tau), 1.12), 4, 26, mats["plank"][1])]
    for z in (-0.80, -0.30, 0.30, 0.80):
        parts.append(ring(mats["iron"], (0, 0, z), 0.80 + 0.24 * math.cos(z / 1.15 * math.pi / 2), 0.075, (math.pi / 2, 0, 0)))
    return forge.group(parts, (x, y, 1.15 * size), turn, size)


def rigging(path, width=1536, height=560):
    mats = scene(width, height)
    mast(mats, -13.0, 15.5, -0.03, 5)
    mast(mats, 11.5, 14.0, 0.05, 9)
    dice = random.Random(3)
    for k in range(48):
        x = -23.5 + k
        if k % 12 in (5, 6) and k > 24:
            continue
        broken = dice.random() < 0.12
        tall = 1.0 if broken else 2.35
        parts = [forge.tube([(0, 0, 0), (0, 0, tall * 0.3), (0, 0, tall * 0.62), (0, 0, tall)], [0.10, 0.25, 0.12, 0.17], mats["hull"], 14)]
        forge.group(parts, (x, 3.0, 0), (0, dice.uniform(-0.05, 0.05) * (4 if broken else 1), 0))
    for left, right, lean in ((-24.0, -10.5, 0.0), (-10.3, 4.8, 0.012), (7.2, 16.8, -0.014), (19.2, 24.0, 0.0)):
        rail = forge.box(((left + right) / 2, 3.0, 2.5), (right - left, 0.72, 0.36), mats["plank"][2], 0.10, (0, lean, 0))
        forge.roughen(rail, 0.10, 0.5, 3)
    for x in (-24.0, -10.4, 5.0, 7.0, 17.0, 19.0):
        forge.box((x, 2.9, 1.7), (0.85, 0.85, 3.4), mats["mast"], 0.12)
        forge.group([beast.disc(mats["gold"], (0, 0, 0), 0.52, (0, 0, 0))], (x, 2.9, 3.7))
    for x, z, size in ((-17.0, 7.2, 1.15), (-9.4, 5.6, 0.95), (7.6, 6.2, 1.05), (15.4, 7.6, 1.15)):
        lantern(mats, x, 2.0, z, size)
        forge.tube([(x, 2.0, z + 1.8 * size), (x + 0.3, 3.2, z + 7)], [0.06, 0.06], mats["rope"])
    for x, y, size, turn in ((-5.6, 1.6, 1.0, (0, 0, 0)), (-3.7, 2.0, 0.92, (0, 0, 0)), (-4.7, 1.0, 0.85, (math.pi / 2, 0, 0.5)), (21.4, 1.6, 1.05, (0, 0, 0)), (1.4, 1.2, 0.8, (math.pi / 2, 0, 1.2))):
        barrel(mats, x, y, size, turn)
    for k in range(5):
        ring(mats["rope"], (9.2 + 0.05 * k, 1.4, 0.22 + 0.25 * k), 1.05 - 0.09 * k, 0.17, (math.pi / 2, 0, 0))
    for k in range(30):
        beast.disc(mats["shell"], (dice.uniform(-24, 24), 2.5, dice.uniform(0.0, 0.7)), dice.uniform(0.14, 0.34), (dice.random(), 0, 0))
    forge.repeat(SPAN)
    forge.render(path)


def deck(mats, left, right, seed, crumble=False):
    dice = random.Random(seed)
    for lane in range(6):
        wide, x = 0.70, left - (lane * 1.37) % 3.1
        while x < right - 0.1:
            long = min(dice.choice((3.1, 4.1, 5.3)), right - x)
            if right - x - long < 1.0:
                long = right - x
            fall = max(0.0, (x + long - (right - 3.6)) / 3.6) if crumble else 0.0
            long -= 1.3 * dice.random() * (fall > 0)
            tilt = (dice.uniform(-0.03, 0.03), fall * 0.10 * dice.random(), 0)
            forge.box((x + long / 2, 0.35 + lane * wide, -0.22 - dice.uniform(0, 0.05) - fall * 0.2 * dice.random()), (long - 0.06, wide - 0.05, 0.44), dice.choice(mats["plank"]), 0.05, tilt)
            for end in (0.22, long - 0.28):
                beast.disc(mats["iron"], (x + end, 0.35 + lane * wide, 0.0), 0.075, (0, 0, 0))
            x += long if not crumble else max(long, 1.0)


def strakes(mats, left, right, crumble=False):
    dice = random.Random(12)
    middle, wide = (left + right) / 2, right - left
    forge.box((middle, -0.05, -0.62), (wide, 0.62, 0.36), mats["gold"], 0.08)
    for k in range(7):
        gone = (0.35 + 0.42 * k) if crumble else 0.0
        row = forge.box((middle - gone / 2, 0.35 + 0.06 * k, -1.24 - k * 0.82), (wide - gone, 0.7, 0.78), mats["hull"], 0.10)
        forge.roughen(row, 0.12, 0.5, 4)
    x, k = left + 1.385, 0
    while x < right - (2.6 if crumble else 0.6):
        if k % 2 == 0:
            ring(mats["gold"], (x, -0.16, -2.35), 0.62, 0.15)
            beast.disc(mats["ghost"], (x, 0.0, -2.35), 0.50, (math.pi / 2, 0, 0))
            for angle in (0, math.pi / 2):
                forge.box((x, -0.40, -2.35), (1.10, 0.10, 0.10), mats["iron"], 0.02, (0, angle, 0))
        else:
            for _ in range(5):
                beast.disc(mats["shell"], (x + dice.uniform(-0.7, 0.7), -0.10, -2.3 - dice.random() * 1.8), dice.uniform(0.10, 0.26), (dice.random(), 0, 0))
        x += 2.77
        k += 1


def boards(width_world):
    rise = 1.9 * math.sin(ground.PITCH)
    center = rise + (14 - 64) / ground.UNIT
    size = (round(width_world * ground.TEXELS), round(128 * ground.TEXELS))
    forge.reset(*size, max(width_world, 128) / ground.UNIT, ground.PITCH, (0, center / math.cos(ground.PITCH)), 40)
    palette.night_light(3.6, 1.5, 0.9)
    forge.sun((0.15, 0.85, -0.45), (1.0, 0.72, 0.44), 2.6)
    return width_world / ground.UNIT


def floor(path):
    span = boards(ground.TILE)
    mats = palette.materials()
    deck(mats, -span / 2, span / 2, 21)
    strakes(mats, -span / 2, span / 2)
    forge.repeat(span)
    forge.render(path)


def floor_edge(path):
    span = boards(ground.EDGE)
    mats = palette.materials()
    deck(mats, -span / 2 - 4, 2.1, 9, True)
    strakes(mats, -span / 2 - 2.77, 2.0, True)
    forge.render(path)
