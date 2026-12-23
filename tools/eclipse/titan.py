import math

import forge


def profile(stops, t):
    for (a, ra), (b, rb) in zip(stops, stops[1:]):
        if t <= b:
            k = (t - a) / (b - a)
            k = k * k * (3 - 2 * k)
            return ra + (rb - ra) * k
    return stops[-1][1]


ROBE = [(0.0, 2.9), (0.12, 2.35), (0.45, 1.75), (0.66, 1.55), (0.82, 1.9), (0.92, 1.65), (1.0, 0.55)]


def robe(cloth, height=8.6):
    def point(t, j):
        angle = j * math.tau
        fold = (1 - t) ** 0.7
        wave = math.sin(angle * 11 + 2.2 * math.sin(t * 5)) * 0.11 + math.sin(angle * 23 + t * 7) * 0.045
        r = profile(ROBE, t) * (1 + wave * fold)
        return (r * math.cos(angle) * 1.12, r * math.sin(angle) * 0.72, t * height)

    return forge.surface("robe", point, 60, 160, cloth)


def hood(cloth, void, eye):
    def shell(t, j):
        angle, tilt = j * math.tau, t * math.pi
        peak = max(0.0, 1 - t * 2.4) ** 2 * 0.75
        x = math.sin(tilt) * math.cos(angle) * 0.98
        y = math.sin(tilt) * math.sin(angle) * 1.05
        z = math.cos(tilt) * 1.28 + peak
        opening = math.exp(-((x / 0.62) ** 2) - ((z + 0.18) / 0.85) ** 2) if y < 0 else 0
        return (x, y + opening * 1.05, z + 9.25)

    parts = [forge.surface("hood", shell, 40, 64, cloth)]
    parts.append(forge.surface("void", lambda t, j: (0.66 * math.sin(t * math.pi) * math.cos(j * math.tau), -0.12 + 0.35 * math.sin(t * math.pi) * math.sin(j * math.tau), 9.1 + 0.92 * math.cos(t * math.pi)), 20, 30, void))
    for side in (-1, 1):
        parts.append(forge.box((side * 0.24, -0.62, 9.2), (0.27, 0.12, 0.055), eye, 0, (0, side * 0.42, 0)))
    return parts


def horns(bone):
    return [
        forge.tube(
            [(s * 0.62, 0, 9.9), (s * 1.35, 0, 10.15), (s * 2.0, -0.05, 10.9), (s * 1.85, -0.1, 11.9), (s * 1.35, -0.1, 12.5)],
            [0.30, 0.29, 0.23, 0.13, 0.015],
            bone,
        )
        for s in (-1, 1)
    ]


def armour(metal, cloth, gold):
    parts = []
    for s in (-1, 1):
        for k in range(3):
            def plate(t, j, k=k, s=s):
                angle, tilt = j * math.tau, t * math.pi * 0.56
                size = 1.05 + 0.16 * k
                return (s * (1.72 + 0.10 * k) + math.sin(tilt) * math.cos(angle) * size, math.sin(tilt) * math.sin(angle) * size, 7.75 - 0.42 * k + math.cos(tilt) * size * 0.78)

            parts.append(forge.surface("plate", plate, 16, 40, metal))
        for k in range(3):
            x = s * (1.45 + 0.55 * k)
            parts.append(forge.tube([(x, 0, 8.3 - 0.18 * k), (x + s * 0.16, 0, 8.9 - 0.16 * k), (x + s * 0.42, 0, 9.5 - 0.22 * k)], [0.17, 0.12, 0.01], gold))
        parts.append(forge.tube([(s * 1.9, -0.1, 7.5), (s * 2.35, -0.6, 6.1), (s * 1.6, -1.6, 5.35), (s * 0.35, -2.05, 5.55)], [0.62, 0.60, 0.50, 0.36], cloth))
        parts.append(forge.tube([(s * 1.35, -1.72, 5.38), (s * 0.7, -2.0, 5.5), (s * 0.18, -2.1, 5.62)], [0.42, 0.38, 0.30], metal))
    return parts


def sword(metal, gold, grip, length=7.4, width=0.62, chips=True):
    outline = []
    steps = 40
    for k in range(steps + 1):
        t = k / steps
        half = width * (1.0 - 0.22 * t) * min(1.0, (1 - t) * 6.5)
        if chips and k % 9 == 5:
            half *= 0.84
        outline.append((half, -t * length))
    verts, faces = [], []
    for half, z in outline:
        verts += [(-half, 0, z), (-half * 0.30, -0.15, z), (half * 0.30, -0.15, z), (half, 0, z), (half * 0.30, 0.15, z), (-half * 0.30, 0.15, z)]
    for k in range(steps):
        for j in range(6):
            a, b = k * 6 + j, k * 6 + (j + 1) % 6
            faces.append((a, b, b + 6, a + 6))
    parts = [forge.mesh("blade", verts, faces, metal)]
    parts.append(forge.tube([(-1.75, 0, 0.42), (-0.95, 0, 0.10), (0, 0, 0.02), (0.95, 0, 0.10), (1.75, 0, 0.42)], [0.06, 0.20, 0.27, 0.20, 0.06], gold))
    parts.append(forge.tube([(0, 0, 0.1), (0, 0, 1.0), (0, 0, 2.1)], [0.17, 0.19, 0.15], grip))
    parts.append(forge.surface("pommel", lambda t, j: (0.30 * math.sin(t * math.pi) * math.cos(j * math.tau), 0.30 * math.sin(t * math.pi) * math.sin(j * math.tau), 2.25 + 0.34 * math.cos(t * math.pi)), 8, 8, gold, False))
    return parts


def guardian(mats, location, scale=1.0, turn=0.0):
    parts = [robe(mats["cloth"]), *hood(mats["cloth"], mats["void"], mats["eye"]), *horns(mats["bone"]), *armour(mats["iron"], mats["cloth"], mats["gold"])]
    weapon = forge.group(sword(mats["steel"], mats["gold"], mats["grip"], 5.9, 0.60), (0, -2.15, 5.0))
    return forge.group([*parts, weapon], location, (0, 0, turn), scale)
