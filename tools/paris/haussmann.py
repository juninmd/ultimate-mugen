import math

import numpy as np

import kit
from batch import Batch, tinted
from kit import forge

BAY = 2.5
GROUND = 4.3
STOREYS = (3.5, 3.2, 3.0)


def palette():
    return {
        "wall": forge.stone("limestone", (0.50, 0.39, 0.27), (0.80, 0.67, 0.48), scale=0.9, bump=0.12),
        "trim": forge.stone("trim", (0.66, 0.54, 0.39), (0.92, 0.80, 0.60), scale=1.4, bump=0.08),
        "slate": tinted(forge.stone("slate", (0.075, 0.09, 0.14), (0.16, 0.19, 0.27), scale=2.2, bump=0.3, rough=0.45)),
        "iron": kit.plain("iron", (0.018, 0.020, 0.028), 0.4, 0.6),
        "glass": kit.plain("glass", (0.05, 0.08, 0.13), 0.08, 0.3),
        "frame": kit.plain("frame", (0.72, 0.68, 0.60), 0.5),
        "lit": forge.glow("lit", (1.0, 0.60, 0.22), 1.7),
        "dim": forge.glow("dim", (1.0, 0.42, 0.14), 0.75),
        "brick": forge.stone("brick", (0.26, 0.10, 0.06), (0.46, 0.20, 0.12), scale=3.0, bump=0.2),
        "clay": kit.plain("clay", (0.55, 0.20, 0.09), 0.8),
        "shop": tinted(kit.plain("shop", (1.0, 1.0, 1.0), 0.35)),
    }


def window(b, m, s, z, wide, tall, glowing, rng):
    b.box(m[glowing], (s, -0.22, z + tall / 2), (wide, 0.04, tall))
    if glowing == "glass" and rng.random() < 0.5:
        for side in (-1, 1):
            b.box(m["frame"], (s + side * wide * 0.36, -0.19, z + tall / 2), (wide * 0.24, 0.02, tall))
    for offset in (-0.5, 0.0, 0.5):
        b.box(m["frame"], (s + offset * wide, -0.15, z + tall / 2), (0.075, 0.08, tall))
    for level in (0.02, 0.36, 0.68, 0.98):
        b.box(m["frame"], (s, -0.15, z + tall * level), (wide, 0.08, 0.06))
    for side in (-1, 1):
        b.box(m["trim"], (s + side * (wide / 2 + 0.11), 0.05, z + tall / 2), (0.20, 0.14, tall + 0.1))
    b.box(m["trim"], (s, 0.08, z + tall + 0.13), (wide + 0.5, 0.20, 0.20))
    b.box(m["trim"], (s, 0.14, z + tall + 0.30), (wide + 0.7, 0.34, 0.12))
    b.box(m["trim"], (s, 0.15, z + tall + 0.10), (0.26, 0.24, 0.36))


def railing(b, m, start, end, z, out, step=0.15):
    middle, long = (start + end) / 2, end - start
    b.box(m["trim"], (middle, out / 2, z - 0.10), (long, out + 0.1, 0.18))
    for level, thick in ((0.92, 0.06), (0.78, 0.025), (0.12, 0.03)):
        b.box(m["iron"], (middle, out, z + level), (long, 0.05, thick))
    for k in range(int(long / step) + 1):
        b.box(m["iron"], (start + k * step, out, z + 0.45), (0.028, 0.028, 0.9))
        if k % 2:
            b.box(m["iron"], (start + k * step, out, z + 0.46), (0.11, 0.028, 0.16))
    for side in (start, end):
        b.box(m["iron"], (side, out / 2, z + 0.92), (0.05, out, 0.05))


def storey(b, m, start, bays, z, tall, kind, rng):
    wide, opening = 1.2, tall - 0.95
    for k in range(bays + 1):
        near, far = (0 if k == 0 else BAY - wide) / 2, (0 if k == bays else BAY - wide) / 2
        if near + far:
            b.box(m["wall"], (start + k * BAY + (far - near) / 2, -0.15, z + tall / 2), (near + far, 0.3, tall))
    for k in range(bays):
        s = start + (k + 0.5) * BAY
        b.box(m["wall"], (s, -0.15, z + tall - (tall - opening - 0.1) / 2), (wide, 0.3, tall - opening - 0.1))
        glowing = rng.choice(["glass", "glass", "glass", "lit", "dim"])
        window(b, m, s, z + 0.1, wide, opening, glowing, rng)
        if kind == "small":
            railing(b, m, s - 0.8, s + 0.8, z + 0.12, 0.34)
    b.box(m["trim"], (start + bays * BAY / 2, 0.06, z + tall - 0.08), (bays * BAY, 0.2, 0.16))
    if kind == "long":
        railing(b, m, start + 0.1, start + bays * BAY - 0.1, z + 0.12, 0.78)
        for k in range(bays * 2 + 1):
            b.box(m["trim"], (start + k * BAY / 2, 0.3, z - 0.22), (0.18, 0.55, 0.32))


def roof(b, m, start, bays, z, rng):
    long, tall, lean = bays * BAY, 3.5, 1.35
    for k in range(int(long * 3)):
        b.box(m["trim"], (start + (k + 0.5) / 3, 0.28, z + 0.12), (0.16, 0.42, 0.2))
    b.box(m["trim"], (start + long / 2, 0.24, z + 0.32), (long, 0.8, 0.22))
    rows, columns = 12, int(long / 0.4)
    for i in range(rows):
        for j in range(columns):
            low, high = i / rows, (i + 1.15) / rows
            a, c = start + j * long / columns, start + (j + 0.96) * long / columns
            quad = [(a, 0.04 - lean * low, z + 0.4 + tall * low), (c, 0.04 - lean * low, z + 0.4 + tall * low),
                    (c, -lean * high, z + 0.4 + tall * high), (a, -lean * high, z + 0.4 + tall * high)]
            b.add(m["slate"], quad, [(0, 1, 2, 3)], rng.uniform(0.7, 1.35))
    b.box(m["slate"], (start + long / 2, -lean - 2.4, z + tall + 0.45), (long, 5.0, 0.3), 0.9)
    for k in range(bays):
        s = start + (k + 0.5) * BAY
        b.box(m["trim"], (s, -0.75, z + 1.55), (1.35, 1.3, 2.1))
        b.box(m[rng.choice(["glass", "lit", "glass"])], (s, -0.08, z + 1.5), (0.86, 0.06, 1.6))
        for offset in (-0.43, 0, 0.43):
            b.box(m["frame"], (s + offset, -0.04, z + 1.5), (0.07, 0.07, 1.6))
        b.box(m["frame"], (s, -0.04, z + 1.6), (0.86, 0.07, 0.06))
        b.box(m["slate"], (s, -0.6, z + 2.68), (1.7, 1.75, 0.14), 1.3)
        b.box(m["trim"], (s, -0.35, z + 2.86), (1.0, 1.2, 0.24))
    for side in (0.3, long - 0.3):
        b.box(m["brick"], (start + side, -2.6, z + 4.2), (0.7, 2.8, 2.6))
        b.box(m["trim"], (start + side, -2.6, z + 5.5), (0.85, 3.0, 0.16))
        for k in range(5):
            b.box(m["clay"], (start + side, -3.6 + k * 0.5, z + 5.9), (0.26, 0.26, rng.uniform(0.5, 0.95)))


def shopfront(b, m, start, bays, colour, rng):
    wood = kit.plain(f"wood{start}", colour, 0.35)
    long = bays * BAY
    b.box(wood, (start + long / 2, 0.12, GROUND - 0.55), (long, 0.4, 0.75))
    b.box(m["trim"], (start + long / 2, 0.24, GROUND - 0.1), (long, 0.62, 0.2))
    for k in range(bays + 1):
        b.box(wood, (start + min(max(k * BAY, 0.14), long - 0.14), 0.1, 1.9), (0.3, 0.36, 3.8))
    for k in range(bays):
        s = start + (k + 0.5) * BAY
        b.box(m["lit" if rng.random() < 0.8 else "dim"], (s, -0.25, 2.05), (2.2, 0.04, 2.7))
        b.box(wood, (s, 0.0, 0.38), (2.25, 0.26, 0.76))
        for offset in (-0.72, 0.0, 0.72):
            b.box(wood, (s + offset, -0.05, 2.1), (0.07, 0.12, 2.8))
        b.box(wood, (s, -0.05, 2.75), (2.2, 0.12, 0.08))
        for item in range(9):
            b.box(m["shop"], (s + rng.uniform(-1.0, 1.0), -0.2, 0.86 + rng.uniform(0.05, 0.35)), (0.12, 0.05, rng.uniform(0.2, 0.7)), rng.uniform(0.03, 0.25))


def awning(b, start, end, colour, name):
    stripes = (kit.plain(f"{name}a", colour, 0.8), kit.plain(f"{name}b", (0.86, 0.76, 0.60), 0.8))
    step, count = 0.36, int((end - start) / 0.36)
    for k in range(count):
        a, c = start + k * step, start + (k + 1) * step
        cloth = stripes[k % 2]
        b.add(cloth, [(a, 0.3, 3.35), (c, 0.3, 3.35), (c, 2.3, 2.62), (a, 2.3, 2.62)], [(0, 1, 2, 3)])
        hem = [(a, 2.3, 2.62), (c, 2.3, 2.62), (c, 2.3, 2.38), ((a + c) / 2, 2.3, 2.28), (a, 2.3, 2.38)]
        b.add(cloth, hem, [(0, 1, 2, 3, 4)])


def building(m, origin, heading, side, bays, shop, cover, seed):
    rng = np.random.default_rng(seed)
    along = np.array([math.sin(heading), math.cos(heading)])
    outward = np.array([along[1], -along[0]]) * side

    def place(points):
        ground = np.asarray(origin) + points[:, :1] * along + points[:, 1:2] * outward
        return np.concatenate([ground, points[:, 2:]], 1)

    b = Batch(place)
    long, z = bays * BAY, GROUND
    b.box(m["wall"], (long / 2, -4.3, 9.0), (long, 8.0, 14.0))
    shopfront(b, m, 0, bays, shop, rng)
    for tall, kind in zip(STOREYS, ("long", "small", "small")):
        storey(b, m, 0, bays, z, tall, kind, rng)
        z += tall
    roof(b, m, 0, bays, z, rng)
    if cover:
        awning(b, 0.3, long - 0.3, cover, f"cloth{seed}")
    return b.build("building"), place
