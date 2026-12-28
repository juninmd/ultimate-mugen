import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
EYE = (0.5, 0.27)
SQUASH = 1.9


def wall(dx, dy, r, angle, seed, pull):
    twist = angle + pull * np.log(r + 0.06)
    bend = fbm(dx * 2.4 + 50, dy * 3.6 + 50, seed, 5) * 1.7
    bands = fbm(np.cos(twist) * 2.3 + 40 + bend, np.sin(twist) * 2.3 + 40 - bend, seed + 7, 7)
    rolls = fbm(dx * 3.6 + 13 + bands * 2.2, dy * 7.0 + 13 - bands * 2.2, seed + 21, 7)
    return bands * 0.58 + rolls * 0.42


def bolt(image, u, v, start, end, seed, power):
    dice = np.random.default_rng(seed)
    points = [np.array(start), np.array(end)]
    for step in range(6):
        points = [p for a, b in zip(points, points[1:]) for p in (a, (a + b) / 2 + dice.normal(0, 0.040 / 1.75**step, 2) * (1, 0.35))] + [points[-1]]
    near = np.full(u.shape, 9.0)
    for a, b in zip(points, points[1:]):
        span = b - a
        along = np.clip(((u - a[0]) * span[0] + (v - a[1]) * span[1]) / max(span @ span, 1e-9), 0, 1)
        near = np.minimum(near, np.hypot((u - a[0] - along * span[0]) * W / H, v - a[1] - along * span[1]))
    light = np.exp(-near * 900) * 2.4 + np.exp(-near * 110) * 0.30 + np.exp(-near * 16) * 0.13
    return image + (light * power)[..., None] * np.array([0.62, 1.0, 0.98])


def paint():
    v, u = np.mgrid[0:H, 0:W]
    dx, dy = (u / W - EYE[0]) * W / H, v / H - EYE[1]
    r, angle = np.hypot(dx, dy * SQUASH), np.arctan2(dy * SQUASH, dx)
    clouds = wall(dx, dy, r, angle, 11, 2.4)
    shifted = wall(dx * 0.96, dy * 0.96 + 0.006, r * 0.96, angle, 11, 2.4)
    relief = np.clip((clouds - shifted) * 10 + 0.45, 0, 1)
    dark = ramp(r, [(0, rgb("5f8f96")), (0.22, rgb("27515e")), (0.55, rgb("12283a")), (1.1, rgb("080f1c"))])
    lit = ramp(r, [(0, rgb("f4ffff")), (0.20, rgb("b7ebe6")), (0.45, rgb("5fa3a6")), (0.8, rgb("2f5a70")), (1.2, rgb("182c44"))])
    image = lerp(dark, lit, relief**1.25)
    rim = np.exp(-((r - 0.215) / 0.045) ** 2) * smooth(0.40, 0.66, clouds)
    image += rim[..., None] * np.array([0.55, 0.78, 0.74])
    hole = smooth(0.225, 0.13, r + (clouds - 0.5) * 0.16)
    high = ramp(np.clip(r / 0.22, 0, 1), [(0, rgb("fffbe6")), (0.35, rgb("d9f7ef")), (1, rgb("78bcc4"))])
    image = lerp(image, high, hole)
    shafts = fbm(np.cos(angle) * 6 + 60, np.sin(angle) * 6 + 60, 41, 4, 0.6)
    image += (np.clip((shafts - 0.42) * 2.6, 0, 1) * np.exp(-r * 2.6) * smooth(0.0, 0.25, dy) * 0.5)[..., None] * np.array([0.72, 1.0, 0.95])
    across, down = u / W, v / H
    image = bolt(image, across, down, (0.13, 0.24), (0.20, 0.74), 5, 0.9)
    image = bolt(image, across, down, (0.17, 0.46), (0.09, 0.66), 6, 0.5)
    image = bolt(image, across, down, (0.86, 0.20), (0.79, 0.72), 9, 0.8)
    horizon = 0.70
    depth = np.clip(down - horizon, 1e-4, 1)
    px, pz = dx / (depth + 0.05) * 0.55, 0.62 / (depth + 0.05)
    sea = fbm(px + 90, pz * 2.1 + 90, 71, 7, 0.55)
    ahead = fbm(px + 90, pz * 2.1 + 90.12, 71, 7, 0.55)
    crest = np.clip((sea - ahead) * 7 + 0.45, 0, 1)
    billow = lerp(ramp(depth / 0.3, [(0, rgb("3b6d78")), (0.3, rgb("173343")), (1, rgb("070d18"))]), ramp(depth / 0.3, [(0, rgb("a9dcd8")), (0.3, rgb("447f8a")), (1, rgb("16303f"))]), crest**1.4)
    edge = horizon + (fbm(across * 9, across * 0 + 4, 23, 5) - 0.5) * 0.05
    image = lerp(image, billow, smooth(-0.004, 0.012, down - edge))
    image *= (1 - 0.34 * smooth(0.55, 1.1, np.hypot(dx * 0.95, (down - 0.4) * 1.2)))[..., None]
    image = image * (1 + image / 4) / (1 + image)
    return np.clip(image * 1.16, 0, 1) ** (1 / 2.2)
