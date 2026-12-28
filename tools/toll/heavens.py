import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
HORIZON = 0.80
SUN = (0.5, 0.62)


def rays(u, v, image):
    x, y = (u - SUN[0]) * W / H, v - SUN[1]
    far, angle = np.hypot(x, y), np.arctan2(y, x)
    fan = fbm(np.cos(angle) * 4 + 5, np.sin(angle) * 4 + 5, 12, 5)
    image = image + (np.exp(-far * 2.3) * (0.45 + 1.3 * smooth(0.40, 0.70, fan)))[..., None] * rgb("ffb04a") * 0.95
    return image + np.exp(-far * 6.5)[..., None] * rgb("fff0c0") * 0.9


def clouds(u, v, image):
    x, y = (u - SUN[0]) * W / H, v - SUN[1]
    lit = np.exp(-np.hypot(x, y) * 1.7)
    for seed, wide, low, high, share in ((41, 2.2, 0.50, 0.72, 0.85), (63, 4.6, 0.54, 0.74, 0.65)):
        body = fbm(u * wide + v * 1.5 + seed, v * wide * 3.4 + 2, seed, 7, 0.56)
        above = fbm(u * wide + v * 1.5 + seed, (v + 0.014) * wide * 3.4 + 2, seed, 7, 0.56)
        mask = smooth(low, high, body) * smooth(0.0, 0.10, v) * smooth(0.80, 0.62, v)
        rim = np.clip((body - above) * 9 + 0.35, 0, 1)
        shade = lerp(rgb("30283e"), rgb("8a4a3c"), np.clip(lit * 1.5, 0, 1))
        glow = lerp(rgb("7a6a80"), rgb("ffc266"), np.clip(lit * 1.9, 0, 1))
        image = lerp(image, lerp(shade, glow, rim), mask * share)
    return image


def peaks(u, v, image):
    for k, (line, tall, seed, tone, mist) in enumerate(((0.70, 0.24, 5, "7c5a5a", "e8a864"), (0.76, 0.17, 17, "46384a", "b87a50"), (0.80, 0.10, 29, "231c28", "6a4636"))):
        noise = fbm(u * (2.2 + k * 1.6) + seed, u * 0 + seed, seed, 7, 0.55)
        ridge = line - tall * (noise - 0.32) * 1.8
        fade = lerp(rgb(tone), rgb(mist), np.clip((v - ridge) * 4.6, 0, 1) * 0.75)
        snow = smooth(0.62 - 0.10 * k, 0.50 - 0.10 * k, v) * smooth(0.42, 0.62, fbm(u * 18 + seed, v * 34, seed + 3, 5)) * (0.8 - 0.3 * k)
        fade = lerp(fade, rgb("fff0dc"), snow * 0.8)
        image = lerp(image, fade, smooth(-0.001, 0.002, v - ridge))
    return image


def paint(belfry):
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    image = ramp(v, [(0, rgb("16283e")), (0.22, rgb("3a5262")), (0.42, rgb("9a7f66")), (0.60, rgb("f0a850")), (0.78, rgb("ffcb7a"))])
    image = rays(u, v, image)
    image = clouds(u, v, image)
    image = peaks(u, v, image)
    warm = belfry[..., :3] ** 2.2
    image = lerp(image, lerp(warm * 0.90, rgb("e89a50"), 0.10 + 0.18 * smooth(0.55, 0.85, v)), belfry[..., 3])
    veil = smooth(0.40, 0.72, fbm(u * 2.6 + 4, v * 8 + 4, 44, 6, 0.58)) * np.exp(-(((v - HORIZON) / 0.075) ** 2))
    image = lerp(image, rgb("ffc88a"), veil * 0.60)
    image = lerp(image, rgb("4a3026"), smooth(0.80, 0.98, v) * 0.75)
    image *= (1 - 0.44 * smooth(0.58, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.50) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.72)
    return np.clip(image * 0.90, 0, 1) ** (1 / 2.2)
