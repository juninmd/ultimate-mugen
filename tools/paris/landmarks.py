import math

import numpy as np

import kit
from batch import Batch, tinted
from kit import forge

TOWER, GROWN = (84, 680), 0.60
LEVELS = ((0, 62.5), (20, 51), (40, 41), (57, 33.5), (80, 25), (100, 19.5), (115, 16.5), (150, 11.2), (190, 7.6), (230, 5.4), (276, 3.6), (300, 2.4))


def spread(z):
    return float(np.interp(z, [a for a, _ in LEVELS], [b for _, b in LEVELS]))


def beam(b, material, start, end, thick):
    start, end = np.asarray(start, float), np.asarray(end, float)
    along = end - start
    side = np.cross(along, (0, 1, 0))
    side = side / max(np.linalg.norm(side), 1e-6) * thick / 2
    deep = np.array([0, thick / 2, 0])
    ring = [side + deep, side - deep, -side - deep, -side + deep]
    verts = [start + r for r in ring] + [end + r for r in ring]
    b.add(material, verts, [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)])


def tower():
    iron = kit.plain("tower", (0.105, 0.050, 0.045), 0.6)
    b = Batch(lambda p: p * GROWN + np.array([*TOWER, 6.0]))
    marks = [0, 9, 18, 27, 36, 45, 57, 66, 75, 84, 93, 103, 115] + list(range(126, 277, 10)) + [276]
    for low, high in zip(marks, marks[1:]):
        split = high <= 115
        for turn in range(4):
            c, s = [(1, 0), (0, 1), (-1, 0), (0, -1)][turn]
            for flip in (-1, 1):
                def leg(z, inner):
                    outer = spread(z)
                    girth = 13.5 - 6.0 * z / 115 if split else outer * 2
                    a, d = (outer - (girth if inner else 0)) * flip, outer
                    return (a * c - d * s, a * s + d * c, z)
                edges = [(leg(low, 0), leg(high, 0)), (leg(low, 1), leg(high, 1))]
                for start, end in edges:
                    beam(b, iron, start, end, 3.6 if split else 3.0)
                beam(b, iron, leg(low, 0), leg(high, 1), 1.6)
                beam(b, iron, leg(low, 1), leg(high, 0), 1.6)
                beam(b, iron, leg(high, 0), leg(high, 1), 1.2)
    for z, over, tall in ((57, 4.5, 5.5), (115, 3.0, 4.5), (276, 2.6, 5.0)):
        half = spread(z) + over
        b.box(iron, (0, 0, z), (half * 2, half * 2, tall * 0.55))
        b.box(iron, (0, 0, z + tall * 0.7), (half * 1.86, half * 1.86, tall * 0.5))
        for k in range(int(half)):
            b.box(iron, (-half + 2 * k + 1, -half, z - tall * 0.6), (0.7, 0.7, tall * 0.8))
    for face in (-1, 1):
        radius = 37.0
        for k in range(24):
            a, c = math.pi * k / 24, math.pi * (k + 1) / 24
            low = (radius * math.cos(a), face * spread(20), 14 + radius * 0.98 * math.sin(a))
            high = (radius * math.cos(c), face * spread(20), 14 + radius * 0.98 * math.sin(c))
            beam(b, iron, low, high, 3.0)
            beam(b, iron, low, (low[0] * 1.1, low[1], low[2] + 5), 0.9)
    b.box(iron, (0, 0, 288), (7.5, 7.5, 14))
    b.box(iron, (0, 0, 299), (4.6, 4.6, 8))
    b.box(iron, (0, 0, 316), (1.4, 1.4, 30))
    return b.build("tower")


def bridge(y=112, water=-1.5, top=6.2, deep=12, half=77):
    stone = forge.stone("bridge", (0.42, 0.31, 0.24), (0.72, 0.57, 0.42), scale=0.5, bump=0.25)
    pale = forge.stone("bridge_trim", (0.62, 0.49, 0.36), (0.88, 0.73, 0.53), scale=0.8, bump=0.1)
    span, pier, outline = 22.0, 4.0, [(-half, top), (half, top), (half, water - 1)]
    x = half
    while x > -half + 1:
        left = x - span
        outline.append((x - pier / 2, water - 1))
        outline += [((x + left) / 2 + (span - pier) / 2 * math.cos(a), water + 1.2 + 5.0 * math.sin(a)) for a in np.linspace(0, math.pi, 16)]
        outline.append((left + pier / 2, water - 1))
        x = left
    outline.append((-half - 1, water - 1))
    kit.shape(outline, y, deep, stone)
    b = Batch()
    b.box(pale, (0, y - 0.3, top + 0.1), (half * 2, 1.2, 0.5))
    b.box(pale, (0, y - 0.1, top + 1.25), (half * 2, 0.5, 0.25))
    for k in range(int(half * 2 / 0.9)):
        b.box(pale, (-half + k * 0.9, y - 0.1, top + 0.7), (0.32, 0.3, 0.9))
    x = half
    while x > -half:
        b.box(pale, (x, y - 1.0, water + 2.6), (pier * 0.7, 2.6, 5.2))
        b.box(pale, (x, y - 0.4, top + 1.2), (2.2, 1.4, 2.4))
        kit.lathe([(0.7, 0.0), (0.45, 1.2), (0.7, 1.9), (0.25, 2.6), (0.0, 3.0)], (x, y - 0.4, top + 2.4), pale, 8)
        x -= span
    b.build("bridge")
    glow = forge.glow("bridge_lamp", (1.0, 0.66, 0.26), 9.0)
    lamps = Batch()
    for k in range(-7, 7):
        lamps.box(glow, (k * 11 + 5.5, y, top + 4.9), (0.55, 0.55, 0.7))
        lamps.box(stone, (k * 11 + 5.5, y, top + 2.9), (0.2, 0.2, 3.4))
    lamps.build("bridge_lamps")


def skyline(seed=3):
    rng = np.random.default_rng(seed)
    wall = tinted(kit.plain("far_wall", (0.62, 0.45, 0.36), 0.9))
    slate = tinted(kit.plain("far_roof", (0.17, 0.17, 0.27), 0.7))
    lit = forge.glow("far_lit", (1.0, 0.62, 0.25), 2.2)
    dark = kit.plain("far_dark", (0.12, 0.10, 0.17), 0.5)
    b = Batch()
    for y, low, high in ((430, 20, 27), (330, 15, 22), (262, 13, 18)):
        x = -330.0
        while x < 330:
            wide, tall = rng.uniform(14, 26), rng.uniform(low, high)
            shade = rng.uniform(0.75, 1.2)
            b.box(wall, (x + wide / 2, y, 4 + tall / 2), (wide, 12, tall), shade)
            base = 4 + tall
            quad = [(x, y - 6, base), (x + wide, y - 6, base), (x + wide - 1.5, y - 3, base + 5), (x + 1.5, y - 3, base + 5)]
            b.add(slate, quad, [(0, 1, 2, 3)], shade)
            for k in range(int(wide // 7)):
                b.box(wall, (x + 3 + k * 7, y - 3, base + 6), (1.6, 3, 4), 0.8)
            for row in range(int(tall // 3.6)):
                for k in range(int(wide // 2.8)):
                    b.box(lit if rng.random() < 0.16 else dark, (x + 1.8 + k * 2.8, y - 6.1, 6.5 + row * 3.6), (1.1, 0.2, 2.0))
            x += wide + rng.uniform(0, 2)
    b.build("skyline")
    gold, pale = kit.plain("dome", (0.85, 0.50, 0.14), 0.28, 0.8), kit.plain("dome_wall", (0.66, 0.50, 0.40), 0.8)
    at = (-62, 455, 24)
    kit.lathe([(13, 0), (13, 16), (14, 16), (14, 18), (12, 18)], at, pale, 24)
    kit.lathe([(12, 18), (11.6, 23), (10, 28), (7, 32.5), (3, 35), (2.6, 40), (1.0, 42), (0.3, 52)], at, gold, 24)


def far_trees(leaf, seed=8):
    rng = np.random.default_rng(seed)
    b = Batch()
    for y, count, size in ((225, 90, 7.5), (170, 80, 5.0), (135, 70, 3.6)):
        for k in range(count):
            x = -y * 0.95 + (k + rng.uniform(-0.4, 0.4)) * y * 1.9 / count
            middle = np.array([x, y, 5.5 + size * 0.35])
            for _ in range(130):
                way = rng.normal(size=3)
                way /= np.linalg.norm(way)
                at = middle + way * size * np.array([0.62, 0.6, 0.85]) * rng.uniform(0.72, 1.05)
                flat = rng.normal(size=(2, 3)) * size * 0.075
                b.add(leaf, [at - flat[0], at - flat[1], at + flat[0], at + flat[1]], [(0, 1, 2, 3)], 0.45 + 0.75 * (way[2] + 1) / 2 + rng.uniform(-0.12, 0.12))
    b.build("far_trees")
