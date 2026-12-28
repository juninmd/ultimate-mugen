import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
EDGE = 0.66
SUN = (0.5, 0.30)


def city(u, v, image):
    depth = np.clip(v - EDGE, 1e-4, 1)
    z = 0.42 / (depth + 0.055)
    x = (u - 0.5) * W / H * z * 1.6
    far = np.clip(depth / 0.34, 0, 1)
    land = fbm(x * 0.8 + 20, z * 0.8 + 20, 14, 6)
    road = np.minimum(np.abs((x * 1.6) % 1 - 0.5), np.abs((z * 1.6) % 1 - 0.5))
    lamps = smooth(0.62, 0.74, fbm(x * 26, z * 26, 31, 4)) * smooth(0.40, 0.56, land)
    lines = smooth(0.07, 0.01, road) * smooth(0.42, 0.55, land)
    ground = ramp(far, [(0, rgb("6a2350")), (0.30, rgb("2c1238")), (1, rgb("140920"))])
    glow = (lamps * 1.25)[..., None] * lerp(rgb("ffb44a"), rgb("ff4a6a"), smooth(0.5, 0.6, fbm(x * 3, z * 3, 8, 3))) + (lines * 0.42)[..., None] * rgb("ff7a4a")
    return lerp(image, ground + glow * smooth(0.02, 0.14, depth)[..., None], smooth(-0.002, 0.004, v - EDGE - 0.012 * np.cos((u - 0.5) * 3) + 0.012))


def clouds(u, v, image):
    for k, (top, tall, seed, tone) in enumerate(((0.60, 0.10, 3, "a24a86"), (0.69, 0.12, 4, "7a3478"), (0.84, 0.16, 5, "4a2060"))):
        puff = fbm(u * (3.4 - k * 0.5) + seed * 9, v * 5 + seed, seed, 7, 0.58)
        under = fbm(u * (3.4 - k * 0.5) + seed * 9 + 0.03, v * 5 + seed - 0.10, seed, 7, 0.58)
        body = smooth(0.50, 0.62, puff - np.abs(v - top - 0.02) / tall * 0.24)
        lit = np.clip((puff - under) * 4 + 0.40, 0, 1) * (0.5 + 0.8 * np.exp(-(((u - 0.5) / 0.30) ** 2)))
        image = lerp(image, lerp(np.array(rgb(tone)) * 0.35, rgb("ffb0a0"), np.clip(lit, 0, 1)), body * (0.86 - 0.08 * k))
    return image


def paint(seat):
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    dx, dy = (u - SUN[0]) * W / H, v - SUN[1]
    r, angle = np.hypot(dx, dy), np.arctan2(dy, dx)
    image = ramp(v, [(0, rgb("0b0826")), (0.30, rgb("2a1050")), (0.52, rgb("8a2458")), (EDGE, rgb("ff7a52"))])
    warp = fbm(u * 3 + 5, v * 4 + 5, 61, 5)
    dust = fbm(u * 3.2 + warp * 1.6 + 9, v * 4.5 + warp * 2 + 9, 12, 7, 0.56)
    image = image + (smooth(0.46, 0.78, dust) * smooth(0.62, 0.1, v) * 0.55)[..., None] * rgb("d83a72")
    stars = smooth(0.855, 0.90, fbm(u * 330, v * 190, 5, 2)) * smooth(0.55, 0.1, v)
    image += (stars * 1.3)[..., None] * rgb("ffe6f0")
    halo = np.exp(-((r / 0.20) ** 2)) * 0.10 + np.exp(-((r / 0.60) ** 2)) * 0.34
    image += halo[..., None] * rgb("ff3a56")
    beams = smooth(0.30, 1.0, np.cos(angle * 12) * 0.5 + 0.5) * smooth(0.95, 0.15, r) * smooth(0.10, 0.22, r)
    image += (beams * 0.17)[..., None] * rgb("ff8a70")
    image = city(u, v, image)
    image = clouds(u, v, image)
    rush = smooth(0.66, 0.74, fbm(u * 150 + 7, v * 3.2, 91, 4)) * (0.35 + 0.65 * smooth(0.12, 0.5, np.abs(u - 0.5)))
    image += (rush * 0.10)[..., None] * rgb("ffd0dc")
    image = lerp(image, seat[..., :3] ** 2.2 * 1.18, seat[..., 3])
    image *= (1 - 0.40 * smooth(0.62, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.42) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.72)
    return np.clip(image * 1.08, 0, 1) ** (1 / 2.2)
