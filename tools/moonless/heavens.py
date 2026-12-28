import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
HORIZON = 0.74
MOON = (0.5, 0.30, 0.225)


def moon(u, v, image):
    x, y = (u - MOON[0]) * W / H, v - MOON[1]
    far = np.hypot(x, y) / MOON[2]
    angle = np.arctan2(y, x)
    rays = 0.45 + 1.1 * fbm(np.cos(angle) * 5 + 5, np.sin(angle) * 5 + 5, 12, 5) ** 1.6
    halo = np.exp(-np.clip(far - 1, 0, 9) * 3.4) * rays
    rim = np.exp(-np.clip(far - 1, 0, 9) * 34)
    image = image + halo[..., None] * rgb("8a5cff") * 1.25
    image = image + (np.exp(-np.clip(far - 1, 0, 9) * 1.5) * 0.30)[..., None] * rgb("d8305a")
    image = image + rim[..., None] * rgb("efe6ff") * 2.4
    face = fbm(x * 9 + 3, y * 9 + 3, 31, 6)
    disc = rgb("05030c") + (smooth(0.46, 0.72, face) * smooth(1.0, 0.72, far))[..., None] * rgb("1c1236") * 0.6
    return lerp(image, disc, smooth(1.004, 0.992, far))


def hills(u, v, image):
    for k, (line, tall, seed, tone) in enumerate(((0.66, 0.17, 5, "241042"), (0.71, 0.13, 16, "150a2c"), (0.755, 0.09, 27, "0c061c"))):
        noise = fbm(u * (2.6 + k * 1.7) + seed, u * 0 + seed, seed, 6, 0.52)
        trees = 0.012 * fbm(u * 150 + seed, u * 0 + seed, seed, 3)
        ridge = line - tall * (noise - 0.34) * 1.6 - trees
        fade = lerp(rgb(tone), rgb("52204e"), np.clip((v - ridge) * 3.2, 0, 1) * (0.75 - 0.2 * k))
        image = lerp(image, fade, smooth(-0.001, 0.002, v - ridge))
    return image


def paint(gate):
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    image = ramp(v, [(0, rgb("060414")), (0.30, rgb("120a2e")), (0.56, rgb("341340")), (0.70, rgb("7a1c3c")), (0.78, rgb("541430"))])
    stars = smooth(0.855, 0.90, fbm(u * 330, v * 190, 5, 2)) * smooth(0.62, 0.1, v)
    image += (stars * 1.1)[..., None] * rgb("d8ccff")
    image = moon(u, v, image)
    cloud = smooth(0.50, 0.78, fbm(u * 3.0 + v * 1.2, v * 11 + 2, 41, 7, 0.56))
    lit = np.exp(-(((u - 0.5) / 0.24) ** 2) - ((v - MOON[1]) / 0.26) ** 2)
    image = lerp(image, lerp(rgb("150a2a"), rgb("9a6ad8"), np.clip(lit * 1.1, 0, 1)), cloud * smooth(0.05, 0.35, v) * 0.55)
    image = hills(u, v, image)
    image = lerp(image, gate[..., :3] ** 2.2 * 0.95, gate[..., 3])
    veil = smooth(0.46, 0.74, fbm(u * 2.6 + 4, v * 8 + 4, 44, 6, 0.58)) * np.exp(-(((v - HORIZON - 0.03) / 0.085) ** 2))
    image = lerp(image, rgb("6a2c5e"), veil * 0.62)
    foot = smooth(0.38, 0.66, fbm(u * 3.4 + 11, v * 9 + 2, 52, 6, 0.58) + 0.18) * smooth(0.745, 0.835, v)
    image = lerp(image, rgb("2c1440"), foot * 0.95)
    image *= (1 - 0.46 * smooth(0.58, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.42) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.72)
    return np.clip(image * 1.08, 0, 1) ** (1 / 2.2)
