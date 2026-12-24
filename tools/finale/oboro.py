import math

import bpy
import numpy as np

import kit
import skies
from kit import TAU, forge

EYES = {
    "fight": kit.FIGHT,
    "gate": dict(at=(-9.5, -13, 7.6), look=(2.0, 30, 5.6), lens=23, sky=(-34, 46, 25, 400)),
    "throne": dict(at=(3.4, 16.5, 1.15), look=(-0.7, 36, 8.6), lens=27, sky=(-8, 46, 25, 400)),
}
MOODS = {
    "moon": dict(sky=skies.scarlet, haze=(0.20, 0.035, 0.075), back=(1.0, 0.24, 0.16), fill=(0.42, 0.40, 0.95), fire=(1.0, 0.36, 0.10), vein=None),
    "sun": dict(sky=skies.corona, haze=(0.34, 0.10, 0.035), back=(1.0, 0.55, 0.20), fill=(0.60, 0.28, 0.75), fire=(1.0, 0.50, 0.12), vein=(1.0, 0.36, 0.05)),
    "void": dict(sky=skies.cosmos, haze=(0.02, 0.09, 0.20), back=(0.30, 0.85, 1.0), fill=(0.95, 0.22, 0.60), fire=(0.2, 0.9, 1.0), vein=(0.10, 0.85, 1.0)),
    "dawn": dict(sky=skies.dawn, haze=(0.50, 0.30, 0.28), back=(1.0, 0.72, 0.42), fill=(0.50, 0.62, 1.0), fire=(1.0, 0.7, 0.4), vein=None),
}


def cloth(material, x, y, top, width, drop, crescent, torn, seed):
    rng = np.random.default_rng(seed)
    columns, rows = 14, 16
    cuts = drop * (1 - torn * rng.uniform(0, 1, columns + 1))
    verts, faces = [], []
    for i in range(rows + 1):
        for j in range(columns + 1):
            wave = math.sin(j * 1.1 + i * 0.35 + seed) * 0.16
            verts.append((x + (j / columns - 0.5) * width, y + wave, top - cuts[j] * i / rows))
    for i in range(rows):
        for j in range(columns):
            a = i * (columns + 1) + j
            faces.append((a, a + 1, a + columns + 2, a + columns + 1))
    forge.mesh("cloth", verts, faces, material, True)
    outer = [(math.cos(a), math.sin(a)) for a in np.linspace(-2.6, 2.6, 26)]
    inner = [(0.73 * math.cos(a) - 0.34, 0.73 * math.sin(a)) for a in np.linspace(2.35, -2.35, 26)]
    size, z = width * 0.30, top - drop * 0.36
    kit.shape([(x - (px - 0.1) * size, z + pz * size) for px, pz in outer + inner], y - 0.32, 0.04, crescent)


def column(x, y, tall, wood, gold, stone, broken=False, seed=0):
    kit.lathe([(1.45, 0), (1.45, 0.45), (1.2, 0.55), (1.2, 0.95), (0.95, 1.05)], (x, y, -0.4), stone, 8)
    forge.tube([(x, y, 0.4), (x, y, tall * 0.5), (x, y, tall)], [0.78, 0.76, 0.74], wood, 24)
    for z in (1.0, 4.6) + (() if broken else (tall - 1.4,)):
        if z < tall:
            kit.lathe([(0.80, 0), (0.88, 0.06), (0.88, 0.34), (0.80, 0.40)], (x, y, z), gold, 24)
    if broken:
        rng = np.random.default_rng(seed)
        for k in range(7):
            angle = k / 7 * TAU
            forge.box((x + 0.5 * math.cos(angle), y + 0.5 * math.sin(angle), tall + rng.uniform(-0.2, 0.5)), (0.42, 0.42, rng.uniform(0.6, 1.7)), wood, 0.03, tuple(rng.normal(0, 0.22, 3)))


def lantern(x, y, z, frame, paper, color, power):
    kit.lathe([(0.10, 0.66), (0.42, 0.56), (0.42, 0.50)], (x, y, z), frame, 6)
    kit.lathe([(0.30, 0.50), (0.38, 0.28), (0.36, 0.0), (0.26, -0.16)], (x, y, z), paper, 6)
    kit.lathe([(0.30, -0.14), (0.30, -0.22), (0.06, -0.34), (0.03, -0.8)], (x, y, z), frame, 6)
    kit.lamp((x, y - 0.6, z), color, power, 0.3)


def throne(y, base, black, gold, red, ruined):
    for k in range(7):
        forge.box((0, y + k * 0.55, k * 0.42 + 0.02), (15 - k * 1.15, 6 - k * 0.2, 0.42), black, 0.04)
        forge.box((0, y + k * 0.55 - 3.02 + k * 0.1, k * 0.42 + 0.19), (15 - k * 1.15, 0.05, 0.06), gold)
        forge.box((0, y + k * 0.55 - 3.06 + k * 0.1, k * 0.42 + 0.02), (2.6, 0.05, 0.42), red)
    z, y = base, y + 3.0
    forge.box((0, y, z + 0.55), (3.0, 1.8, 1.1), black, 0.08)
    forge.box((0, y - 0.95, z + 0.95), (3.0, 0.1, 0.12), gold)
    back = [(-1.5, 0), (1.5, 0), (1.75, 3.6), (1.05, 4.9), (0, 5.9), (-1.05, 4.9), (-1.75, 3.6)]
    if ruined:
        back = [(-1.5, 0), (1.5, 0), (1.7, 2.1), (0.7, 2.9), (0.1, 2.3), (-0.6, 4.3), (-1.7, 3.6)]
    kit.shape([(a, z + b) for a, b in back], y + 0.5, 0.5, black)
    if not ruined:
        kit.shape([(a * 0.72, z + 1.3 + b * 0.62) for a, b in back], y + 0.42, 0.1, red)
    for s in (-1, 1):
        forge.box((s * 1.45, y - 0.1, z + 1.35), (0.35, 1.8, 0.5), gold, 0.06)
        if ruined and s > 0:
            continue
        horn = [(1.5, 3.2), (3.0, 4.0), (3.9, 6.0), (3.1, 8.3), (1.9, 9.2)]
        forge.tube([(s * a, y + 0.7, z + b) for a, b in horn], [0.36, 0.42, 0.36, 0.20, 0.02], gold, 20)


def floor(name, vein):
    dark = forge.stone("tile", (0.020, 0.016, 0.026), (0.075, 0.055, 0.085), 0, 1.1, 0.16, 0.0, 0.30)
    if vein:
        seam = kit.plain("seam", (0.01, 0.01, 0.01))
        seam = forge.glow("vein", vein, 5.0)
        kit.tiles(dark, seam, 26, -7.4, 3.2, 1.3, 0.045, 0.0, lambda x, y, rng: rng.random() < 0.006, 0.014)
    else:
        seam = kit.plain("seam", (0.42, 0.22, 0.07), 0.3, 1.0)
        kit.tiles(dark, seam, 26, -7.4, 3.2, 1.3, 0.035)
    lip = forge.stone("lip", (0.05, 0.035, 0.05), (0.16, 0.11, 0.13), 0, 1.4, 0.3)
    forge.box((0, 3.35, 0.10), (52, 0.45, 0.42), lip, 0.05)
    return dark


def debris(materials, count, spread, seed, low=1.5, high=14):
    rng = np.random.default_rng(seed)
    for _ in range(count):
        x = rng.uniform(4, spread) * rng.choice((-1, 1))
        size = rng.uniform(0.2, 1.3) * np.array((1, rng.uniform(0.5, 1), rng.uniform(0.4, 1.1)))
        item = forge.box((x, rng.uniform(9, 40), rng.uniform(low, high)), tuple(size), materials[rng.integers(len(materials))], 0.04, tuple(rng.uniform(0, 3, 3)))
        forge.roughen(item, 0.22, 0.7, 2)


def lilies(petal, stem, count, seed, half=20):
    rng = np.random.default_rng(seed)
    for _ in range(count):
        x, y = rng.uniform(2.4, half) * rng.choice((-1, 1)), rng.uniform(3.9, 9)
        tall = rng.uniform(0.45, 1.0)
        forge.tube([(x, y, -0.3), (x + 0.05, y, tall)], [0.018, 0.012], stem, 4)
        for k in range(8):
            a = k / 8 * TAU + x
            c, s = math.cos(a), math.sin(a)
            curl = ((0, 0), (0.09, 0.09), (0.19, 0.10), (0.23, 0.0), (0.18, -0.05))
            forge.tube([(x + r * c, y + r * s, tall + z) for r, z in curl], [0.022, 0.030, 0.030, 0.024, 0.006], petal, 4)
            forge.tube([(x, y, tall), (x + 0.2 * c, y + 0.2 * s, tall + 0.16), (x + 0.33 * c, y + 0.33 * s, tall + 0.34)], [0.008, 0.007, 0.010], petal, 4)


def build(mood, eye, size, samples):
    look = MOODS[mood]
    made = kit.scene(size, EYES[eye], look["haze"], 0.5, samples)
    whole, ruined = mood == "moon", mood != "moon"
    kit.heavens(look["sky"], EYES[eye])
    wood = forge.stone("lacquer", (0.085, 0.008, 0.014), (0.30, 0.028, 0.030), 0, 0.8, 0.12, 0.0, 0.34)
    black = forge.stone("onyx", (0.018, 0.013, 0.022), (0.075, 0.050, 0.075), 0, 0.9, 0.2, 0.0, 0.35)
    gold = kit.plain("gold", (0.85, 0.46, 0.13), 0.28, 1.0)
    rock = forge.stone("rock", (0.045, 0.035, 0.050), (0.19, 0.14, 0.17), 0, 1.0, 0.5)
    red = kit.plain("red", (0.38, 0.012, 0.025), 0.7)
    crescent = forge.glow("crescent", look["back"], 1.7)
    floor(mood, look["vein"])
    if mood != "void":
        water = kit.plain("water", (0.004, 0.004, 0.008), 0.05)
        water["clear"] = True
        forge.box((0, 55, -0.62), (170, 104, 0.2), water)
        forge.box((0, 14, -0.18), (5.0, 21, 0.5), black, 0.05)
        for s in (-1, 1):
            forge.box((s * 2.4, 14, 0.08), (0.14, 21, 0.08), gold)
    throne(28, 2.9, black, gold, red, mood in ("void", "dawn"))
    heights = [17] * 5 if whole else [6.5, 11.0, 17, 5.2, 13.0]
    for k, y in enumerate((9, 14.5, 20.5, 27.5, 36)):
        for s in (-1, 1):
            tall = heights[k] if s < 0 else heights[(k + 2) % 5]
            lift = 0 if mood != "void" else (k * 1.7 + s) % 2.6
            column(s * (7.4 + k * 0.75), y, tall + lift, wood, gold, rock, tall < 17, k * 7 + s + 1)
            if whole or tall == 17:
                cloth(red, s * (4.9 + k * 0.75), y + 0.4, 11.6, 2.5, 6.6, crescent, 0.15 if whole else 0.6, k * 3 + s + 2)
                forge.box((s * (5.6 + k * 0.75), y + 0.4, 11.75), (4.4, 0.26, 0.26), gold)
    if whole:
        for y in (9, 14.5, 20.5, 27.5):
            forge.box((0, y, 14.2), (40, 0.9, 1.0), wood, 0.06)
            forge.box((0, y - 0.5, 13.72), (40, 0.1, 0.12), gold)
    kit.ring((0, 40, 11.2), 11.6, 1.7, 1.0, black, 0.0, 1.0 if whole else 0.80)
    kit.ring((0, 38.9, 11.2), 11.45, 0.32, 0.12, gold, 0.0, 1.0 if whole else 0.80)
    for k in range(12 if whole else 9):
        a = k / 12 * TAU + 0.13
        forge.box((13.2 * math.cos(a), 39.4, 11.2 + 13.2 * math.sin(a)), (1.1, 1.0, 1.1), gold, 0.12, (0, -a, 0))
    paper = forge.glow("paper", look["fire"], 1.25)
    if mood != "dawn":
        for k, (x, y, z) in enumerate(((4.5, 7.5, 3.9), (3.9, 12.5, 4.6), (3.5, 18, 5.2), (3.2, 24, 5.8))):
            for s in (-1, 1):
                lantern(s * x, y, z + 0.3 * s, black, paper, look["fire"], 60 + 35 * k)
                forge.tube([(s * x, y, z + 0.6 + 0.3 * s), (s * x, y, 14.2)], [0.03, 0.03], black, 4)
    lilies(forge.glow("petal", (0.75, 0.02, 0.05), 0.75) if mood in ("moon", "sun") else kit.plain("petal", (0.9, 0.25, 0.3)), kit.plain("stem", (0.03, 0.06, 0.03)), 70 if mood != "void" else 0, 5)
    if ruined:
        debris((rock, wood, black), {"sun": 60, "void": 130, "dawn": 0}[mood], 26, 9)
        rng = np.random.default_rng(3)
        for k in range(26 if mood != "void" else 0):
            x = rng.uniform(4.4, 17) * rng.choice((-1, 1))
            forge.roughen(forge.box((x, rng.uniform(4.4, 18), rng.uniform(-0.3, 0.1)), tuple(rng.uniform(0.5, 2.0, 3)), rock, 0.05, tuple(rng.uniform(0, 3, 3))), 0.3, 0.8, 2)
    kit.panel((0, 60, 34), (0, -6, 0), look["back"], 26000 if mood != "dawn" else 42000, 26)
    kit.panel((-14, -16, 13), (0, 12, 2), look["fill"], 2600 if mood != "dawn" else 3600, 9)
    kit.panel((13, -12, 9), (0, 10, 3), look["back"], 520, 6)
    if look["vein"]:
        kit.lamp((-5, 2, 0.9), look["vein"], 70)
        kit.lamp((6, 1, 0.9), look["vein"], 70)
    kit.haze(look["haze"], 14, 70, 0.72 if mood != "dawn" else 0.42)
    return made
