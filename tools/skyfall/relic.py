import math
import random

import forge
import kit
import palette
import valdric


def view(wide, tall, scale, center, pitch=0.06):
    forge.reset(wide, tall, scale, pitch, center, 64)
    palette.sky_light(3.6, 3.0, 2.0)
    return palette.materials()


def foot(mats):
    kit.lathe([(2.3, 0), (2.3, 0.5), (2.05, 0.62), (2.05, 0.95), (1.6, 1.2), (1.5, 1.5)], (0, 0, 0), mats["marble"][1], 8)
    kit.lathe([(2.10, 0.58), (2.22, 0.70), (2.10, 0.82)], (0, 0, 0), mats["gold"], 8)


def crystal(material, center, size):
    x, y, z = center
    kit.lathe([(0.02, -1.5 * size), (0.62 * size, -0.35 * size), (0.70 * size, 0.2 * size), (0.02, 1.7 * size)], (x, y, z), material, 6)


def pylon(path):
    mats = view(440, 960, 22.0, (0.0, 7.2))
    foot(mats)
    kit.lathe([(1.45, 1.4), (1.10, 9.2)], (0, 0, 0), mats["marble"][1], 8)
    for z, r in ((3.0, 1.42), (6.2, 1.28), (8.9, 1.18)):
        kit.lathe([(r - 0.10, z - 0.22), (r + 0.10, z), (r - 0.10, z + 0.22)], (0, 0, 0), mats["gold"], 8)
    kit.shape([(a, 4.6 + b) for a, b in valdric.star(0.80)], -1.42, 0.14, mats["ember"])
    kit.lathe([(1.1, 9.2), (1.7, 9.9), (1.7, 10.2), (0.9, 10.3)], (0, 0, 0), mats["gold"], 8)
    crystal(mats["star"], (0, 0, 12.4), 1.15)
    crystal(mats["core"], (0, -0.72, 12.4), 0.46)
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        c, s = math.cos(a), math.sin(a)
        forge.tube([(1.3 * c, 1.3 * s, 10.0), (2.1 * c, 2.1 * s, 11.2), (1.9 * c, 1.9 * s, 12.8), (0.75 * c, 0.75 * s, 13.9)], [0.24, 0.20, 0.15, 0.04], mats["gold"], 12)
    forge.render(path)


def stump(path):
    mats = view(440, 330, 10.0, (0.0, 2.6))
    foot(mats)
    dice = random.Random(7)
    for k in range(9):
        a = k / 9 * math.tau
        tall = dice.uniform(1.0, 2.6)
        forge.roughen(forge.box((0.85 * math.cos(a), 0.85 * math.sin(a), 1.4 + tall / 2), (0.85, 0.85, tall), mats["marble"][1], 0.05, (dice.uniform(-0.12, 0.12), dice.uniform(-0.12, 0.12), a)), 0.16, 0.5, 3)
    for k in range(8):
        size = dice.uniform(0.35, 0.9)
        forge.roughen(forge.box((dice.uniform(-3.2, 3.2), dice.uniform(-1.6, 0.4), size / 2), (size, size, size), mats["marble"][k % 3], 0.05, (k, k * 2, k)), 0.14, 0.4, 3)
    for x, z, turn in ((-2.6, 0.45, 1.2), (2.4, 0.4, -1.1)):
        shard = forge.group([kit.lathe([(0.02, -0.9), (0.34, -0.2), (0.38, 0.1), (0.02, 0.9)], (0, 0, 0), mats["ember"], 6)], (x, -1.5, z), (0, turn, 0))
    forge.render(path)


def lance(path):
    mats = view(840, 200, 16.0, (0.0, 0.0), 0.0)
    forge.tube([(-7.2, 0, 0), (0, 0, 0), (3.6, 0, 0)], [0.20, 0.24, 0.24], mats["black"], 16)
    for x in (-6.9, -4.2, -1.4, 1.2, 3.4):
        kit.lathe([(0.24, -0.16), (0.38, 0), (0.24, 0.16)], (0, 0, 0), mats["gold"], 16).rotation_euler = (0, math.pi / 2, 0)
        forge.bpy.context.scene.objects[-1].location = (x, 0, 0)
    kit.shape([(3.5, -0.42), (4.3, -0.95), (7.7, 0.0), (4.3, 0.95), (3.5, 0.42)], -0.20, 0.36, mats["steel"])
    kit.shape([(4.1, -0.12), (7.0, 0.0), (4.1, 0.12)], -0.42, 0.10, mats["star"])
    for s in (-1, 1):
        kit.shape([(2.7, s * 0.2), (3.6, s * 0.3), (4.4, s * 1.35), (3.2, s * 1.05)], -0.12, 0.26, mats["gold"])
    kit.shape([(3.35 + a, b) for a, b in valdric.star(0.52)], -0.40, 0.14, mats["ember"])
    for k in range(3):
        def pennant(t, j, k=k):
            return (2.2 - k * 0.35 - t * (5.6 - k), -0.3 - 0.12 * k, (0.2 - 0.2 * k) + (j - 0.5) * 0.62 * (1 - 0.7 * t) + 0.42 * math.sin(t * 6 + k * 1.7) * t)

        forge.surface("pennant", pennant, 34, 6, mats["cloth"], True, False)
    forge.render(path)


def debris(path):
    mats = view(900, 300, 18.0, (0.0, 0.0), 0.05)
    dice = random.Random(12)
    column = [kit.lathe([(1.0, -1.6), (1.15, -1.3), (1.0, -1.0), (0.96, 1.3)], (0, 0, 0), mats["marble"][1], 20), kit.lathe([(1.02, -1.45), (1.24, -1.30), (1.02, -1.15)], (0, 0, 0), mats["gold"], 20)]
    forge.group(column, (-6.0, 0, 0), (0.3, 0.75, 0))
    tiles = [forge.box((k % 2 * 1.36 - 0.68, 0, k // 2 * 1.36 - 0.68), (1.32, 0.6, 1.32), mats["marble"][1] if k in (0, 3) else mats["slate"][1], 0.05) for k in range(4)]
    tiles.append(forge.roughen(forge.box((0, 0.7, 0), (2.5, 0.9, 2.5), mats["rubble"], 0.1), 0.4, 0.8, 3))
    forge.group(tiles, (0, 0, 0), (0.5, 0.45, 0.4), 1.0)
    chunk = [forge.roughen(forge.box((dice.uniform(-0.6, 0.6), dice.uniform(-0.4, 0.4), dice.uniform(-0.6, 0.6)), (1.7, 1.5, 1.5), mats["rubble"], 0.2, (k, k * 2, k)), 0.45, 0.8, 3) for k in range(4)]
    forge.group(chunk, (6.0, 0, 0))
    forge.render(path)
