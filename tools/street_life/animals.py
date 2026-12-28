import math

import bpy

from rig import act, bounds, bring, colour, paint, reset, shape, sheet, shoot, source, stage, stand

VOL2, FARM = "**/Animal Pack Vol.2*/Blends", "**/Farm Animals*/Blends"
PACKS = {
    "Dog": (VOL2, -90),
    "Cat": (VOL2, -90),
    "Eagle": (VOL2, 180),
    "Cow": (FARM, 0),
    "Pig": (FARM, 0),
}
HORN = (238, 226, 196)


class Animal:
    def __init__(self, model, clip, looks, long):
        folder, turn = PACKS[model]
        known = set(bpy.data.actions)
        self.things = bring(source(f"{folder}/{model}.blend"))
        self.clip = act(self.things, clip, [a for a in bpy.data.actions if a not in known])
        self.body = next(t for t in self.things if t.type == "ARMATURE")
        materials = {m for t in self.things if t.type == "MESH" for m in t.data.materials if m}
        for material in materials:
            look = looks if isinstance(looks, tuple) else looks.get(material.name.split(".")[0])
            if look:
                paint(material, look)
        self.at(0)
        self.root = stand(self.things, long=long, turn=turn)
        lows = []
        for step in range(6):
            self.at(step / 6)
            lows.append(bounds(self.things)[0][2])
        self.root.location.z -= min(lows)

    def at(self, share):
        first, last = self.clip.frame_range
        bpy.context.scene.frame_set(int(round(first + (last - first) * share)))
        bpy.context.view_layer.update()

    def head(self):
        bone = self.body.pose.bones["Head"]
        world = self.body.matrix_world
        return world @ bone.head, world @ bone.tail


def beast(model, clip, looks, long, cell, frames=6, extra=None, colours=24, whole=1.0):
    def draw():
        reset()
        animal = Animal(model, clip, looks, long)
        follow = extra(animal) if extra else lambda: None
        stage(*cell)
        cells = []
        for step in range(frames):
            animal.at(step / frames * whole)
            follow()
            cells.append(shoot())
        return sheet(cells, colours)

    return draw


def horned(beast, long, rise, material):
    pieces = []
    for side in (-1, 1):
        for step in range(9):
            size = 0.12 - step * 0.008
            pieces.append((side, step / 8, shape("ball", (0, 0, 0), (size,) * 3, material)))

    def follow():
        neck, nose = beast.head()
        crown = neck.lerp(nose, 0.22)
        for side, reach, piece in pieces:
            piece.location = (
                crown.x + side * (0.1 + long * math.sin(reach * 2.2)),
                crown.y - 0.16 * reach,
                crown.z + 0.13 + rise * reach**1.6,
            )

    return follow


def shouldered(beast, size, material):
    hump = shape("ball", (0, 0, 0), size, material)

    def follow():
        neck, _ = beast.head()
        hump.location = neck.x, neck.y + 0.36, neck.z - 0.06

    return follow


def together(*parts):
    def follow():
        for part in parts:
            part()

    return follow


def bull_gear(animal):
    return together(
        horned(animal, 0.16, 0.2, colour(HORN)),
        shouldered(animal, (0.5, 1.0, 0.5), colour((34, 26, 34))),
    )


def ox_gear(animal):
    bell = shape("cone", (0, 0, 0), (0.15, 0.15, 0.18), colour((246, 200, 70)))

    def ring():
        neck, _ = animal.head()
        bell.location = neck.x, neck.y + 0.06, neck.z - 0.38

    horns = horned(animal, 0.18, 0.27, colour((214, 200, 170)))
    return together(horns, shouldered(animal, (0.36, 0.5, 0.62), colour((226, 200, 164))), ring)


def boar_gear(animal):
    tusks = [shape("cone", (0, 0, 0), (0.05, 0.05, 0.16), colour(HORN), (18, 0, 0)) for _ in (0, 1)]
    mane = [shape("cone", (0, 0, 0), (0.07, 0.14, 0.2), colour((44, 30, 32))) for _ in range(6)]

    def follow():
        neck, nose = animal.head()
        for side, tusk in zip((-1, 1), tusks):
            tusk.location = nose.x + side * 0.12, nose.y + 0.1, nose.z + 0.02
        for i, spike in enumerate(mane):
            spike.location = neck.x, neck.y + 0.1 + i * 0.11, neck.z + 0.27 - abs(i - 2) * 0.015

    return follow


def bird(looks, long=0.42, cell=(88, 108)):
    def draw():
        reset()
        animal = Animal("Eagle", "Flying", looks, long)
        animal.root.location.z += 0.05
        stage(*cell, pitch=24)
        cells = []
        for step in range(6):
            animal.at(step / 6)
            cells.append(shoot())
        return sheet(cells, 12)

    return draw


CARAMEL = (184, 122, 70)
SCENES = {
    "dog": beast("Dog", "Walking", CARAMEL, 1.08, (150, 108), colours=14),
    "cat": beast("Cat", "Walking", {"Grey": (62, 58, 74), "White": (240, 236, 230), "Pink": (240, 160, 160)}, 0.86, (132, 100)),
    "cow": beast("Cow", "WalkSlow", {}, 2.1, (290, 190)),
    "ox": beast("Cow", "WalkSlow", {"White": (226, 200, 164), "Black": (150, 108, 78), "Pink": (226, 200, 164)}, 2.2, (300, 206), extra=ox_gear),
    "bull": beast("Cow", "Run", {"White": (62, 42, 44), "Black": (34, 26, 34), "Pink": (62, 42, 44)}, 2.3, (320, 206), extra=bull_gear),
    "boar": beast("Pig", "Run", (104, 74, 62), 1.4, (210, 130), extra=boar_gear),
    "pigeon": bird({"Wings": (128, 130, 142), "Head": (84, 128, 122), "Beak": (240, 170, 90), "Claws": (226, 104, 90)}),
    "crow": bird({"Wings": (48, 46, 66), "Head": (36, 34, 50), "Beak": (90, 86, 100), "Claws": (90, 86, 100)}, 0.5, (104, 124)),
    "vulture": bird({"Wings": (74, 56, 58), "Head": (222, 120, 104), "Beak": (240, 220, 180), "Claws": (214, 190, 160)}, 0.62, (124, 150)),
}
