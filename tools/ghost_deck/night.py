import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
MOON = (0.5, 0.23)
SEA = 0.64


def paint(beast):
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    dx, dy = (u - MOON[0]) * W / H, v - MOON[1]
    r = np.hypot(dx, dy)
    warp = fbm(u * 3 + 5, v * 5 + 5, 61, 5)
    cloud = fbm(u * 4 + warp * 1.4 + 20, v * 9 + warp * 1.8 + 20, 12, 7, 0.56)
    under = fbm(u * 4 + warp * 1.4 + 20.05, v * 9 + warp * 1.8 + 19.7, 12, 7, 0.56)
    lit = np.clip((cloud - under) * 4 + 0.35, 0, 1)
    air = ramp(v, [(0, rgb("081a2c")), (0.35, rgb("0f3a4c")), (0.64, rgb("2f7f78"))])
    moon = smooth(0.150, 0.146, r)
    face = ramp(fbm(dx * 9 + 7, dy * 9 + 7, 33, 5), [(0.3, rgb("9fd8c4")), (0.7, rgb("f0fff2"))])
    halo = np.exp(-((r / 0.26) ** 2)) * 0.62 + np.exp(-((r / 0.62) ** 2)) * 0.30
    image = air * 0.60 + 0.85 * halo[..., None] * np.array([0.30, 0.85, 0.70])
    image = lerp(image, face * 1.25, moon)
    veil = smooth(0.44, 0.62, cloud) * smooth(0.70, 0.50, v)
    body = lerp(ramp(v, [(0, rgb("050d1a")), (0.6, rgb("12323e"))]), rgb("7fd6c0"), lit * (0.20 + 0.75 * np.exp(-((r / 0.34) ** 2))))
    image = lerp(image, body, veil * (0.93 - 0.50 * moon))
    rain = smooth(0.62, 0.70, fbm((u + v * 0.22) * 130, v * 5, 91, 4)) * smooth(0.05, 0.3, v) * smooth(0.68, 0.55, v)
    image += (rain * 0.05)[..., None] * np.array([0.5, 1.0, 0.9])
    image = lerp(image, beast[..., :3] ** 2.2 * 1.25, beast[..., 3] * smooth(0.0, 0.10, v))
    image = sea(u, v, dx, image)
    image *= (1 - 0.45 * smooth(0.60, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.42) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.85)
    return np.clip(image * 1.10, 0, 1) ** (1 / 2.2)


def sea(u, v, dx, image):
    for k, (top, tall, wide, seed) in enumerate(((0.0, 0.020, 14, 3), (0.055, 0.045, 7, 4), (0.140, 0.075, 4, 5))):
        crest = np.abs(np.sin(u * wide * 3.1 + seed * 1.7 + 0.7 * np.sin(u * wide + seed))) ** 1.6
        ridge = SEA + top - tall * crest * (0.55 + 0.6 * fbm(u * 5 + seed, u * 0 + 1, seed, 3))
        inside = smooth(-0.001, 0.003, v - ridge)
        depth = np.clip((v - ridge) / 0.12, 0, 1)
        grain = fbm(u * 26 + seed, v * 80 + seed, 40 + k, 5)
        water = lerp(ramp(depth, [(0, rgb("3f9a8e")), (0.25, rgb("155060")), (1, rgb("061826"))]), rgb("a4f4dc"), smooth(0.60, 0.74, grain) * (0.30 - 0.07 * k))
        glint = np.exp(-((dx / (0.10 + depth * 0.25)) ** 2)) * smooth(0.46, 0.62, grain) * (0.55 - 0.15 * k)
        foam = smooth(0.016, 0.002, v - ridge) * smooth(0.45, 0.62, fbm(u * 60 + seed, v * 60, 70 + k, 4) + crest * 0.18)
        water = water + glint[..., None] * np.array([0.60, 1.0, 0.85])
        image = lerp(image, lerp(water, rgb("e4fff4"), foam * 0.9), inside)
    return image
