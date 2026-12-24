import math

import numpy as np

import kit

import skies
from kit import TAU, forge

EYES = {
    "fight": kit.FIGHT,
    "aisle": dict(at=(8.4, -14, 7.0), look=(-2.6, 30, 6.2), lens=23),
    "throne": dict(at=(-3.1, 15.0, 1.1), look=(0.6, 34, 8.4), lens=27),
}
MOODS = {
    "night": dict(sky=skies.night, haze=(0.075, 0.055, 0.17), back=(0.50, 0.55, 1.0), fill=(1.0, 0.66, 0.40), lit=1.0),
    "dawn": dict(sky=skies.dawn, haze=(0.50, 0.36, 0.34), back=(1.0, 0.76, 0.48), fill=(0.62, 0.70, 1.0), lit=0.0),
}


def star(size, inner=0.40):
    return [((size if k % 2 == 0 else size * inner) * math.sin(k * math.pi / 5), (size if k % 2 == 0 else size * inner) * math.cos(k * math.pi / 5)) for k in range(10)]


def skyline(image, lit):
    height, width = image.shape[:2]
    rng = np.random.default_rng(14)
    base = int(height * 0.79)
    for depth, (tone, tall) in enumerate((((0.10, 0.035, 0.13), 0.115), ((0.045, 0.025, 0.085), 0.088), ((0.014, 0.012, 0.035), 0.060))):
        x = 0
        while x < width:
            wide = int(rng.integers(22, 74))
            top = base - int(height * tall * rng.uniform(0.35, 1.0))
            color = np.array(tone) if lit else np.array((0.42, 0.26, 0.34)) * (1 - depth * 0.28)
            image[top:base, x:x + wide] = color
            if rng.random() < 0.4:
                image[top - int(rng.integers(10, 46)):top, x + wide // 2:x + wide // 2 + 2] = color
            for row in range(top + 5, base, 7):
                for column in range(x + 4, min(x + wide - 4, width - 2), 6):
                    if lit and rng.random() < 0.34:
                        image[row:row + 3, column:column + 3] = np.array([(1.0, 0.62, 0.26), (0.30, 0.80, 1.0), (1.0, 0.24, 0.42)][rng.integers(3)]) * rng.uniform(0.35, 1.0)
            x += wide + int(rng.integers(0, 6))
    image[base:] = np.array((0.03, 0.02, 0.06)) if lit else np.array((0.5, 0.36, 0.34))
    if lit:
        v, u = np.mgrid[0:height, 0:width]
        for x, lean in ((0.36, -0.30), (0.45, 0.16), (0.58, -0.14), (0.66, 0.32)):
            away = np.abs((u / width - x) - lean * (0.79 - v / height)) / (0.003 + 0.05 * np.clip(0.79 - v / height, 0, 1))
            image += (np.exp(-away**2) * np.clip(1 - (0.79 - v / height) * 1.5, 0, 1) * (v < base) * 0.22)[..., None] * np.array((0.7, 0.8, 1.0))
    return image


def window(x, y, wide, tall, frame, gold):
    half = wide / 2
    for s in (-1, 1):
        forge.box((x + s * half, y, tall / 2 + 1.4), (0.55, 0.9, tall), frame, 0.06)
    kit.ring((x, y, tall + 1.4), half - 0.27, 0.55, 0.45, frame, 0.0, 0.5, 36)
    kit.ring((x, y - 0.5, tall + 1.4), half - 0.36, 0.10, 0.06, gold, 0.0, 0.5, 36)
    for k in (-1, 0, 1):
        forge.box((x + k * half * 0.5, y, tall / 2 + 1.4 + (0 if k else half * 0.5)), (0.14, 0.2, tall + (half * 0.75 if k else half)), frame)
    for k in range(1, 6):
        forge.box((x, y, 1.4 + tall * k / 5), (wide, 0.2, 0.13), frame)
    kit.ring((x, y - 0.12, tall + 1.4 + half * 0.36), half * 0.30, 0.14, 0.12, gold)


def column(x, y, tall, marble, gold):
    kit.lathe([(1.25, 0), (1.25, 0.5), (1.05, 0.62), (1.1, 0.8), (0.86, 1.0)], (x, y, 0), marble, 24)
    kit.lathe([(1.06, 0.60), (1.15, 0.70), (1.06, 0.80)], (x, y, 0), gold, 24)

    def flute(t, j):
        angle = j * TAU
        r = (0.80 - 0.10 * t) * (1 - 0.075 * abs(math.sin(angle * 9)))
        return (x + r * math.cos(angle), y + r * math.sin(angle), 1.0 + t * (tall - 2.4))

    forge.surface("shaft", flute, 4, 144, marble)
    kit.lathe([(0.74, 0), (0.86, 0.15), (0.80, 0.3), (1.05, 0.95), (1.35, 1.2), (1.35, 1.5)], (x, y, tall - 1.5), gold, 24)


def banner(x, y, top, red, gold, drop=7.4, wide=2.5):
    points = [(-wide / 2, top), (wide / 2, top), (wide / 2, top - drop), (0, top - drop + 1.1), (-wide / 2, top - drop)]
    kit.shape([(x + a, b) for a, b in points], y, 0.06, red)
    for s in (-1, 1):
        forge.box((x + s * (wide / 2 - 0.12), y - 0.03, top - drop / 2), (0.10, 0.04, drop - 0.2), gold)
    kit.shape([(x + a, top - 2.9 + b) for a, b in star(0.95)], y - 0.09, 0.08, gold)
    forge.tube([(x - wide / 2 - 0.4, y, top + 0.05), (x + wide / 2 + 0.4, y, top + 0.05)], [0.09, 0.09], gold, 10)


def cannon(x, y, facing, bronze, wood):
    parts = [
        forge.tube([(0, 0.9, 1.15), (0, -0.4, 1.35), (0, -2.0, 1.62), (0, -2.9, 1.78)], [0.46, 0.42, 0.33, 0.30], bronze, 20),
        forge.tube([(0, -2.75, 1.75), (0, -3.05, 1.81)], [0.40, 0.40], bronze, 20),
        forge.box((0, 0.6, 0.72), (0.8, 2.6, 0.4), wood, 0.05),
    ]
    for s in (-1, 1):
        wheel = kit.ring((0, 0, 0), 0.62, 0.16, 0.09, wood, sides=28)
        wheel.location, wheel.rotation_euler = (s * 0.62, 0, 0.8), (0, 0, math.pi / 2)
        parts.append(wheel)
        for k in range(4):
            parts.append(forge.box((s * 0.62, 0, 0.8), (0.08, 0.10, 1.3), wood, 0, (k * math.pi / 4, 0, 0)))
    forge.group(parts, (x, y, 0), (0, 0, facing), 1.15)


def chandelier(x, y, z, gold, flame, power):
    for r, dz in ((1.5, 0.0), (0.9, 0.75)):
        hoop = kit.ring((0, 0, 0), r, 0.10, 0.06, gold, sides=40)
        hoop.location, hoop.rotation_euler = (x, y, z + dz), (math.pi / 2, 0, 0)
        for k in range(10):
            a = k / 10 * TAU
            cx, cy = x + (r + 0.05) * math.cos(a), y + (r + 0.05) * math.sin(a)
            forge.tube([(cx, cy, z + dz), (cx, cy, z + dz + 0.22)], [0.05, 0.05], gold, 6)
            if flame:
                forge.tube([(cx, cy, z + dz + 0.20), (cx, cy, z + dz + 0.34), (cx, cy, z + dz + 0.56)], [0.07, 0.075, 0.01], flame, 6)
    for k in range(4):
        a = k / 4 * TAU + 0.4
        forge.tube([(x + 1.5 * math.cos(a), y + 1.5 * math.sin(a), z), (x, y, z + 2.6)], [0.025, 0.025], gold, 4)
    forge.tube([(x, y, z + 2.6), (x, y, 19)], [0.04, 0.04], gold, 4)
    if power:
        kit.lamp((x, y, z - 0.4), (1.0, 0.60, 0.26), power, 0.8)


def throne(y, marble, gold, red, black, glow):
    for k in range(5):
        forge.box((0, y + k * 0.7, k * 0.38 + 0.0), (15 - k * 1.7, 7, 0.38), marble, 0.04)
        forge.box((0, y + k * 0.7 - 3.52, k * 0.38), (3.2, 0.06, 0.40), red)
        forge.box((0, y + k * 0.7 - 3.52, k * 0.38 + 0.15), (15 - k * 1.7, 0.05, 0.06), gold)
    y, z = y + 3.4, 1.75
    forge.box((0, y, z + 0.6), (2.5, 1.7, 1.1), black, 0.08)
    forge.box((0, y - 0.05, z + 1.2), (2.0, 1.6, 0.16), red, 0.06)
    kit.shape([(-1.25, z), (1.25, z), (1.4, z + 4.0), (0.8, z + 4.7), (0, z + 5.3), (-0.8, z + 4.7), (-1.4, z + 4.0)], y + 0.7, 0.4, gold)
    kit.shape([(-0.95, z + 1.2), (0.95, z + 1.2), (1.05, z + 3.7), (0, z + 4.6), (-1.05, z + 3.7)], y + 0.62, 0.1, red)
    for s in (-1, 1):
        forge.box((s * 1.2, y - 0.1, z + 1.5), (0.3, 1.7, 0.3), gold, 0.06)
        kit.lathe([(0.05, 0.65), (0.26, 0.45), (0.26, 0.2), (0.1, 0)], (s * 1.35, y + 0.8, z + 4.0), gold, 12)
    for k in range(24):
        a = k / 24 * TAU
        long = 3.9 if k % 2 else 4.9
        c, s = math.cos(a), math.sin(a)
        kit.shape([(2.7 * c - 0.18 * s, 9.6 + 2.7 * s + 0.18 * c), (2.7 * c + 0.18 * s, 9.6 + 2.7 * s - 0.18 * c), (long * c, 9.6 + long * s)], y + 1.9, 0.12, gold)
    kit.ring((0, y + 1.8, 9.6), 2.55, 0.26, 0.16, gold)
    kit.shape([(a, 9.6 + b) for a, b in star(2.5)], y + 1.55, 0.3, glow)


def build(mood, eye, size, samples):
    look = MOODS[mood]
    lit = look["lit"]
    made = kit.scene(size, EYES[eye], look["haze"], 0.5, samples)
    kit.backdrop(skyline(look["sky"](), lit), 120, 330, -46, 1.0)
    marble = forge.stone("marble", (0.17, 0.16, 0.20), (0.50, 0.47, 0.52), 0, 0.7, 0.06, 0.0, 0.26)
    slate = forge.stone("slate", (0.030, 0.028, 0.048), (0.105, 0.095, 0.135), 0, 0.8, 0.12, 0.0, 0.42)
    gold = kit.plain("gold", (0.90, 0.52, 0.16), 0.30, 0.8)
    red = kit.plain("red", (0.44, 0.010, 0.028), 0.65)
    black = kit.plain("black", (0.03, 0.02, 0.03), 0.3)
    glow = forge.glow("star", (1.0, 0.03, 0.045), 1.25) if lit else kit.plain("star", (0.5, 0.02, 0.05), 0.3)
    flame = forge.glow("flame", (1.0, 0.62, 0.22), 9.0) if lit else None
    pale = forge.stone("pale", (0.20, 0.19, 0.23), (0.44, 0.42, 0.47), 0, 0.9, 0.05, 0.0, 0.20)
    onyx = forge.stone("onyx", (0.022, 0.018, 0.034), (0.075, 0.060, 0.090), 0, 0.9, 0.05, 0.0, 0.18)
    seam = kit.plain("seam", (0.40, 0.24, 0.08), 0.35, 1.0)
    forge.box((0, 14, -0.34), (60, 46, 0.6), seam)
    for i in range(-19, 19):
        for j in range(33):
            forge.box((i * 1.4 + 0.7, -7.4 + j * 1.4 + 0.7, -0.1), (1.375, 1.375, 0.2), pale if (i + j) % 2 else onyx)
    forge.box((0, 14.2, 0.02), (3.4, 22, 0.05), red)
    for s in (-1, 1):
        forge.box((s * 1.6, 14.2, 0.05), (0.14, 22, 0.02), gold)
    throne(27.5, marble, gold, red, black, glow)
    for x, wide, tall in ((0, 8.8, 13.0), (-10.4, 7.4, 11.5), (10.4, 7.4, 11.5), (-20, 7.4, 11.5), (20, 7.4, 11.5)):
        window(x, 38, wide, tall, slate, gold)
    forge.box((0, 38, 0.7), (60, 1.2, 1.5), slate, 0.06)
    for x in (-15.2, -5.4, 5.4, 15.2):
        forge.box((x, 38.2, 11), (1.5 if abs(x) > 6 else 1.7, 1.0, 24), slate)
    for s in (-1, 1):
        for k, y in enumerate((8.5, 15, 21.5, 28)):
            column(s * (8.0 + k * 0.35), y, 15.5, marble, gold)
            forge.box((s * (8.0 + k * 0.35), y, 16.3), (3.0, 3.0, 1.6), slate, 0.1)
            if k < 3:
                banner(s * (6.7 + k * 0.35), y + 3.0, 12.6, red, gold)
        forge.box((s * 8.6, 18, 16.0), (2.2, 30, 0.9), slate)
        forge.box((s * 14.5, 18, 9), (0.8, 44, 20), slate)
        for y in (7, 12, 17, 22, 27, 32):
            forge.box((s * 13.9, y, 9), (0.7, 1.1, 20), slate, 0.1)
            forge.box((s * 13.5, y, 7.2), (0.3, 1.3, 0.5), gold, 0.08)
        cannon(s * 5.3, 6.6, s * -1.2, kit.plain("bronze", (0.62, 0.32, 0.12), 0.35, 0.7), black)
    for y in (8.5, 15, 21.5, 28, 34):
        forge.box((0, y, 18.4), (34, 1.0, 1.6), slate, 0.1)
        forge.box((0, y - 0.52, 17.7), (34, 0.1, 0.16), gold)
    for y, z in ((8.5, 6.6), (17, 8.0), (25.5, 9.8)):
        for s in (-1, 1):
            chandelier(s * 3.7, y, z, gold, flame, 330 if lit else 0)
    if lit:
        kit.lamp((0, 27, 9), (1.0, 0.08, 0.12), 900, 1.4)
    kit.panel((0, 62, 34), (0, 0, 0), look["back"], 34000 if lit else 52000, 24)
    kit.panel((-9, -15, 12), (0, 14, 3), look["fill"], 2100 if lit else 3600, 8)
    kit.panel((12, -10, 9), (0, 18, 5), look["back"], 900, 7)
    kit.haze(look["haze"], 18, 80, 0.55 if lit else 0.36)
    return made
