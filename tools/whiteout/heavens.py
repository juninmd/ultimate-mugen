import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
HORIZON = 0.70


def curtain(u, v, base, sway, seed, low, high):
    path = base + sway * np.sin(u * 5.2 + seed) + 0.06 * (fbm(u * 3 + seed, u * 0 + seed, seed, 4) - 0.5) * 2
    lift = (path - v) / 0.34
    fold = 0.35 + 0.95 * fbm(u * 26 + seed * 3, v * 0.8 + seed, seed + 1, 4) ** 1.5
    body = smooth(-0.03, 0.05, lift) * np.exp(-np.clip(lift, 0, 9) * 2.3) * fold
    tone = lerp(rgb(low), rgb(high), np.clip(lift * 1.25, 0, 1))
    return body[..., None] * tone


def peaks(u, v, image):
    for k, (line, tall, seed, tone, snow) in enumerate(((0.60, 0.20, 21, "10274a", "4c7ca8"), (0.67, 0.15, 33, "0c1e3c", "5c90b6"))):
        noise = fbm(u * (3.2 + k * 2) + seed, u * 0 + seed, seed, 6, 0.55)
        ridge = line - tall * (noise - 0.36) * 1.7 - 0.10 * np.abs(u - 0.5)
        shade = fbm(u * 24 + seed, (v - ridge) * 20 - u * 12, seed, 5)
        cap = smooth(0.42, 0.58, shade + 0.22 * (1 - np.clip((v - ridge) / 0.12, 0, 1)))
        image = lerp(image, lerp(rgb(tone), rgb(snow), cap * 0.75), smooth(-0.001, 0.002, v - ridge))
    return image


def glacier(u, v, image):
    depth = np.clip(v - HORIZON, 1e-4, 1)
    z = 0.42 / (depth + 0.05)
    x = (u - 0.5) * W / H * z * 1.5
    plates = np.abs(fbm(x * 1.4 + 9, z * 1.4 + 9, 17, 6) - 0.5)
    rift = smooth(0.022, 0.004, plates)
    tone = ramp(np.clip(depth / 0.3, 0, 1), [(0, rgb("40708f")), (0.35, rgb("23486c")), (1, rgb("0a1c36"))])
    ground = lerp(tone * (0.72 + 0.5 * fbm(x * 5, z * 5, 3, 5))[..., None], rgb("051226"), rift * 0.8)
    return lerp(image, ground, smooth(-0.002, 0.004, v - HORIZON))


def paint(palace):
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    image = ramp(v, [(0, rgb("050a1e")), (0.34, rgb("0e2148")), (0.58, rgb("16305c")), (HORIZON, rgb("2e5484"))])
    stars = smooth(0.855, 0.90, fbm(u * 330, v * 190, 5, 2)) * smooth(0.58, 0.1, v)
    image += (stars * 1.2)[..., None] * rgb("e6f4ff")
    image += curtain(u, v, 0.44, 0.07, 3, "3affb0", "7a4aff") * 1.25
    image += curtain(u, v, 0.30, 0.09, 8, "46ffd0", "c04aff") * 0.85
    image += curtain(1 - u, v, 0.52, 0.05, 14, "7affc4", "3a7aff") * 0.45
    image = peaks(u, v, image)
    image = glacier(u, v, image)
    halo = np.exp(-(((u - 0.5) / 0.30) ** 2) - ((v - 0.44) / 0.30) ** 2)
    image += (halo * 0.12)[..., None] * rgb("8ae0ff")
    image = lerp(image, palace[..., :3] ** 2.2 * 0.62, palace[..., 3])
    veil = smooth(0.48, 0.74, fbm(u * 2.6 + 4, v * 7 + 4, 44, 6, 0.58)) * np.exp(-(((v - HORIZON - 0.02) / 0.10) ** 2))
    image = lerp(image, rgb("54809f"), veil * 0.72)
    foot = smooth(0.40, 0.66, fbm(u * 3.4 + 11, v * 9 + 2, 52, 6, 0.58) + 0.16) * np.exp(-(((v - 0.812) / 0.050) ** 2)) * smooth(0.52, 0.30, np.abs(u - 0.5))
    image = lerp(image, rgb("6c9cba"), foot * 0.94)
    drift = smooth(0.70, 0.77, fbm(u * 40 + v * 18, v * 70 - u * 12, 71, 3)) * smooth(0.10, 0.5, v)
    image += (drift * 0.13)[..., None] * rgb("e6f6ff")
    image *= (1 - 0.42 * smooth(0.60, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.44) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.72)
    return np.clip(image * 1.05, 0, 1) ** (1 / 2.2)
