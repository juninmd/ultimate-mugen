import pathlib
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "eclipse"))
from sky import fbm, lerp, ramp, rgb, smooth

W, H = 1536, 1024


def plane(center):
    v, u = np.mgrid[0:H, 0:W]
    dx, dy = (u / W - center[0]) * W / H, v / H - center[1]
    return u / W, v / H, dx, dy, np.hypot(dx, dy)


def banks(u, v, seed, stretch=2.6, low=0.44, high=0.66):
    warp = fbm(u * 4 + 9, v * 6 + 9, seed + 40, 4) * 0.7
    body = fbm(u * 5 + warp, v * 5 * stretch + warp, seed, 6)
    above = fbm(u * 5 + warp, (v - 0.012) * 5 * stretch + warp, seed, 6)
    return smooth(low, high, body), np.clip((body - above) * 10 + 0.45, 0, 1)


def stars(shape, seed, share=0.9985):
    rng = np.random.default_rng(seed)
    return (rng.random(shape) > share) * rng.uniform(0.3, 1.0, shape)


def moon(image, dx, dy, r, radius, lit, dark):
    face = fbm(dx / radius * 2.2 + 30, dy / radius * 2.2 + 30, 91, 6)
    seas = smooth(0.42, 0.62, face)
    shade = np.clip(1 - (r / radius) ** 3 * 0.45, 0, 1)
    disc = lerp(np.broadcast_to(np.asarray(lit), image.shape), dark, seas * 0.75) * shade[..., None]
    inside = smooth(radius, radius * 0.985, r)
    return image * (1 - inside[..., None]) + disc * inside[..., None]


def scarlet(center=(0.5, 0.52), radius=0.135):
    u, v, dx, dy, r = plane(center)
    image = ramp(r / 0.9, [(0, rgb("ff5a3c")), (0.22, rgb("a81632")), (0.5, rgb("3c0c30")), (1, rgb("0a0618"))])
    image += (stars(r.shape, 3) * smooth(0.4, 0.7, r))[..., None] * 0.8
    image = moon(image, dx, dy, r, radius, rgb("ff7a58"), rgb("b01a30"))
    cover, rim = banks(u, v, 21)
    bright = ramp(r / 0.8, [(0, rgb("ff8a5a")), (0.35, rgb("b32444")), (1, rgb("2c1238"))])
    shade = ramp(r / 0.8, [(0, rgb("6a1026")), (0.4, rgb("2a0a26")), (1, rgb("0b0716"))])
    keep = 1 - smooth(radius * 1.5, radius * 0.8, r) * 0.75
    return lerp(image, lerp(shade, bright, rim), cover * 0.9 * keep)


def corona(center=(0.5, 0.52), radius=0.12, hot="ffe9b0", mid="ff8a2a", deep="8c1230", edge="14051e"):
    u, v, dx, dy, r = plane(center)
    angle = np.arctan2(dy, dx)
    rays = fbm(np.cos(angle) * 5 + 20, np.sin(angle) * 5 + 20, 55, 5)
    fine = fbm(np.cos(angle) * 22 + 60, np.sin(angle) * 22 + 60, 58, 3)
    reach = np.exp(-(r - radius).clip(0) / (0.03 + 0.34 * rays**2 + 0.06 * fine))
    image = ramp(r / 0.95, [(0, rgb(mid)), (0.3, rgb(deep)), (0.7, rgb(edge)), (1, rgb("06030f"))]) * 0.5
    cover, rim = banks(u, v, 33)
    image = lerp(image, lerp(ramp(r, [(0, rgb(deep)), (1, rgb("050210"))]) * 0.5, ramp(r, [(0, rgb(hot)), (0.4, rgb(mid)), (1, rgb(edge))]) * 0.8, rim), cover * smooth(radius, radius * 2.4, r) * 0.9)
    image += reach[..., None] * np.asarray(rgb(hot)) * 0.85
    image += np.exp(-((r - radius) / 0.006) ** 2)[..., None] * 2.0
    inside = smooth(radius, radius * 0.985, r)[..., None]
    return image * (1 - inside) + np.asarray(rgb("060208")) * inside


def cosmos(center=(0.5, 0.52), radius=0.105):
    u, v, dx, dy, r = plane(center)
    angle = np.arctan2(dy, dx) + 1.4 * np.log(r + 0.08)
    arms = fbm(np.cos(angle * 1) * 1.8 + 30 + r * 4, np.sin(angle * 1) * 1.8 + 30 + r * 4, 13, 7)
    cloud = fbm(u * 6 + arms * 2, v * 5 + arms * 2, 17, 7)
    image = ramp(r, [(0, rgb("0b3a5a")), (0.35, rgb("0a1440")), (0.8, rgb("070522")), (1, rgb("03020c"))])
    image = lerp(image, rgb("18b8e0"), smooth(0.5, 0.78, arms) * smooth(0.95, 0.15, r) * 0.85)
    image = lerp(image, rgb("d8246e"), smooth(0.52, 0.76, cloud) * smooth(0.12, 0.5, r) * 0.7)
    image = lerp(image, rgb("040310"), smooth(0.5, 0.3, cloud) * 0.65)
    image += stars(r.shape, 7, 0.996)[..., None] * np.array([0.8, 0.95, 1.0])
    tilt = np.hypot(dx * 0.92 + dy * 0.25, (dy - dx * 0.25) * 4.2)
    disc = np.exp(-(((tilt - radius * 1.9) / 0.055) ** 2)) * (0.6 + 0.8 * fbm(angle * 3, tilt * 20, 19, 4))
    image += disc[..., None] * np.asarray(rgb("9af4ff")) * 1.1
    image += np.exp(-(((r - radius) / 0.011) ** 2))[..., None] * np.asarray(rgb("b8fbff")) * 2.4
    image += np.exp(-(r - radius).clip(0) / 0.05)[..., None] * np.asarray(rgb("2ad0ff")) * 0.8
    hidden = smooth(radius, radius * 0.98, r) * (1 - np.clip(disc, 0, 1) * (dy - dx * 0.25 > 0))
    return image * (1 - hidden[..., None]) + np.asarray(rgb("02020a")) * hidden[..., None]


def dawn(center=(0.5, 0.62), top="3a78c8", middle="ffb070", low="fff0b8", radius=0.0):
    u, v, dx, dy, r = plane(center)
    image = ramp(v / center[1], [(0, rgb(top)), (0.4, rgb("a894d0")), (0.68, rgb("f09aa8")), (0.88, rgb(middle)), (1, rgb(low))]) * 0.72
    image += np.exp(-r / 0.09)[..., None] * np.asarray(rgb("ffb878")) * 0.45
    image += np.exp(-(((r / 0.045) ** 4)))[..., None] * 0.9
    cover, rim = banks(u, v, 61, 3.4, 0.5, 0.7)
    lit = ramp(r, [(0, rgb("ffe0a8")), (0.3, rgb("f8a878")), (1, rgb("d890a8"))])
    shade = ramp(r, [(0, rgb("d87850")), (0.4, rgb("8a5a88")), (1, rgb("485898"))])
    return np.clip(lerp(image, lerp(shade, lit, rim), cover * 0.85), 0, 1.3) ** 1.7


def inferno(center=(0.5, 0.60), radius=0.0):
    u, v, dx, dy, r = plane(center)
    image = ramp(r / 0.9, [(0, rgb("ff9a38")), (0.14, rgb("c83a1c")), (0.34, rgb("5a0e2c")), (0.62, rgb("220a34")), (1, rgb("0a0618"))])
    cover, rim = banks(u, v, 71, 1.5, 0.40, 0.6)
    lit = ramp(r / 0.9, [(0, rgb("ffb050")), (0.2, rgb("c8402a")), (0.45, rgb("6c1a50")), (1, rgb("3a1a60"))])
    shade = ramp(r / 0.9, [(0, rgb("7a1c18")), (0.4, rgb("240a20")), (1, rgb("090614"))])
    return lerp(image, lerp(shade, lit, rim**1.4), cover * 0.93)


def night(center=(0.5, 0.55), radius=0.0):
    u, v, dx, dy, r = plane(center)
    image = ramp(v, [(0, rgb("060818")), (0.45, rgb("141a48")), (0.62, rgb("6a2060")), (0.72, rgb("d83a58")), (1, rgb("ff8a5a"))])
    image += (stars(r.shape, 9) * smooth(0.5, 0.2, v))[..., None]
    cover, rim = banks(u, v, 81, 3.0)
    return lerp(image, lerp(np.asarray(rgb("0a0a20")) * np.ones_like(image), ramp(v, [(0, rgb("243070")), (0.7, rgb("e0506a")), (1, rgb("ffa070"))]), rim), cover * 0.8)
