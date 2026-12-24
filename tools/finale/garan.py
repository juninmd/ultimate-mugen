import math

import bpy
import numpy as np

import kit
import skies
from kit import TAU, forge

EYES = {
    "fight": kit.FIGHT,
    "road": dict(at=(10.5, -15, 8.6), look=(-3.0, 30, 6.8), lens=22, sky=(4, 26, 0, 560)),
    "maw": dict(at=(-1.4, 13.5, 1.0), look=(0.4, 32, 7.4), lens=24, sky=(0, 30, 0, 420)),
}
FIRE = (1.0, 0.27, 0.04)
VIOLET = (0.52, 0.10, 1.0)
MOODS = {
    "fire": dict(sky=skies.inferno, haze=(0.30, 0.07, 0.05), back=(1.0, 0.36, 0.10), fill=(0.42, 0.24, 1.0), hot=1.0),
    "dawn": dict(sky=skies.dawn, haze=(0.50, 0.32, 0.30), back=(1.0, 0.74, 0.46), fill=(0.50, 0.62, 1.0), hot=0.0),
}


def lump(center, size, material, rough=0.5, grain=1.4, turn=(0, 0, 0)):
    def point(t, j):
        tilt, angle = t * math.pi, j * TAU
        return (size[0] * math.sin(tilt) * math.cos(angle), size[1] * math.sin(tilt) * math.sin(angle), size[2] * math.cos(tilt))

    item = forge.surface("lump", point, 40, 56, material)
    item.location, item.rotation_euler = center, turn
    if rough:
        forge.roughen(item, rough, grain, 0)
    return item


def cone(base, tip, radius, material):
    middle = tuple((a + b) / 2 + (0.0, 0.0, 0.12)[k] for k, (a, b) in enumerate(zip(base, tip)))
    forge.tube([base, middle, tip], [radius, radius * 0.72, 0.02], material, 14)


def oni(y, bone, horn, dark, eye, iron):
    lump((0, y + 1.6, 12.2), (6.6, 4.2, 4.8), bone)
    for s in (-1, 1):
        lump((s * 2.7, y - 1.7, 12.6), (2.9, 1.5, 0.95), bone, 0.3, 0.9, (0, s * -0.40, 0))
        lump((s * 2.7, y - 1.75, 11.0), (1.65, 0.8, 1.05), dark, 0, 1, (0, s * -0.38, 0))
        lump((s * 2.6, y - 2.35, 10.95), (0.80, 0.5, 0.46), eye, 0, 1, (0, s * -0.42, 0))
        lump((s * 4.6, y - 0.9, 9.2), (1.9, 1.8, 1.7), bone, 0.35, 1.0)
        lump((s * 5.7, y - 0.2, 6.0), (1.5, 1.7, 3.6), bone, 0.45, 1.1)
        lump((s * 5.9, y - 0.4, 1.9), (1.9, 2.0, 2.5), bone, 0.45, 1.1)
        lump((s * 0.62, y - 2.6, 9.35), (0.55, 0.4, 0.75), dark, 0, 1, (0, s * -0.3, 0))
        forge.tube([(s * 4.4, y - 0.5, 14.6), (s * 8.2, y - 0.8, 14.7), (s * 11.4, y - 1.0, 16.4), (s * 12.6, y - 1.4, 19.8), (s * 11.4, y - 1.8, 22.4)], [1.7, 1.55, 1.2, 0.7, 0.05], horn, 28)
        for z, x, r in ((14.65, 5.9, 1.72), (14.85, 7.7, 1.62)):
            band = kit.lathe([(r, -0.22), (r + 0.16, -0.1), (r + 0.16, 0.1), (r, 0.22)], (0, 0, 0), iron, 24)
            band.location, band.rotation_euler = (s * x, y - 0.65, z), (0, s * 1.5, 0)
        cone((s * 5.1, y - 1.9, 3.0), (s * 4.0, y - 3.3, 8.0), 0.62, horn)
        for k, (x, long) in enumerate(((0.75, 1.0), (1.85, 1.3), (3.05, 2.3), (4.05, 1.1))):
            cone((s * x, y - 1.6, 8.2 - k * 0.12), (s * x * 0.98, y - 2.0, 8.0 - long), 0.40 + 0.14 * (k == 2), horn)
    lump((0, y - 1.7, 8.7), (4.8, 1.3, 0.85), bone, 0.3, 0.9)
    lump((0, y - 2.2, 10.2), (0.95, 1.0, 1.6), bone, 0.2, 0.8)
    lump((0, y - 1.6, 14.2), (0.75, 1.0, 1.9), horn, 0.1, 0.8)


def basalt(material, x, y, count, tall, seed, spread=2.6):
    rng = np.random.default_rng(seed)
    for _ in range(count):
        a, b = rng.normal(0, spread), rng.normal(0, spread * 0.7)
        height = max(1.0, tall * math.exp(-(a * a + b * b) / (spread * spread * 3)) * rng.uniform(0.65, 1.15))
        r = rng.uniform(0.75, 1.0)
        kit.lathe([(r, -1.5), (r, height), (r * 0.92, height + 0.08), (0.01, height + rng.uniform(0.05, 0.2))], (x + a, y + b, 0), material, 6)


def chain(start, end, sag, iron, links=34):
    for k in range(links):
        t = (k + 0.5) / links
        at = [a + (b - a) * t for a, b in zip(start, end)]
        at[2] -= sag * 4 * t * (1 - t)
        slope = math.atan2(end[2] - start[2] - sag * 4 * (1 - 2 * t), math.hypot(end[0] - start[0], end[1] - start[1]))
        link = kit.ring((0, 0, 0), 0.26, 0.13, 0.07, iron, sides=14)
        link.scale = (1.7, 1, 1)
        link.location, link.rotation_euler = at, (math.pi / 2 * (k % 2), -slope if end[0] > start[0] else slope, 0)


def brazier(x, y, iron, flame, color):
    kit.lathe([(0.7, 0), (0.55, 0.15), (0.18, 0.3), (0.16, 1.5), (0.35, 1.65), (0.85, 2.1), (0.9, 2.25), (0.7, 2.2)], (x, y, 0), iron, 12)
    rng = np.random.default_rng(int(abs(x * 10 + y)))
    for k in range(11):
        a, r = k * 2.4, 0.12 * math.sqrt(k)
        tall = (1.9 - r * 2.6) * rng.uniform(0.7, 1.15)
        fx, fy = x + r * 1.5 * math.cos(a), y + r * 1.5 * math.sin(a)
        forge.tube([(fx, fy, 2.0), (fx * 1.0 + 0.1 * math.sin(a * 3), fy, 2.1 + tall * 0.5), (fx - 0.1 * math.sin(a * 2), fy, 2.1 + tall)], [0.24, 0.17, 0.01], flame, 8)
    kit.lamp((x, y - 0.3, 3.4), color, 420, 0.5)


def lavafall(x, y, wide, top, lava):
    def point(t, j):
        lean = (1 - t) ** 3 * 2.0
        return (x + (j - 0.5) * wide * (1 + 0.25 * t), y + 0.3 * math.sin(j * 9 + t * 4) + lean, top * (1 - t) - 0.6)

    forge.surface("fall", point, 40, 20, lava, True, False)


def molten(name, hot, scale, squash):
    if not hot:
        return forge.stone(name, (0.05, 0.05, 0.06), (0.16, 0.14, 0.15), 0, 1.2, 0.5)
    material = forge.stone(name, (0.05, 0.008, 0.004), (0.22, 0.02, 0.008), 26.0, scale, 0.4, 0.0, 0.5, squash)
    shader = next(n for n in material.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    tone = next(n for n in material.node_tree.nodes if n.type == "VALTORGB")
    tone.color_ramp.elements[0].color, tone.color_ramp.elements[1].color = (0.45, 0.012, 0.004, 1), (1.0, 0.36, 0.04, 1)
    for link in list(shader.inputs["Emission Color"].links) + list(shader.inputs["Emission Strength"].links):
        material.node_tree.links.remove(link)
    material.node_tree.links.new(tone.outputs[0], shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = 1.9
    return material


def build(mood, eye, size, samples):
    look = MOODS[mood]
    hot = look["hot"]
    made = kit.scene(size, EYES[eye], look["haze"], 0.45, samples)
    kit.heavens(look["sky"], EYES[eye])
    rock = forge.stone("basalt", (0.020, 0.017, 0.026), (0.105, 0.080, 0.105), 0, 0.9, 0.6)
    bone = forge.stone("bone", (0.055, 0.032, 0.036), (0.30, 0.17, 0.14), 0, 0.55, 0.6, 0.0, 0.75)
    horn = forge.stone("horn", (0.10, 0.062, 0.05), (0.52, 0.36, 0.24), 0, 1.1, 0.4, 0.0, 0.5)
    iron = forge.stone("iron", (0.03, 0.026, 0.032), (0.13, 0.105, 0.11), 0, 2.0, 0.3, 0.8, 0.42)
    dark = kit.plain("socket", (0.004, 0.002, 0.006), 0.9)
    eyes = forge.glow("eye", VIOLET, 2.2) if hot else dark
    slab = forge.stone("slab", (0.026, 0.021, 0.028), (0.135, 0.100, 0.112), 0, 1.0, 0.45, 0.0, 0.55)
    kit.tiles(slab, forge.glow("seam", FIRE, 3.4) if hot else rock, 26, -7.4, 3.2, 1.55, 0.06, 0.0, None, 0.012, 9)
    forge.roughen(forge.box((0, 3.4, 0.05), (52, 0.6, 0.6), rock, 0.06), 0.16, 0.7, 4)
    lava = molten("lava", hot, 0.55, 0.45)
    forge.box((0, 60, -0.75), (190, 113, 0.2), lava)
    forge.roughen(forge.box((0, 15, -0.25), (6.2, 23, 0.9), slab, 0.1), 0.18, 1.0, 5)
    before = set(bpy.context.scene.objects)
    oni(31, bone, horn, dark, eyes, iron)
    forge.group([item for item in bpy.context.scene.objects if item not in before], (0, 31 * 0.24 + 3, 0), (0, 0, 0), 0.76)
    if hot:
        maw = skies.ramp(np.linspace(0, 1, 256)[:, None] + 0.45 * (skies.fbm(*np.meshgrid(np.linspace(0, 5, 256), np.linspace(0, 9, 256)), 12, 5) - 0.5), [(0, (0.10, 0.01, 0.30)), (0.4, (0.55, 0.06, 0.9)), (0.7, (1.0, 0.22, 0.10)), (1, (1.0, 0.75, 0.25))])
        kit.backdrop(maw, 36, 8.4, -0.6, 0.75)
        kit.panel((0, 33, 4), (0, 8, 0), (0.85, 0.22, 0.55), 3600, 7)
        for s in (-1, 1):
            lavafall(s * 17.5, 41, 4.6, 17, lava)
            lavafall(s * 27, 52, 5.5, 24, lava)
            kit.lamp((s * 17, 36, 3), FIRE, 5200, 3)
            kit.lamp((s * 9, 9, 0.5), FIRE, 700, 2)
    for s in (-1, 1):
        for k, (x, y, count, tall) in enumerate(((11.0, 10, 13, 5.6), (13.5, 19, 16, 9.5), (13.0, 29, 18, 15), (21, 40, 26, 21), (31, 34, 20, 15))):
            basalt(rock, s * x, y, count, tall, k * 5 + s + 3)
        chain((s * 11.0, 11, 8.5), (s * 6.2, 32.2, 11.2), 2.2, iron)
        chain((s * 13.2, 19, 12.5), (s * 8.8, 33, 12.4), 1.6, iron)
        for x, y in ((4.3, 6.2), (4.3, 14.5), (4.3, 23)):
            if hot:
                brazier(s * x, y, iron, forge.glow("flame", (0.50, 0.17, 1.0), 1.15), VIOLET)
            else:
                brazier(s * x, y, iron, dark, (0, 0, 0))
        for k in range(5):
            cone((s * (5.6 + k * 1.25), 4.6 + (k % 2) * 0.9, -0.5), (s * (5.2 + k * 1.35), 3.9, 1.5 + (k * 7 % 4) * 0.42), 0.27, iron)
    kit.panel((0, 66, 40), (0, 0, 2), look["back"], 30000 if hot else 46000, 26)
    kit.panel((-13, -16, 14), (0, 16, 4), look["fill"], 3400 if hot else 4600, 9)
    kit.panel((15, -10, 9), (0, 20, 5), look["back"], 1500, 7)
    kit.haze(look["haze"], 16, 90, 0.66 if hot else 0.46)
    return made
