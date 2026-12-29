import math

import forge
import kit
import palette
import skies
import valdric

EYE = dict(at=(0, 0, 2.2), look=(0, 60, 2.2), lens=36, shift=0.170)
ROWS = (21, 28, 35, 42, 49, 56)
SIDE = 11.5
TALL = 25.0
STEPS = 24
FOOT, HEAD = 40.0, 57.0
RISE = 0.50


def rib(y, mats):
    kit.ring((0, y, TALL - 5.5), SIDE - 0.9, 1.5, 0.8, mats["ashlar"][1], 0.0, 0.5, 40)
    kit.ring((0, y - 0.85, TALL - 5.5), SIDE - 1.0, 0.22, 0.08, mats["gold"], 0.0, 0.5, 40)


def aisle(mats):
    seam = mats["black"]
    forge.box((0, 32, -0.34), (46, 76, 0.6), seam)
    for i in range(-8, 8):
        for j in range(26):
            tone = mats["ashlar"][1] if (i + j) % 2 else mats["slate"][1]
            forge.box((i * 2.0 + 1.0, 3 + j * 2.0, -0.1), (1.96, 1.96, 0.2), tone)
    forge.box((0, FOOT / 2, 0.03), (4.2, FOOT, 0.05), mats["cloth"])
    for s in (-1, 1):
        forge.box((s * 1.95, FOOT / 2, 0.06), (0.18, FOOT, 0.03), mats["gold"])
        for k, y in enumerate(ROWS):
            valdric.column(s * SIDE, y, TALL - 4, mats["ashlar"][1], mats["gold"])
            forge.box((s * (SIDE + 5), y, TALL / 2), (3.0, 1.2, TALL + 14), mats["slate"][0], 0.1)
            if k < 5:
                valdric.banner(s * (SIDE - 1.6), y + 3.4, 17.5, mats["cloth"], mats["gold"], 8.6, 2.9)
                brazier(s * 6.9, y + 2.0, mats, 260)
        forge.box((s * (SIDE + 7), 34, TALL / 2), (0.8, 60, TALL + 14), mats["ashlar"][0])
        forge.box((s * SIDE, 38, TALL - 3.2), (2.4, 44, 1.6), mats["ashlar"][1])
        for y in range(16, 60, 7):
            slit(s * (SIDE + 6.4), y + 2.0, mats)


def slit(x, y, mats):
    glass = forge.glow("glass", (0.36, 0.46, 1.0), 1.0)
    forge.box((x, y, 9.5), (0.2, 1.7, 11.0), glass)
    forge.box((x * 0.995, y, 9.5), (0.3, 0.16, 11.0), mats["black"])


def brazier(x, y, mats, power):
    kit.lathe([(0.75, 0), (0.75, 0.2), (0.16, 0.5), (0.13, 2.5), (0.5, 2.8), (0.92, 3.4), (0.92, 3.55), (0.1, 3.5)], (x, y, 0), mats["iron"], 14)
    for k in range(3):
        kit.lathe([(0.02, 0), (0.42 - 0.1 * k, 0.35), (0.30 - 0.08 * k, 0.9), (0.02, 1.7 - 0.3 * k)], (x + (k - 1) * 0.34, y, 3.4), mats["flame"], 10)
    kit.lamp((x, y - 0.4, 4.6), (1.0, 0.50, 0.20), power, 0.5)


def stairs(mats):
    tread = (HEAD - FOOT) / STEPS
    for k in range(STEPS):
        y, z = FOOT + k * tread, k * RISE
        wide = 15.0 - 0.16 * k
        forge.box((0, y + 6, z + RISE / 2 - 2), (wide, 12, RISE + 4), mats["ashlar"][1 + k % 2], 0.03)
        forge.box((0, y - 0.03, z + RISE / 2), (4.2, 0.06, RISE + 0.02), mats["cloth"])
        forge.box((0, y + tread / 2, z + RISE + 0.02), (4.2, tread, 0.04), mats["cloth"])
        forge.box((0, y - 0.05, z + RISE - 0.07), (wide, 0.05, 0.09), mats["gold"])
    for s in (-1, 1):
        for k in (0, 8, 16, 23):
            y, z = FOOT + k * tread, k * RISE
            x = s * (8.6 - 0.08 * k)
            forge.box((x, y + 0.6, z / 2), (1.9, 1.9, z + 2.6), mats["slate"][1], 0.08)
            forge.box((x, y + 0.6, z + 1.35), (2.2, 2.2, 0.24), mats["gold"], 0.05)
            kit.lathe([(0.3, 0), (0.7, 0.45), (0.75, 0.6), (0.1, 0.6)], (x, y + 0.6, z + 1.4), mats["iron"], 12)
            kit.lathe([(0.02, 0), (0.45, 0.4), (0.3, 1.0), (0.02, 1.9)], (x, y + 0.6, z + 1.8), mats["flame"], 10)
            kit.lamp((x, y - 0.6, z + 3.2), (1.0, 0.50, 0.20), 210, 0.5)


def seat(mats):
    y, z = HEAD + 4.4, STEPS * RISE
    forge.box((0, y + 2, z - 4), (15.5, 11, 8), mats["ashlar"][1], 0.08)
    forge.box((0, y + 0.1, z + 0.55), (3.5, 2.2, 1.1), mats["black"], 0.08)
    forge.box((0, y - 0.05, z + 1.18), (2.6, 2.0, 0.18), mats["cloth"], 0.06)
    kit.shape([(-1.7, z), (1.7, z), (1.95, z + 5.0), (1.2, z + 5.9), (0, z + 7.4), (-1.2, z + 5.9), (-1.95, z + 5.0)], y + 0.95, 0.5, mats["gold"])
    kit.shape([(-1.35, z + 1.2), (1.35, z + 1.2), (1.5, z + 4.7), (0, z + 6.4), (-1.5, z + 4.7)], y + 0.86, 0.1, mats["cloth"])
    for s in (-1, 1):
        forge.box((s * 1.62, y - 0.1, z + 1.7), (0.42, 2.1, 0.42), mats["gold"], 0.06)
        for k in range(4):
            lean = s * (0.20 + 0.23 * k)
            long = 7.0 - 0.9 * k
            foot = (s * (1.7 + 0.25 * k), y + 1.3, z + 3.6 - 0.5 * k)
            tip = (foot[0] + long * math.sin(lean), y + 1.3, foot[2] + long * math.cos(lean))
            forge.tube([foot, tip], [0.17, 0.02], mats["edge"], 8)
            forge.tube([(foot[0], y + 1.2, foot[2]), (foot[0], y + 1.2, foot[2] - 1.0)], [0.14, 0.14], mats["gold"], 8)
    middle = z + 11.4
    kit.ring((0, y + 2.2, middle), 2.75, 0.30, 0.18, mats["gold"])
    kit.shape([(a, middle + b) for a, b in valdric.star(2.6)], y + 2.0, 0.3, mats["blood"])
    kit.lamp((0, y - 4.0, z + 7.0), (1.0, 0.60, 0.34), 950, 1.2)
    kit.lamp((0, y + 0.6, middle), (1.0, 0.10, 0.12), 520, 1.0)


def paint(path):
    kit.scene((1280, 720), EYE, (0.050, 0.046, 0.105), 0.55, 48)
    mats = palette.materials()
    kit.backdrop(valdric.skyline(skies.night(), 1.0), 130, 300, -34, 0.85)
    aisle(mats)
    stairs(mats)
    seat(mats)
    for y in ROWS:
        rib(y, mats)
    valdric.window(0, 68, 14.0, 18.0, mats["slate"][1], mats["gold"])
    for s in (-1, 1):
        valdric.window(s * 13.0, 68, 8.0, 15.0, mats["slate"][1], mats["gold"])
        forge.box((s * 8.2, 68.3, 20), (2.4, 1.2, 48), mats["ashlar"][0])
        forge.box((s * 20.0, 68.3, 20), (6.0, 1.2, 48), mats["ashlar"][0])
    forge.box((0, 68, 1.4), (50, 1.6, 6), mats["ashlar"][0])
    kit.panel((0, 100, 40), (0, 20, 0), (0.46, 0.52, 1.0), 26000, 24)
    kit.panel((-8, -10, 14), (0, 40, 8), (1.0, 0.70, 0.46), 1500, 8)
    kit.haze((0.085, 0.050, 0.140), 22, 95, 0.55)
    forge.render(path)
