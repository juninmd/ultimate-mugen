import numpy as np

from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1280, 720
CORE = (0.5, 0.30)


def paint():
    v, u = np.mgrid[0:H, 0:W]
    dx, dy = (u / W - CORE[0]) * W / H, v / H - CORE[1]
    r, angle = np.hypot(dx, dy * 1.7), np.arctan2(dy * 1.7, dx)
    twist = angle + 2.1 * np.log(r + 0.08)
    bend = fbm(dx * 2.2 + 30, dy * 3.0 + 30, 7, 5) * 1.8
    arms = fbm(np.cos(twist) * 1.8 + 40 + bend, np.sin(twist) * 1.8 + 40 - bend, 19, 7)
    veil = fbm(dx * 2.6 + 11 + arms * 2.0, dy * 5.2 + 11 - arms * 2.0, 37, 7)
    hue = fbm(dx * 1.3 + 80, dy * 1.6 + 80 + arms, 53, 4)
    base = ramp(r, [(0, rgb("4a2f9a")), (0.25, rgb("2a1a6e")), (0.6, rgb("150f44")), (1, rgb("080720"))])
    warm = ramp(r, [(0, rgb("ffe9ff")), (0.14, rgb("ff8ee6")), (0.38, rgb("b43ad0")), (0.8, rgb("4a1f8c")), (1, rgb("241254"))])
    cold = ramp(r, [(0, rgb("eaffff")), (0.14, rgb("7cf0ff")), (0.38, rgb("2f8ce6")), (0.8, rgb("20409c")), (1, rgb("101c54"))])
    cloud = lerp(warm, cold, smooth(0.44, 0.58, hue))
    density = smooth(0.43, 0.68, arms * 0.45 + veil * 0.55)
    image = lerp(base, cloud, density * 0.80)
    filament = fbm(dx * 3.4 + 60 + bend, dy * 6.5 + 60 - bend, 71, 7, 0.55, ridged=True)
    image += (smooth(0.80, 0.97, filament) * np.exp(-r * 1.5) * 0.55)[..., None] * np.array([0.55, 0.85, 1.0])
    image += (np.exp(-r * 7.5) * 0.95)[..., None] * np.array([0.95, 0.80, 1.0])
    dice = np.random.default_rng(8)
    dots = dice.random((H, W))
    image += ((dots > 0.9982) * (1 - density) * 0.9)[..., None] * np.array([0.85, 0.9, 1.0])
    for _ in range(26):
        x, y, size = dice.random() * W, dice.random() * H * 0.75, dice.uniform(0.6, 1.7)
        px, py = np.abs(u - x), np.abs(v - y)
        flare = np.exp(-np.hypot(px, py) / (1.5 * size)) + 0.5 * np.exp(-px / (7 * size) - py * 1.4) + 0.5 * np.exp(-py / (7 * size) - px * 1.4)
        image += flare[..., None] * np.array([0.85, 0.92, 1.0]) * 0.9
    fade = smooth(0.62, 1.0, v / H)
    image = lerp(image, rgb("120c38"), fade * 0.75)
    image = image * (1 - 0.30 * smooth(0.6, 1.1, np.hypot(dx, dy * 1.2)))[..., None]
    image = image * (1 + image / 4) / (1 + image)
    return np.clip(image * 1.25, 0, 1) ** (1 / 2.2)
