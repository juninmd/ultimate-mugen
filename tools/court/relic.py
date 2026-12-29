import math
import random

import forge
import kit
import palette


def view(wide, tall, scale, center, pitch):
    forge.reset(wide, tall, scale, pitch, center, 64)
    palette.hall_light(3.0, 2.8, 2.4)
    return palette.materials()


def wheel(mats, radius, z, candles, lit=True):
    parts = []
    hoop = kit.ring((0, 0, 0), radius, 0.34, 0.22, mats["iron"], sides=56)
    hoop.location, hoop.rotation_euler = (0, 0, z), (math.pi / 2, 0, 0)
    trim = kit.ring((0, 0, 0), radius + 0.30, 0.10, 0.10, mats["gold"], sides=56)
    trim.location, trim.rotation_euler = (0, 0, z), (math.pi / 2, 0, 0)
    parts += [hoop, trim]
    for k in range(candles):
        a = (k + 0.5) / candles * math.tau
        x, y = (radius + 0.15) * math.cos(a), (radius + 0.15) * math.sin(a)
        parts.append(kit.lathe([(0.10, 0.1), (0.36, 0.36), (0.36, 0.46), (0.16, 0.46)], (x, y, z), mats["gold"], 12))
        parts.append(kit.lathe([(0.17, 0.4), (0.17, 1.15), (0.02, 1.2)], (x, y, z), mats["wax"], 10))
        if lit:
            parts.append(kit.lathe([(0.02, 1.2), (0.19, 1.5), (0.13, 1.85), (0.02, 2.5)], (x, y, z), mats["flame"], 10))
    return parts


def frame(mats, lies=False):
    parts = []
    for k in range(4):
        a = k * math.pi / 4
        c, s = math.cos(a), math.sin(a)
        parts.append(forge.tube([(-5.0 * c, -5.0 * s, 0), (5.0 * c, 5.0 * s, 0)], [0.15, 0.15], mats["iron"], 8))
    for k in range(8):
        a = k * math.pi / 4 + 0.2
        c, s = math.cos(a), math.sin(a)
        parts.append(kit.lathe([(0.02, -1.5), (0.20, -0.5), (0.06, -0.1)], (5.2 * c, 5.2 * s, 0), mats["edge"], 8))
    spindle = kit.lathe([(0.02, -2.6), (0.55, -1.3), (0.30, -0.6), (0.95, 0.0), (0.45, 0.8), (0.40, 3.2), (0.75, 3.7), (0.2, 4.4)], (0, 0, 0), mats["gold"], 16)
    if lies:
        spindle.location, spindle.rotation_euler = (-2.2, -1.9, 1.0), (0.0, 1.35, 0.2)
        return parts
    return [*parts, spindle]


def chandelier(path):
    mats = view(1000, 640, 15.0, (0.0, 1.6), -0.20)
    wheel(mats, 5.0, 0.0, 12)
    wheel(mats, 2.7, 2.3, 7)
    frame(mats)
    for k in range(6):
        a = k * math.tau / 6 + 0.3
        forge.tube([(5.1 * math.cos(a), 5.1 * math.sin(a), 0.1), (0, 0, 6.0)], [0.07, 0.07], mats["edge"], 6)
    kit.ring((0, 0, 6.1), 0.32, 0.14, 0.12, mats["iron"], sides=24)
    kit.lamp((0, 0, 1.2), (1.0, 0.56, 0.20), 260, 0.8)
    forge.render(path)


def wreck(path):
    mats = view(1000, 420, 15.0, (0.0, 1.9), 0.14)
    dice = random.Random(9)
    forge.group(wheel(mats, 5.0, 0.0, 12, False) + frame(mats, True), (0.0, 0, 1.6), (0.10, -0.13, 0.3))
    forge.group(wheel(mats, 2.7, 0.0, 7, False), (0.9, -0.4, 2.3), (-0.16, 0.24, 0.0))
    for k in range(12):
        size = dice.uniform(0.25, 0.6)
        forge.roughen(forge.box((dice.uniform(-6.0, 6.0), dice.uniform(-2.0, -0.6), size / 2), (size * 1.5, size, size), mats["ashlar"][k % 3], 0.05, (k, k * 2, k)), 0.12, 0.4, 3)
    for side in (-1, 1):
        links = [(side * (1.0 + 0.42 * k), -1.4 - 0.2 * math.sin(k * 1.3), 0.22 + (0.9 if k < 2 else 0.0)) for k in range(11)]
        forge.tube(links, [0.11] * 11, mats["edge"], 8)
    forge.render(path)


def winch(path):
    mats = view(480, 640, 11.0, (0.0, 3.6), 0.10)
    forge.box((0, 0, 0.3), (5.0, 3.2, 0.6), mats["ashlar"][1], 0.10)
    for y in (-0.9, 0.9):
        for s in (-1, 1):
            forge.box((s * 0.85, y, 2.2), (0.36, 0.34, 4.2), mats["iron"], 0.06, (0, -s * 0.30, 0))
        forge.box((0, y, 4.1), (0.9, 0.42, 0.8), mats["iron"], 0.08)
    forge.tube([(0, -1.4, 3.6), (0, 1.4, 3.6)], [0.22, 0.22], mats["edge"], 12)
    drum = kit.lathe([(1.25, -0.62), (1.25, -0.48), (0.86, -0.48), (0.86, 0.48), (1.25, 0.48), (1.25, 0.62)], (0, 0, 0), mats["wood"], 24)
    drum.location, drum.rotation_euler = (0, 0, 3.6), (math.pi / 2, 0, 0)
    for k in range(7):
        coil = kit.ring((0, 0, 0), 0.86, 0.15, 0.07, mats["rope"], sides=28)
        coil.location = (0, -0.42 + 0.14 * k, 3.6)
    kit.ring((0, -1.15, 3.6), 1.55, 0.20, 0.10, mats["gold"], sides=36)
    for k in range(4):
        a = k * math.pi / 4 + 0.2
        forge.tube([(-2.1 * math.cos(a), -1.15, 3.6 - 2.1 * math.sin(a)), (2.1 * math.cos(a), -1.15, 3.6 + 2.1 * math.sin(a))], [0.10, 0.10], mats["iron"], 8)
    forge.tube([(0.86, 0, 3.8), (0.90, 0, 8.8)], [0.13, 0.13], mats["rope"], 10)
    forge.render(path)
