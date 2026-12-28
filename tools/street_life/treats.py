import math

import bpy

from animals import CARAMEL
from rig import bring, colour, reset, shape, sheet, shoot, source, stage, stand

SPIN = 6
CELL = 48


def turned(draw, colours=18, scale=2.4):
    def spin():
        reset()
        known = set(bpy.data.objects)
        draw()
        pivot = bpy.data.objects.new("pivot", None)
        bpy.context.scene.collection.objects.link(pivot)
        for thing in set(bpy.data.objects) - known - {pivot}:
            thing.parent = pivot
        pivot.scale = (scale,) * 3
        stage(CELL, CELL, pitch=16, margin=5)
        cells = []
        for step in range(SPIN):
            pivot.rotation_euler.z = math.tau * step / SPIN
            cells.append(shoot())
        return sheet(cells, colours)

    return spin


def bucket():
    red, cream, corn = colour((214, 44, 48)), colour((250, 238, 214)), colour((255, 236, 150))
    for i in range(12):
        angle = math.tau * i / 12
        at = (math.cos(angle) * 0.045, math.sin(angle) * 0.045, 0.06)
        shape("box", at, (0.026, 0.026, 0.12), red if i % 2 else cream, (0, 0, math.degrees(angle)))
    for i in range(16):
        angle = i * 2.4
        reach = 0.012 * math.sqrt(i)
        shape("ball", (math.cos(angle) * reach, math.sin(angle) * reach, 0.142 - reach * 0.4), (0.036,) * 3, corn)


def coconut():
    shape("ball", (0, 0, 0.066), (0.13, 0.13, 0.132), colour((96, 160, 72)))
    shape("rod", (0, 0, 0.122), (0.066, 0.066, 0.02), colour((250, 246, 230)))
    shape("rod", (0.012, 0, 0.158), (0.013, 0.013, 0.07), colour((240, 80, 110)), (0, 16, 0))
    shape("ball", (-0.02, 0.012, 0.142), (0.05, 0.012, 0.05), colour((255, 190, 80)))


def coffee():
    white, dark = colour((236, 240, 246)), colour((92, 54, 40))
    shape("rod", (0, 0, 0.055), (0.1, 0.1, 0.1), white)
    shape("rod", (0, 0, 0.105), (0.084, 0.084, 0.008), dark)
    shape("tyre", (0.055, 0, 0.055), (0.07, 0.07, 0.09), white, (90, 0, 0))
    shape("ball", (-0.012, 0.012, 0.142), (0.02, 0.02, 0.05), colour((222, 224, 240)))
    shape("ball", (0, -0.07, 0.026), (0.12, 0.06, 0.05), colour((226, 160, 84)))


def loot():
    shape("ball", (0, 0, 0.056), (0.14, 0.14, 0.12), colour((176, 134, 86)))
    shape("cone", (0, 0, 0.13), (0.07, 0.07, 0.06), colour((176, 134, 86)), (180, 0, 0))
    shape("rod", (0, 0, 0.112), (0.046, 0.046, 0.012), colour((232, 76, 62)))
    for side in (-1, 1):
        shape("rod", (side * 0.066, 0, 0.06), (0.056, 0.056, 0.014), colour((255, 208, 72)), (0, 90, 0))


def rat():
    reset()
    fur, skin, dark = colour((112, 100, 112)), colour((234, 160, 160)), colour((26, 20, 30))
    body = [shape("ball", (0, 0.04, 0.13), (0.17, 0.36, 0.2), fur), shape("ball", (0, -0.17, 0.14), (0.13, 0.2, 0.14), fur)]
    body += [shape("cone", (0, -0.29, 0.13), (0.08, 0.08, 0.12), fur, (90, 0, 0)), shape("ball", (0, -0.35, 0.13), (0.035,) * 3, skin)]
    body += [shape("ball", (side * 0.05, -0.13, 0.23), (0.03, 0.08, 0.09), skin) for side in (-1, 1)]
    body += [shape("ball", (-0.055, -0.22, 0.17), (0.03,) * 3, dark)]
    paws = [shape("ball", (side * 0.06, y, 0.03), (0.04, 0.08, 0.05), skin) for side in (-1, 1) for y in (-0.14, 0.14)]
    tail = [shape("ball", (0, 0.2 + i * 0.03, 0.12), (0.04 - i * 0.002,) * 3, skin) for i in range(12)]
    stage(96, 52)
    cells = []
    for step in range(4):
        beat = math.tau * step / 4
        for thing in body:
            thing.delta_location.z = 0.018 * math.sin(beat)
        for i, paw in enumerate(paws):
            paw.delta_location.y = 0.08 * math.sin(beat + math.pi * (i % 2 + i // 2))
            paw.delta_location.z = max(0, 0.05 * math.cos(beat + math.pi * (i % 2 + i // 2)))
        for i, link in enumerate(tail):
            link.delta_location.z = 0.05 * math.sin(beat + i * 0.5) * i / 11
        cells.append(shoot())
    return sheet(cells, 14)


def monkey():
    reset()
    things = bring(source("monkey/**/monkey.FBX"))
    bpy.context.scene.frame_set(1)
    root = stand(things, tall=0.98)
    root.location.z += 0.06
    stage(170, 140, middle=0.1)
    cells = []
    for step in range(6):
        bpy.context.scene.frame_set(1 + step * 8)
        cells.append(shoot())
    return sheet(cells, 24)


def drone():
    cells = []
    for step in range(4):
        reset()
        lift = 0.02 * math.sin(math.tau * step / 4)
        shell, dark, blade = colour((92, 104, 140)), colour((44, 46, 64)), colour((200, 214, 236))
        eye, lamp = colour((60, 220, 255), 1.6), colour((255, 70, 90), 1.6)
        shape("box", (0, 0, 0.2 + lift), (0.34, 0.34, 0.24), colour(CARAMEL))
        shape("box", (0, 0, 0.2 + lift), (0.35, 0.08, 0.25), colour((250, 236, 206)))
        shape("ball", (0, 0, 0.5 + lift), (0.34, 0.4, 0.2), shell)
        shape("box", (0, 0, 0.44 + lift), (0.2, 0.26, 0.1), dark)
        shape("ball", (-0.13, -0.1, 0.49 + lift), (0.12, 0.14, 0.12), eye)
        shape("ball", (-0.1, 0.17, 0.54 + lift), (0.07, 0.07, 0.07), lamp)
        for x, y in ((-0.16, -0.32), (-0.16, 0.32), (0.2, -0.28), (0.2, 0.28)):
            shape("box", (x / 2, y / 2, 0.53 + lift), (0.05, abs(y), 0.04), dark)
            shape("rod", (x, y, 0.57 + lift), (0.07, 0.07, 0.12), dark)
            shape("box", (x, y, 0.64 + lift), (0.05, 0.3 if step % 2 else 0.2, 0.02), blade, (0, 0, 20))
        stage(110, 104)
        cells.append(shoot())
    return sheet(cells, 20)


def dropping():
    cells = []
    for landed in (False, True):
        reset()
        white, dark = colour((244, 244, 236)), colour((108, 112, 96))
        if landed:
            for x, y, size in ((0, 0, 0.17), (0.04, 0.1, 0.08), (-0.03, -0.11, 0.09), (0.08, -0.05, 0.06), (0.02, 0.16, 0.04)):
                shape("ball", (x, y, 0.012), (size, size, 0.03), white)
            shape("ball", (-0.01, 0.01, 0.03), (0.07, 0.07, 0.02), dark)
        else:
            shape("ball", (0, 0, 0.09), (0.07, 0.07, 0.12), white)
            shape("cone", (0, 0, 0.17), (0.045, 0.045, 0.09), white)
            shape("ball", (-0.03, 0, 0.09), (0.03, 0.03, 0.03), dark)
        stage(48, 32, pitch=34 if landed else 9)
        cells.append(shoot())
    return sheet(cells, 6)


SCENES = {
    "dropping": dropping,
    "popcorn_bucket": turned(bucket),
    "coconut": turned(coconut),
    "coffee": turned(coffee),
    "loot": turned(loot),
    "rat": rat,
    "monkey": monkey,
    "drone": drone,
}
