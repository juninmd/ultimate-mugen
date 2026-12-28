import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
MOUTH = (0.5, 0.13)
LAKE = 0.70


def falls(u, v, image):
    for x, wide, top, seed in ((0.075, 0.020, 0.20, 3), (0.185, 0.011, 0.30, 4), (0.335, 0.007, 0.34, 5), (0.690, 0.009, 0.32, 6), (0.835, 0.015, 0.26, 7), (0.945, 0.024, 0.16, 8)):
        sway = (fbm(v * 5 + seed, v * 0 + seed, seed, 3) - 0.5) * wide * 1.1
        spread = wide * (0.30 + 0.85 * smooth(top - 0.02, top + 0.06, v) * (0.7 + 0.45 * smooth(top, LAKE, v)))
        off = np.abs(u - x - sway) / spread
        inside = smooth(1.0, 0.72, off) * smooth(top, top + 0.05, v + (fbm(u * 90, u * 0 + seed, seed + 5, 3) - 0.5) * 0.05) * smooth(LAKE + 0.015, LAKE - 0.005, v)
        streak = fbm(u * 210 + seed, v * 7 + seed, seed + 30, 5)
        body = ramp(streak * 0.75 + (1 - off) * 0.35, [(0, rgb("7a1002")), (0.42, rgb("ff4a08")), (0.68, rgb("ffa42a")), (1, rgb("fff0a0"))])
        halo = np.exp(-(((u - x) / (wide * 4.5)) ** 2)) * smooth(top - 0.05, top + 0.12, v) * smooth(LAKE + 0.12, LAKE, v)
        image = image + (halo * 0.34)[..., None] * np.array([1.0, 0.26, 0.05])
        image = lerp(image, body * 1.5, inside)
    return image


def paint():
    y, x = np.mgrid[0:H, 0:W]
    u, v = x / W, y / H
    dx, dy = (u - MOUTH[0]) * W / H, v - MOUTH[1]
    r, angle = np.hypot(dx * 0.80, dy * 1.7), np.arctan2(dx * 0.80, dy * 1.7)
    warp = fbm(u * 5 + 3, v * 5 + 3, 61, 5)
    ribs = fbm(np.cos(angle) * 7 + 30, np.sin(angle) * 7 + 30 + r * 0.8, 12, 6, 0.6)
    ledges = fbm(angle * 1.5 + 9 + warp, r * 15 + warp * 2.6, 19, 6)
    near = fbm(angle * 1.5 + 9 + warp, r * 15 + warp * 2.6 + 0.20, 19, 6)
    lit = np.clip((ledges - near) * 5 + 0.45, 0, 1) * 0.6 + ribs * 0.5
    wall = lerp(ramp(r, [(0.15, rgb("3a1c4c")), (0.45, rgb("2b0f22")), (0.9, rgb("1c0712")), (1.4, rgb("100409"))]), ramp(r, [(0.15, rgb("b184d8")), (0.40, rgb("a03c3a")), (0.7, rgb("b8380f")), (1.2, rgb("7d1d08"))]), np.clip(lit, 0, 1) ** 1.7)
    glow = smooth(0.12, LAKE, v) ** 1.7
    wall = wall * (0.34 + 0.72 * glow)[..., None] + (glow * 0.16)[..., None] * np.array([1.0, 0.18, 0.03])
    veins = fbm(u * 9 + warp * 2, v * 9 + warp * 2, 47, 5, 0.55, True)
    wall += (smooth(0.86, 0.93, veins) * smooth(0.25, 0.6, v) * 0.9)[..., None] * np.array([1.0, 0.30, 0.05])
    edge = r + (fbm(np.cos(angle) * 4 + 9, np.sin(angle) * 4 + 9, 33, 5) - 0.5) * 0.13
    ash = fbm(dx * 3.2 + 40, dy * 6 + 40, 71, 7)
    sky = lerp(ramp(np.clip(r / 0.26, 0, 1), [(0, rgb("f6d8ff")), (0.45, rgb("9a5fd6")), (1, rgb("45217e"))]), rgb("1b0b2c"), smooth(0.46, 0.66, ash) * 0.85)
    image = lerp(wall, sky, smooth(0.262, 0.235, edge))
    image += (np.exp(-(((edge - 0.262) / 0.022) ** 2)) * 0.8)[..., None] * np.array([0.72, 0.42, 1.0])
    shaft = np.exp(-((dx / (0.10 + dy * 0.42)) ** 2)) * smooth(0.02, 0.2, dy) * smooth(0.72, 0.1, dy)
    image += (shaft * 0.16 * (0.6 + 0.8 * fbm(dx * 9 + 7, dy * 2 + 7, 81, 4)))[..., None] * np.array([0.70, 0.42, 1.0])
    image = falls(u, v, image * 0.92)
    depth = np.clip(v - LAKE, 1e-4, 1)
    px, pz = (u - 0.5) * W / H / (depth + 0.05) * 0.5, 0.50 / (depth + 0.05)
    flow = fbm(px + 90, pz * 2 + 90, 23, 7, 0.55)
    crust = smooth(0.50, 0.60, flow + 0.10 * smooth(0.0, 0.25, depth))
    lake = lerp(ramp(flow, [(0.2, rgb("ffe27a")), (0.42, rgb("ff8a1c")), (0.6, rgb("e03804")), (1, rgb("8a1402"))]) * 1.2, rgb("230a0c"), crust * 0.94) * 0.72
    shore = LAKE + (fbm(u * 11, u * 0 + 2, 27, 5) - 0.5) * 0.022
    image = lerp(image, lake, smooth(-0.002, 0.004, v - shore))
    image += (np.exp(-(((v - LAKE) / 0.05) ** 2)) * 0.34)[..., None] * np.array([1.0, 0.34, 0.07])
    smoke = fbm(u * 3 + 11, v * 6 + 11, 55, 6)
    image = lerp(image, rgb("230c1c"), smooth(0.56, 0.78, smoke) * smooth(0.62, 0.2, v) * 0.42)
    image *= (1 - 0.42 * smooth(0.62, 1.15, np.hypot((u - 0.5) * 1.75, (v - 0.45) * 1.3)))[..., None]
    image = image * (1 + image / 5) / (1 + image * 0.85)
    return np.clip(image * 1.12, 0, 1) ** (1 / 2.2)
