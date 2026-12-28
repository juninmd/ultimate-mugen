import math

import bpy
import numpy as np

import kit
from batch import Batch, leafy
from kit import forge


def lamppost(at, iron, glow, tall=4.3, power=130, copy=None):
    x, y, z = at
    base = [(0.0, 0.0), (0.26, 0.0), (0.26, 0.16), (0.17, 0.24), (0.15, 0.62), (0.19, 0.70), (0.085, 0.86), (0.065, tall - 1.1), (0.12, tall - 1.04), (0.06, tall - 0.94), (0.07, tall - 0.80), (0.0, tall - 0.8)]
    kit.lathe(base, at, iron, 12)
    kit.lathe([(0.10, 0), (0.21, 0.58), (0.20, 0.60), (0.0, 0.60)], (x, y, z + tall - 0.78), glow, 6)
    kit.lathe([(0.27, 0), (0.25, 0.06), (0.12, 0.26), (0.05, 0.30), (0.06, 0.38), (0.0, 0.46)], (x, y, z + tall - 0.18), iron, 6)
    for k in range(6):
        a = k * kit.TAU / 6
        forge.tube([(x + 0.10 * math.cos(a), y + 0.10 * math.sin(a), z + tall - 0.78), (x + 0.22 * math.cos(a), y + 0.22 * math.sin(a), z + tall - 0.18)], [0.018] * 2, iron, 4)
    forge.box((x, y, z + tall - 1.18), (0.85, 0.05, 0.05), iron)
    if power:
        kit.lamp((x, y - 0.32, z + tall - 0.5), (1.0, 0.62, 0.26), power, 0.25)


def advertising_column(at):
    x, y, z = at
    green = kit.plain("column_green", (0.018, 0.085, 0.060), 0.35, 0.3)
    gold = kit.plain("column_gold", (0.75, 0.47, 0.14), 0.3, 0.8)
    kit.lathe([(0.0, 0), (0.78, 0), (0.78, 0.22), (0.70, 0.30), (0.66, 0.62), (0.62, 0.66), (0.62, 3.05), (0.74, 3.12), (0.86, 3.24), (0.86, 3.40), (0.70, 3.46)], at, green, 28)
    kit.lathe([(0.72, 3.44), (0.68, 3.75), (0.50, 4.05), (0.24, 4.24), (0.10, 4.30), (0.13, 4.42), (0.05, 4.52), (0.02, 4.85), (0.0, 4.86)], at, green, 28)
    kit.lathe([(0.635, 3.0), (0.65, 3.05), (0.635, 3.08)], at, gold, 28)
    kit.lathe([(0.635, 0.66), (0.65, 0.70), (0.635, 0.74)], at, gold, 28)
    inks = [(0.78, 0.13, 0.08), (0.93, 0.80, 0.52), (0.08, 0.20, 0.42), (0.90, 0.46, 0.10), (0.05, 0.05, 0.08), (0.80, 0.74, 0.62)]
    shades = [kit.plain(f"poster{k}", ink, 0.7) for k, ink in enumerate(inks)]

    def sheet(start, end, low, high, shade, out):
        def point(t, j):
            a = start + (end - start) * j
            return (x + out * math.cos(a), y + out * math.sin(a), z + low + (high - low) * t)
        forge.surface("sheet", point, 2, 10, shade, closed=False)

    for k, (field, shape, bar) in enumerate(((1, 0, 4), (2, 1, 3), (0, 5, 1), (3, 4, 5))):
        start = -math.pi * 1.02 + k * 0.82
        sheet(start, start + 0.76, 0.92, 2.88, shades[field], 0.632)
        sheet(start + 0.16, start + 0.60, 1.35, 2.35, shades[shape], 0.640)
        sheet(start + 0.27, start + 0.49, 1.75, 2.60, shades[bar], 0.648)
        for row in range(3):
            sheet(start + 0.12, start + 0.64 - row * 0.12, 1.02 + row * 0.10, 1.07 + row * 0.10, shades[bar], 0.644)


def terrace(place, long, red):
    cane, top = kit.plain("cane", red, 0.5), kit.plain("marble_top", (0.86, 0.80, 0.70), 0.2)
    iron = kit.plain("table_iron", (0.03, 0.03, 0.04), 0.4, 0.6)
    s = 1.0
    while s < long:
        for out in (1.35, 3.0):
            x, y, _ = place(np.array([(s, out, 0.0)]))[0]
            kit.lathe([(0.0, 0), (0.22, 0), (0.20, 0.05), (0.04, 0.09), (0.035, 0.70), (0.0, 0.70)], (x, y, 0), iron, 10)
            kit.lathe([(0.0, 0.70), (0.36, 0.70), (0.36, 0.745), (0.0, 0.75)], (x, y, 0), top, 18)
            kit.lathe([(0.0, 0.75), (0.05, 0.75), (0.04, 0.90), (0.0, 0.90)], (x + 0.08, y, 0), cane, 8)
            for turn in (0.35, 3.3):
                a, c = x + 0.62 * math.cos(turn), y + 0.62 * math.sin(turn)
                kit.lathe([(0.0, 0.44), (0.21, 0.44), (0.21, 0.49), (0.0, 0.49)], (a, c, 0), cane, 12)
                for leg in range(4):
                    b = leg * kit.TAU / 4 + 0.6
                    forge.tube([(a + 0.16 * math.cos(b), c + 0.16 * math.sin(b), 0.45), (a + 0.21 * math.cos(b), c + 0.21 * math.sin(b), 0)], [0.018] * 2, iron, 4)
                arc = [(a + 0.21 * math.cos(turn + d), c + 0.21 * math.sin(turn + d), 0.47 + 0.46 * math.sin((d + 1.2) / 2.4 * math.pi) ** 0.5) for d in np.linspace(-1.2, 1.2, 9)]
                forge.tube(arc, [0.022] * 9, cane, 6)
        s += 1.75


def sign(words, place, at, size, out=0.36, height=3.58):
    curve = bpy.data.curves.new("sign", "FONT")
    curve.body, curve.size, curve.extrude = words, size, 0.02
    curve.align_x, curve.space_character = "CENTER", 1.15
    curve.materials.append(kit.plain("sign_gold", (0.95, 0.66, 0.22), 0.3, 0.5))
    item = bpy.data.objects.new("sign", curve)
    bpy.context.scene.collection.objects.link(item)
    start, ahead = place(np.array([(at, out, height), (at + 1.0, out, height)]))
    item.location = start
    item.rotation_euler = (math.pi / 2, 0, math.atan2(ahead[1] - start[1], ahead[0] - start[0]))


def planter(at, leaf, bloom, seed, size=0.42):
    rng = np.random.default_rng(seed)
    x, y, z = at
    kit.lathe([(0.0, 0), (size * 0.62, 0), (size * 0.95, size * 1.2), (size * 1.06, size * 1.25), (size * 1.02, size * 1.4), (0.0, size * 1.35)], at, kit.plain(f"pot{seed}", (0.50, 0.21, 0.10), 0.7), 16)
    b = Batch()
    for k in range(620):
        way = rng.normal(size=3)
        way /= np.linalg.norm(way)
        way[2] = abs(way[2])
        spot = np.array([x, y, z + size * 1.45]) + way * size * np.array([1.25, 1.25, 1.35]) * rng.uniform(0.6, 1.05)
        flat = rng.normal(size=(2, 3)) * 0.045
        flower = k % 3 == 0 and way[2] > 0.15
        b.add(bloom if flower else leaf, [spot - flat[0], spot - flat[1], spot + flat[0], spot + flat[1]], [(0, 1, 2, 3)], rng.uniform(0.7, 1.4))
    b.build("planter")


def tree(bark, leaf, seed, tall=10.5, leaves=22000):
    rng = np.random.default_rng(seed)
    made, tips = [], []

    def grow(start, way, long, thick, depth):
        points = [np.asarray(start, float)]
        for _ in range(4):
            way = way + rng.normal(0, 0.13, 3) + np.array([0, 0, 0.05])
            way /= np.linalg.norm(way)
            points.append(points[-1] + way * long / 4)
        made.append(forge.tube([tuple(p) for p in points], list(np.linspace(thick, thick * 0.62, 5)), bark, 10))
        if depth == 0:
            tips.append(points[-1])
            return
        if depth < 3:
            tips.append(points[3])
        for k in range(3 if depth > 1 else 4):
            angle = k * kit.TAU / 3 + rng.uniform(-0.5, 0.5)
            branch = way + np.array([math.cos(angle), math.sin(angle), rng.uniform(0.0, 0.35)]) * rng.uniform(0.65, 0.95)
            grow(points[-1], branch / np.linalg.norm(branch), long * 0.66, thick * 0.60, depth - 1)

    grow((0, 0, 0), np.array([0.03, 0.0, 1.0]), tall * 0.36, tall * 0.027, 3)
    b, tips = Batch(), np.array(tips)
    chosen = tips[rng.integers(0, len(tips), leaves)]
    ways = rng.normal(size=(leaves, 3))
    ways /= np.linalg.norm(ways, axis=1, keepdims=True)
    spots = chosen + ways * rng.uniform(0.35, 1.0, (leaves, 1)) ** 0.5 * tall * 0.105
    for spot, way in zip(spots, ways):
        flat = rng.normal(size=(2, 3)) * 0.066
        b.add(leaf, [spot - flat[0], spot - flat[1], spot + flat[0], spot + flat[1]], [(0, 1, 2, 3)], 0.55 + 0.35 * (way[2] + 1) + rng.uniform(-0.2, 0.25))
    return made + b.build("leaves")


def plant(items, at, turn, scale):
    for item in items:
        twin = item.copy()
        bpy.context.scene.collection.objects.link(twin)
        twin.location, twin.rotation_euler, twin.scale = at, (0, 0, turn), (scale,) * 3


def barge(at, long=17.0, wide=3.2):
    x, y, z = at
    made = set(bpy.context.scene.objects)
    hull, red = kit.plain("hull", (0.022, 0.050, 0.075), 0.4), kit.plain("hull_red", (0.42, 0.045, 0.030), 0.5)
    cream, lit = kit.plain("cabin", (0.80, 0.70, 0.54), 0.6), forge.glow("cabin_lit", (1.0, 0.66, 0.28), 3.0)
    half = wide / 2
    for low, high, coat in ((0.0, 0.32, red), (0.32, 1.05, hull)):
        outline = [(-half * 0.55, 0), (half * 0.55, 0), (half, 2.6), (half, long), (-half, long), (-half, 2.6)]
        verts = [(x + a, y + c, z + h) for h in (low, high) for a, c in outline]
        forge.mesh("hull", verts, [(5, 4, 3, 2, 1, 0), (6, 7, 8, 9, 10, 11)] + [(i, (i + 1) % 6, (i + 1) % 6 + 6, i + 6) for i in range(6)], coat)
    forge.box((x, y + 9.0, z + 1.55), (wide * 0.72, 9.5, 1.0), cream)
    forge.box((x, y + 9.0, z + 2.10), (wide * 0.82, 10.0, 0.12), red)
    for k in range(7):
        forge.box((x - wide * 0.365, y + 5.1 + k * 1.3, z + 1.62), (0.04, 0.72, 0.5), lit)
    for k in (-0.6, 0.6):
        forge.box((x + k, y + 4.22, z + 1.62), (0.7, 0.04, 0.5), lit)
    return [item for item in bpy.context.scene.objects if item not in made]


def tricolour(at):
    x, y, z = at
    forge.tube([(x, y, z), (x + 1.7, y - 0.2, z + 1.5)], [0.035, 0.03], kit.plain("pole", (0.75, 0.50, 0.18), 0.3, 0.7), 6)
    inks = ((0.02, 0.07, 0.36), (0.88, 0.84, 0.78), (0.72, 0.03, 0.04))

    def fold(k, turn):
        def point(t, j):
            along = (k + j) * 0.52
            sway = 0.10 * along * math.sin(along * 4 + t * 2 - turn * kit.TAU)
            return (x + 1.62 - along * 0.10 - t * 0.12, y - 0.2 + sway - along * 0.75, z + 1.40 - t * 1.05 - along * 0.28 + sway * 0.3)

        return point

    strips = [forge.surface("flag", fold(k, 0.0), 6, 6, kit.plain(f"flag{k}", ink, 0.8), closed=False) for k, ink in enumerate(inks)]

    def wave(turn):
        for k, strip in enumerate(strips):
            spots = [fold(k, turn)(i / 5, j / 6) for i in range(6) for j in range(7)]
            strip.data.vertices.foreach_set("co", np.array(spots, np.float32).ravel())
            strip.data.update()

    return wave
