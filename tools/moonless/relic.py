import math
import random

import forge
import kit
import palette


def view(wide, tall, scale, center):
    forge.reset(wide, tall, scale, 0.05, center, 64)
    palette.black_moon(3.4, 2.4, 1.6)
    return palette.materials()


def stand(mats, metal):
    for s in (-1, 1):
        forge.tube([(s * 2.3, 0, 0.1), (s * 1.7, 0, 1.3), (s * 2.0, 0, 2.7), (s * 2.7, 0, 3.7)], [0.34, 0.26, 0.24, 0.16], mats["lacquer"], 12)
        kit.lathe([(0.02, 0), (0.42, 0.1), (0.36, 0.5), (0.02, 0.6)], (s * 2.3, 0, -0.1), mats[metal], 12)
        kit.lathe([(0.02, 0), (0.24, 0.12), (0.02, 0.5)], (s * 2.7, 0, 3.7), mats[metal], 10)
    forge.box((0, 0, 0.35), (5.6, 1.5, 0.5), mats["dark"], 0.10)
    forge.box((0, 0, 1.45), (3.4, 0.5, 0.42), mats["lacquer"], 0.06)
    kit.shape([(-1.0, 1.6), (-0.5, 2.5), (0, 2.1), (0.5, 2.5), (1.0, 1.6)], -0.2, 0.3, mats[metal])
    center = (0, 0, 5.7)
    kit.ring(center, 3.0, 0.46, 0.44, mats[metal], sides=64)
    kit.ring((0, -0.12, 5.7), 2.52, 0.16, 0.44, mats["dark"], sides=64)
    for k in range(16):
        a = k / 16 * math.tau
        kit.lathe([(0.02, 0), (0.20, 0.06), (0.02, 0.3)], (3.0 * math.cos(a), -0.42, 5.7 + 3.0 * math.sin(a) - 0.12), mats[metal], 8)
    for k in range(5):
        a = math.pi / 2 + (k - 2) * 0.30
        r = 3.35
        tip = r + (1.25 if k == 2 else 0.8)
        kit.shape([(r * math.cos(a - 0.09), 5.7 + r * math.sin(a - 0.09)), (tip * math.cos(a), 5.7 + tip * math.sin(a)), (r * math.cos(a + 0.09), 5.7 + r * math.sin(a + 0.09))], 0.0, 0.2, mats[metal])


def disc(mats, tone):
    kit.shape([(2.45 * math.cos(k / 48 * math.tau), 5.7 + 2.45 * math.sin(k / 48 * math.tau)) for k in range(48)], -0.06, 0.12, mats[tone])


def mirror(path):
    mats = view(440, 580, 11.4, (0.0, 4.8))
    stand(mats, "bronze")
    disc(mats, "face")
    crescent = [(2.0 * math.cos(a), 5.7 + 2.0 * math.sin(a)) for a in (math.radians(100 + k * 10) for k in range(17))]
    inner = [(1.62 * math.cos(a) + 0.32, 5.7 + 1.62 * math.sin(a)) for a in (math.radians(260 - k * 10) for k in range(17))]
    kit.shape(crescent + inner, -0.22, 0.05, mats["paper"])
    forge.render(path)


def mirror_dull(path):
    mats = view(440, 580, 11.4, (0.0, 4.8))
    stand(mats, "rust")
    disc(mats, "tile")
    dice = random.Random(5)
    for k in range(9):
        a, r, x, z = k / 9 * math.tau + dice.uniform(-0.2, 0.2), 0.0, 0.5, 6.1
        line = [(x, -0.2, z)]
        while r < 2.3:
            r += 0.5
            a += dice.uniform(-0.25, 0.25)
            px, pz = x + math.cos(a) * r, z + math.sin(a) * r
            if math.hypot(px, pz - 5.7) > 2.35:
                break
            line.append((px, -0.2, pz))
        if len(line) > 1:
            forge.tube(line, [0.05] * len(line), mats["dark"], 5)
    forge.render(path)
