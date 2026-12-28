import math

import forge
import palette

DROP = -4.2


def link(center, size, material, turn):
    ring = [(size * 1.55 * math.cos(a), 0, size * math.sin(a)) for a in (k / 14 * math.tau for k in range(15))]
    item = forge.tube(ring, [size * 0.27] * 15, material)
    item.location, item.rotation_euler = center, turn
    return item


def chain(material, start, end, sag, size):
    long = math.dist(start, end)
    links = max(4, round(long / (size * 2.15)))
    for k in range(links):
        t = (k + 0.5) / links
        at = [a + (b - a) * t for a, b in zip(start, end)]
        at[2] -= sag * 4 * t * (1 - t)
        slope = math.atan2(end[2] - start[2] - sag * 4 * (1 - 2 * t), end[0] - start[0])
        link(at, size, material, (math.pi / 2 * (k % 2), -slope, 0))


def heart(path, width=1600, height=900):
    span = 66.0
    forge.reset(width, height, span, 0.0, (0, DROP), 56)
    forge.sun((0.10, 0.45, -0.90), (0.72, 0.45, 1.0), 5.2)
    forge.sun((-0.70, 0.35, 0.60), (1.0, 0.34, 0.08), 5.0)
    forge.sun((0.80, 0.35, 0.50), (1.0, 0.28, 0.06), 3.6)
    mats = palette.materials()

    def beat(t, j):
        tilt, angle = t * math.pi, j * math.tau
        x, y, z = math.sin(tilt) * math.cos(angle), math.sin(tilt) * math.sin(angle), math.cos(tilt)
        pinch = 1 - 0.36 * max(0.0, -z) ** 1.4
        notch = 0.36 * max(0.0, z) ** 2 * math.exp(-((x / 0.30) ** 2))
        return (5.3 * x * pinch * 1.08, 4.2 * y * pinch, 5.5 * (z - notch) - 0.5 * abs(x))

    forge.roughen(forge.surface("heart", beat, 90, 140, mats["crust"]), 0.75, 1.3, 0)
    for x, lean, tall, thick in ((-1.9, -0.9, 4.6, 1.25), (1.5, 0.8, 5.0, 1.45), (0.0, 0.2, 3.4, 0.9), (-3.5, -2.2, 3.0, 0.8), (3.6, 2.4, 2.8, 0.75)):
        pipe = forge.tube([(x, 0, 3.4), (x + lean * 0.4, 0.2, 5.0), (x + lean, 0.3, 4.6 + tall * 0.5), (x + lean * 1.5, 0.3, 4.4 + tall)], [thick * 1.25, thick, thick * 0.92, thick * 1.12], mats["crust"], 24)
        pipe.modifiers.clear()
        forge.box((x + lean * 1.5, 0.3, 4.5 + tall), (thick * 1.5, thick * 1.5, 0.3), mats["rune"])
    for start, end, sag in (((-35, -3.4, 12.0), (0.5, -4.4, 2.6), 2.4), ((0.5, -4.4, 2.6), (35, -3.4, 9.0), 2.2), ((-35, -3.9, -1.0), (0.0, -4.6, -1.8), 2.0), ((0.0, -4.6, -1.8), (35, -3.9, 1.5), 2.4), ((-20, 3.0, 17.0), (-3.0, 0.5, 3.0), 0.9), ((3.0, 0.5, 3.0), (21, 3.0, 17.0), 0.9)):
        chain(mats["iron"], start, end, sag, 0.62)
    forge.render(path)
