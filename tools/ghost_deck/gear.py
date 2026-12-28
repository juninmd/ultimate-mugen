import math

import beast
import forge
import palette
import ship


def view(wide, tall, scale, center):
    forge.reset(wide, tall, scale, 0.06, center, 64)
    palette.night_light(5.0, 2.8, 1.4)
    return palette.materials()


def cannon(path):
    mats = view(720, 420, 12.0, (0.4, 2.7))
    barrel = [(-3.3, 0.55), (-3.0, 1.02), (-2.2, 1.16), (-1.9, 1.02), (-0.6, 0.96), (-0.4, 1.10), (-0.1, 0.92), (2.4, 0.74), (2.6, 0.90), (3.0, 1.12), (3.6, 1.16), (3.8, 0.96), (3.8, 0.62), (2.6, 0.56)]

    def tube(t, j):
        spot = t * (len(barrel) - 1)
        k = min(len(barrel) - 2, int(spot))
        (x0, r0), (x1, r1) = barrel[k], barrel[k + 1]
        blend = spot - k
        x, r = x0 + (x1 - x0) * blend, r0 + (r1 - r0) * blend
        return (x, r * math.cos(j * math.tau), r * math.sin(j * math.tau))

    gun = [forge.surface("gun", tube, 66, 48, mats["iron"]), beast.disc(mats["iron"], (-3.6, 0, 0), 0.62, (0, 0, 0)), beast.disc(mats["pupil"], (3.5, 0, 0), 0.60, (0, math.pi / 2, 0))]
    for x, r in ((-2.05, 1.14), (-0.42, 1.08), (3.3, 1.18)):
        gun.append(ship.ring(mats["gold"], (x, 0, 0), r, 0.13, (0, 0, math.pi / 2)))
    gun.append(forge.tube([(-2.4, 0, 1.1), (-2.5, 0, 1.6), (-2.9, 0, 1.9)], [0.10, 0.09, 0.07], mats["rope"]))
    for s in (-1, 1):
        x = -1.2
        gun.append(beast.disc(mats["gold"], (x, -1.0, 0.1), 0.42, (0, 0, 0)))
    forge.group(gun, (0.5, 0, 3.35), (0, -0.20, 0))
    for y in (-1.25, 1.25):
        for k, (long, z) in enumerate(((6.2, 1.05), (4.9, 1.75), (3.2, 2.42))):
            forge.roughen(forge.box((-0.9 - k * 0.42, y, z), (long, 0.44, 0.68), mats["plank"][k % 3], 0.08), 0.07, 0.5, 3)
        for x in (-3.0, 1.2):
            def wheel(t, j):
                r = (0.0, 0.95, 0.95, 0.0)[round(t * 3)]
                return (r * math.cos(j * math.tau), (t - 0.5) * 0.5, r * math.sin(j * math.tau))

            forge.surface("wheel", wheel, 4, 30, mats["mast"], False).location = (x, y * 1.32, 0.95)
            ship.ring(mats["iron"], (x, y * 1.32 - 0.28, 0.95), 0.84, 0.10)
            beast.disc(mats["gold"], (x, y * 1.32 - 0.30, 0.95), 0.26, (0, 0, 0))
    forge.render(path)


def tentacle(path):
    mats = view(420, 700, 17.5, (0.0, 8.0))

    def way(t):
        return (2.3 * math.sin(t * 2.5) - 0.9 * t, 0, 15.4 * math.sin(t * math.pi * 0.56) / math.sin(math.pi * 0.56))

    beast.arm(mats, way, 1.9, 1, 17, 34)
    forge.render(path)


def boom(path):
    mats = view(720, 300, 14.0, (0.0, 0.0))
    forge.tube([(-6.4, 0, 0.3), (0, 0, 0.0), (6.4, 0, -0.3)], [0.46, 0.66, 0.40], mats["mast"], 24)
    for x in (-4.8, -1.6, 1.6, 4.6):
        ship.ring(mats["iron"], (x, 0, -0.045 * x), 0.68, 0.13, (0, 0, math.pi / 2))
    ends = [(k * 37 % 11) / 11 for k in range(15)]

    def rag(t, j):
        spot = j * 14
        low = ends[int(spot)] * (1 - spot % 1) + ends[min(14, int(spot) + 1)] * (spot % 1)
        return ((j - 0.5) * 11.4 - t * 1.3, -0.45 + 0.35 * math.sin(j * 30 + t * 3), -0.3 - t * 2.3 * (0.25 + 0.75 * low))

    forge.surface("rag", rag, 14, 90, mats["sail"], True, False)
    for s, z in ((-6.5, 0.3), (6.5, -0.3)):
        beast.disc(mats["gold"], (s, 0, z), 0.62, (0, 0, 0))
    ship.ring(mats["iron"], (-5.6, 0, 1.35), 0.55, 0.13)
    ship.ring(mats["iron"], (5.4, 0, 0.75), 0.55, 0.13)
    forge.render(path)
