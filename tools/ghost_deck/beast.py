import math

import forge
import palette


def arm(mats, path, thick, side=1, suckers=15, steps=30):
    at = [path(k / (steps - 1)) for k in range(steps)]
    girth = lambda t: thick * (1 - t) ** 0.75 + thick * 0.07
    parts = [forge.tube(at, [girth(k / (steps - 1)) for k in range(steps)], mats["skin"], 28)]
    for k in range(suckers):
        t = 0.05 + 0.90 * k / (suckers - 1)
        (x, y, z), (a, _, c) = path(t), path(min(1.0, t + 0.02))
        long = math.hypot(a - x, c - z) or 1.0
        nx, nz = -(c - z) / long * side, (a - x) / long * side
        r = girth(t)
        spot = (x + nx * r * 0.66, y - r * 0.70, z + nz * r * 0.66)
        turn = (math.pi / 2, math.atan2(-nz, nx), 0)
        parts.append(disc(mats["belly"], spot, r * 0.40, turn))
        parts.append(disc(mats["skin"], (spot[0] + nx * r * 0.05, spot[1] - r * 0.16, spot[2] + nz * r * 0.05), r * 0.17, turn))
    return parts


def disc(material, center, size, turn):
    def point(t, j):
        tilt, angle = t * math.pi, j * math.tau
        return (size * math.sin(tilt) * math.cos(angle), size * math.sin(tilt) * math.sin(angle), size * 0.62 * math.cos(tilt))

    item = forge.surface("disc", point, 10, 16, material)
    item.location, item.rotation_euler = center, turn
    return item


def curl(x, y, tall, sway, hook, turns=1.0):
    def path(t):
        bend = hook * max(0.0, t - 0.55) / 0.45
        angle = bend * bend * turns * math.pi
        radius = abs(hook) * 1.25
        rise = tall * min(t, 0.55) / 0.55
        x0 = x + sway * math.sin(min(t, 0.55) / 0.55 * math.pi * 0.9)
        if t <= 0.55:
            return (x0, y, rise)
        way = 1 if hook > 0 else -1
        spin = (t - 0.55) / 0.45 * turns * math.pi * 1.35
        shrink = radius * (1 - 0.45 * (t - 0.55) / 0.45)
        return (x0 + way * (radius - shrink * math.cos(spin)), y, rise + shrink * math.sin(spin))

    return path


def kraken(path, width=1600, height=900):
    forge.reset(width, height, 66.0, 0.0, (0, 0), 56)
    forge.sun((0.15, 0.40, -0.90), (0.70, 0.92, 1.0), 5.0)
    forge.sun((-0.85, 0.30, 0.10), palette.GHOST, 4.4)
    forge.sun((0.85, 0.30, 0.10), (0.35, 0.45, 1.0), 4.0)
    mats = palette.materials()

    def dome(t, j):
        tilt, angle = t * math.pi * 0.62, j * math.tau
        x, y, z = math.sin(tilt) * math.cos(angle), math.sin(tilt) * math.sin(angle), math.cos(tilt)
        crest = 1 + 0.30 * max(0.0, z) ** 3
        return (8.4 * x * (1 + 0.18 * max(0.0, -z)), 6.4 * y, 10.4 * z * crest - 3.0)

    forge.roughen(forge.surface("dome", dome, 80, 120, mats["skin"]), 1.0, 2.2, 0)
    for s in (-1, 1):
        lid = disc(mats["skin"], (s * 4.2, -4.6, 0.4), 2.5, (math.pi / 2, s * 0.35, 0))
        forge.roughen(lid, 0.3, 0.9, 1)
        eye = disc(mats["amber"], (s * 4.1, -5.9, 0.0), 1.45, (math.pi / 2, 0, 0))
        eye.scale = (1.15, 0.80, 1.0)
        disc(mats["pupil"], (s * 3.9, -7.0, 0.0), 0.80, (math.pi / 2, 0, 0)).scale = (0.26, 1.30, 1.0)
        forge.tube([(s * 1.0, -6.4, -0.1), (s * 3.4, -7.2, 1.3), (s * 7.4, -5.4, 2.5)], [0.55, 1.15, 0.45], mats["skin"], 20)
        for k in range(4):
            disc(mats["belly"], (s * (1.0 + k * 1.3), -4.6 + k * 0.25, 5.6 - k * 0.9), 0.55 - 0.07 * k, (math.pi / 2, 0, 0))
    for k in range(11):
        side = (k - 5) / 5
        x, wag = side * 6.4, (1 if k % 2 else -1) * 0.7
        near = -7.0 + 2.2 * side * side + 0.5 * (k % 2)
        forge.tube([(x * 0.62, near + 0.9, -1.6), (x * 0.80 + wag, near, -4.2), (x * 1.0 - wag, near - 0.3, -7.2), (x * 1.25 + wag, near, -11.0)], [1.05, 0.92, 0.70, 0.45], mats["skin"], 20)
    for x, tall, sway, hook in ((-24, 15, 2.6, -2.4), (-14.5, 9, -1.8, 2.0), (14.0, 10, 2.0, -2.1), (24.5, 16, -2.6, 2.5)):
        way = 1 if hook > 0 else -1
        forge.group(arm(mats, curl(x, 1.0, tall, sway, hook, 1.15), 1.9, -way, 17), (0, 0, -11))
    forge.render(path)
