import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
HORIZON = 0.78
HEART = (0.5, 0.40)


def aura(u, v, image):
    x, y = (u - HEART[0]) * W / H, v - HEART[1]
    far = np.hypot(x, y)
    image = image + np.exp(-far * 2.6)[..., None] * rgb("7a3a86") * 0.9
    return image + np.exp(-((far - 0.42) / 0.10) ** 2)[..., None] * rgb("4a3a9a") * 0.35


def stream(u, v, image):
    x, y = (u - HEART[0]) * W / H, v - HEART[1]
    far, angle = np.hypot(x, y * 1.25), np.arctan2(y * 1.25, x)
    swirl = angle * 2 + np.log(far + 0.06) * 4.2
    flow = fbm(np.cos(swirl) * 2.6 + 5, np.sin(swirl) * 2.6 + far * 6, 31, 6)
    flecks = smooth(0.70, 0.80, fbm(np.cos(swirl) * 22 + 25, np.sin(swirl) * 22 + far * 60, 77, 3))
    mask = smooth(0.24, 0.50, far) * smooth(1.25, 0.60, far)
    image = lerp(image, rgb("e07ab0"), smooth(0.48, 0.74, flow) * mask * 0.40)
    return image + (flecks * mask)[..., None] * rgb("ffc8e0") * 0.8


def hills(u, v, image):
    for k, (line, tall, seed, tone) in enumerate(((0.72, 0.16, 5, "1c2a5a"), (0.77, 0.10, 17, "0f1a3c"))):
        noise = fbm(u * (2.6 + k * 1.7) + seed, u * 0 + seed, seed, 6, 0.52)
        ridge = line - tall * (noise - 0.34) * 1.6 - 0.010 * fbm(u * 150 + seed, u * 0 + seed, seed, 3)
        fade = lerp(rgb(tone), rgb("6a4a8a"), np.clip((v - ridge) * 4.0, 0, 1) * 0.6)
        image = lerp(image, fade, smooth(-0.001, 0.002, v - ridge))
    return image


def paint(elder):
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    image = ramp(v, [(0, rgb("050a20")), (0.32, rgb("0e1c48")), (0.60, rgb("2a3272")), (0.80, rgb("5a4a8c"))])
    stars = smooth(0.855, 0.90, fbm(u * 330, v * 190, 5, 2)) * smooth(0.66, 0.1, v)
    image += (stars * 1.1)[..., None] * rgb("d8e4ff")
    image = aura(u, v, image)
    image = stream(u, v, image)
    image = hills(u, v, image)
    image = lerp(image, elder[..., :3] ** 2.2 * 1.0, elder[..., 3])
    veil = smooth(0.42, 0.72, fbm(u * 2.6 + 4, v * 8 + 4, 44, 6, 0.58)) * np.exp(-(((v - HORIZON) / 0.08) ** 2))
    image = lerp(image, rgb("b878b8"), veil * 0.52)
    image = lerp(image, rgb("121838"), smooth(0.80, 0.98, v) * 0.7)
    image *= (1 - 0.44 * smooth(0.58, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.46) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.72)
    return np.clip(image * 1.04, 0, 1) ** (1 / 2.2)
