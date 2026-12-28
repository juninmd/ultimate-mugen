import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
HORIZON = 0.66
SUN = (0.5, 0.40, 0.20)


def sun(u, v, image):
    x, y = (u - SUN[0]) * W / H, v - SUN[1]
    far = np.hypot(x, y) / SUN[2]
    image = image + (np.exp(-np.clip(far - 1, 0, 9) * 1.6) * 0.62)[..., None] * rgb("ff9a7a")
    bands = 1 - 0.55 * smooth(0.35, 0.65, np.sin(v * 210)) * smooth(0.36, 0.56, v)
    face = lerp(rgb("ffdcb0"), rgb("ff7a8c"), np.clip((y / SUN[2] + 1) / 2, 0, 1))
    return lerp(image, face * 1.25 * bands[..., None], smooth(1.004, 0.990, far) * 0.92)


def hills(u, v, image):
    for k, (line, tall, seed, tone, mist) in enumerate(((0.60, 0.15, 5, "7a3a66", "e88a92"), (0.635, 0.11, 16, "42244e", "b45878"), (0.665, 0.07, 27, "1c1c3c", "6a3658"))):
        noise = fbm(u * (2.4 + k * 1.7) + seed, u * 0 + seed, seed, 6, 0.50)
        ridge = line - tall * (noise - 0.34) * 1.7 - 0.008 * fbm(u * 140 + seed, u * 0 + seed, seed, 3)
        fade = lerp(rgb(tone), rgb(mist), np.clip((v - ridge) * 6.5, 0, 1) * 0.7)
        image = lerp(image, fade, smooth(-0.001, 0.002, v - ridge))
    return image


def lake(u, v, image):
    depth = np.clip(v - HORIZON, 0, 1)
    ripple = (fbm(u * 5 / (depth + 0.10), v * 90, 9, 4) - 0.5) * 0.016 * (0.4 + depth * 6)
    rows = np.clip(((2 * HORIZON - v) * H).astype(int), 0, H - 1)
    columns = np.clip(((u + ripple) * W).astype(int), 0, W - 1)
    mirrored = image[rows, columns]
    tint = lerp(mirrored * 0.86, rgb("0e3a4c"), np.clip(depth * 2.2, 0, 0.74))
    glint = smooth(0.70, 0.82, fbm(u * 26, v * 230, 23, 3)) * np.exp(-(((u - 0.5) / (0.10 + depth)) ** 2))
    tint = tint + glint[..., None] * rgb("ffc8a8") * 0.8
    return lerp(image, tint, smooth(-0.001, 0.002, v - HORIZON))


def paint(lotus):
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    image = ramp(v, [(0, rgb("0c2c44")), (0.20, rgb("2a4a72")), (0.40, rgb("a0588c")), (0.56, rgb("f08a8c")), (HORIZON, rgb("ffc09a"))])
    stars = smooth(0.862, 0.905, fbm(u * 330, v * 190, 5, 2)) * smooth(0.34, 0.02, v)
    image += (stars * 0.9)[..., None] * rgb("e8f4ff")
    image = sun(u, v, image)
    cloud = smooth(0.52, 0.76, fbm(u * 2.8 + v * 1.4, v * 12 + 2, 41, 7, 0.56))
    image = lerp(image, lerp(rgb("5a3a78"), rgb("ffb0a0"), smooth(0.10, 0.52, v)), cloud * smooth(0.02, 0.25, v) * 0.55)
    image = hills(u, v, image)
    image = lerp(image, lotus[..., :3] ** 2.2 * 0.92, lotus[..., 3])
    image = lake(u, v, image)
    veil = smooth(0.46, 0.74, fbm(u * 2.6 + 4, v * 9 + 4, 44, 6, 0.58)) * np.exp(-(((v - HORIZON) / 0.045) ** 2))
    image = lerp(image, rgb("ffb8a8"), veil * 0.42)
    image *= (1 - 0.40 * smooth(0.60, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.44) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.72)
    return np.clip(image * 0.92, 0, 1) ** (1 / 2.2)
