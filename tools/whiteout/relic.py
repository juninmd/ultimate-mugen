import math
import random

import court
import forge
import kit
import palette


def view(wide, tall, scale, center, pitch=0.06):
    forge.reset(wide, tall, scale, pitch, center, 64)
    palette.polar_light(3.2, 2.6, 1.6)
    return palette.materials()


def bowl(mats, lit):
    for k in range(3):
        a = -math.pi / 2 + k * math.tau / 3
        c, s = math.cos(a), math.sin(a)
        forge.tube([(2.2 * c, 2.2 * s, 0), (1.5 * c, 1.5 * s, 1.4), (0.7 * c, 0.7 * s, 2.6), (1.4 * c, 1.4 * s, 3.8)], [0.26, 0.22, 0.20, 0.26], mats["iron"], 12)
        kit.lathe([(0.02, 0), (0.42, 0.1), (0.30, 0.42), (0.02, 0.5)], (2.2 * c, 2.2 * s, 0), mats["silver"], 10)
    kit.ring((0, 0, 2.5), 0.62, 0.20, 0.16, mats["silver"], sides=30)
    kit.lathe([(0.3, 3.2), (1.7, 3.6), (2.5, 4.5), (2.75, 5.3), (2.55, 5.3), (2.2, 4.7), (0.2, 4.4)], (0, 0, 0), mats["iron"], 24)
    kit.lathe([(2.66, 5.05), (2.92, 5.20), (2.66, 5.38)], (0, 0, 0), mats["silver"], 24)
    dice = random.Random(3)
    for k in range(12):
        a = k / 12 * math.tau
        long = dice.uniform(1.0, 1.7)
        log = forge.tube([(0, 0, -long), (0, 0, long)], [0.26, 0.22], mats["wood"], 8)
        log.location, log.rotation_euler = (0.9 * math.cos(a), 0.9 * math.sin(a), 5.35 + 0.14 * (k % 3)), (dice.uniform(1.0, 1.7), 0, a)
    if lit:
        for k in range(22):
            a, r = dice.random() * math.tau, dice.random() ** 0.5 * 1.9
            forge.roughen(forge.box((r * math.cos(a), r * math.sin(a), 5.35 + 0.35 * (1 - r / 2)), (0.5, 0.5, 0.36), mats["coal"], 0.08, (k, k * 2, k)), 0.12, 0.3, 2)


def brazier(path):
    mats = view(440, 520, 9.0, (0.0, 3.6))
    bowl(mats, True)
    forge.render(path)


def brazier_iced(path):
    mats = view(440, 520, 9.0, (0.0, 3.6))
    bowl(mats, False)
    dice = random.Random(9)
    for k in range(9):
        a = k / 9 * math.tau
        court.spire(mats["ice"][k % 3], 1.3 * math.cos(a), 1.0 * math.sin(a), 4.9, dice.uniform(1.4, 2.9), 0.52, 0.42 * math.cos(a), dice.random())
    for k in range(12):
        a = -k / 11 * math.pi
        court.spire(mats["ice"][k % 3], 2.72 * math.cos(a), 2.5 * math.sin(a), 5.1, -dice.uniform(0.8, 2.6), 0.24, 0, dice.random())
    court.bank(mats, 0, -1.2, 6.2, 0.9, 5)
    forge.render(path)


def icicle(path):
    mats = view(280, 760, 13.0, (0.0, 0.0), 0.0)
    kit.lathe([(0.02, -6.0), (0.55, -3.4), (1.15, 1.2), (1.45, 3.6), (0.9, 4.6), (0.02, 4.9)], (0, 0, 0), mats["ice"][2], 7)
    kit.lathe([(0.02, -5.2), (0.30, -2.6), (0.55, 2.2), (0.02, 3.6)], (0, -1.2, 0), mats["frost"], 5)
    dice = random.Random(2)
    for k in range(8):
        a = k / 8 * math.tau
        court.spire(mats["ice"][k % 3], 1.0 * math.cos(a), 0.8 * math.sin(a), 3.4, dice.uniform(1.0, 2.4), 0.42, 0.5 * math.cos(a), dice.random())
    forge.render(path)

