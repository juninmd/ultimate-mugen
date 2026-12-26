#!/usr/bin/env python3
import json
import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
STAGES = ROOT / "assets" / "stages"
W, H = 1672, 941
BAYER = np.array(
    [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], dtype=np.float32
) / 16.0 - 0.5


def hx(s):
    s = s.lstrip("#")
    return tuple(int(s[i : i + 2], 16) for i in (0, 2, 4))


def gradient(w, h, stops, step=8):
    arr = np.zeros((h, w, 3), np.float32)
    ys = np.arange(h)
    pos = np.array([p for p, _ in stops], np.float32)
    cols = np.array([hx(c) if isinstance(c, str) else c for _, c in stops], np.float32)
    for ch in range(3):
        arr[:, :, ch] = np.interp(ys, pos, cols[:, ch])[:, None]
    tile = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w, None]
    arr = np.clip(arr / step + tile * 0.9, 0, 255).round() * step
    return Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8), "RGB")


def rgba(c, a=255):
    return (c[0], c[1], c[2], a)


def new_rgba():
    return Image.new("RGBA", (W, H), (0, 0, 0, 0))


def over(base, layer):
    b = np.asarray(base.convert("RGB"), np.float32)
    l = np.asarray(layer, np.float32)
    if l.shape[2] == 3:
        out = b * 0.0 + l
    else:
        a = l[:, :, 3:4] / 255.0
        out = b * (1.0 - a) + l[:, :, :3] * a
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), "RGB")


def add(base, layer, gain=1.0):
    b = np.asarray(base.convert("RGB"), np.float32)
    l = np.asarray(layer, np.float32)
    if l.shape[2] == 3:
        out = b + l * gain
    else:
        a = l[:, :, 3:4] / 255.0
        out = b + l[:, :, :3] * a * gain
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), "RGB")


def blur(layer, radius):
    return layer.filter(ImageFilter.GaussianBlur(radius))


def poly(d, pts, fill, outline=None, width=1):
    d.polygon([(int(x), int(y)) for x, y in pts], fill=fill)
    if outline:
        d.line([(int(x), int(y)) for x, y in pts] + [(int(pts[0][0]), int(pts[0][1]))], fill=outline, width=width)


def rect(d, x0, y0, x1, y1, fill, outline=None, width=1):
    d.rectangle([int(x0), int(y0), int(x1), int(y1)], fill=fill, outline=outline, width=width)


def starfield(layer, phase, count, ymax, seed, bright=255, sizes=(1, 2), tint=(210, 235, 255)):
    rng = random.Random(seed)
    d = ImageDraw.Draw(layer)
    for i in range(count):
        x = rng.randrange(0, W)
        y = rng.randrange(0, ymax)
        base_a = rng.uniform(0.25, 0.95)
        tw = 0.55 + 0.45 * math.sin(phase * math.tau * rng.choice([1, 2, 3]) + rng.random() * math.tau)
        a = int(255 * min(1.0, base_a * tw))
        r = rng.choice(sizes)
        c = tint if rng.random() < 0.8 else (255, 230, 190)
        d.rectangle([x, y, x + r - 1, y + r - 1], fill=rgba(c, a))
        if rng.random() < 0.08:
            d.line([(x - 4, y), (x + 5, y)], fill=rgba(tint, a // 2))
            d.line([(x + 1, y - 4), (x + 1, y + 5)], fill=rgba(tint, a // 2))


def mountain_ridge(layer, seed, base_y, span_h, color, rim=None, snow=False, points=34, rough=0.55):
    rng = random.Random(seed)
    d = ImageDraw.Draw(layer)
    pts = []
    for i in range(points + 1):
        f = i / points
        x = -40 + f * (W + 80)
        peak = 0.5 + 0.5 * math.sin(f * math.pi * 2.2 + rng.random() * 1.2)
        h = span_h * (0.35 + 0.65 * rng.random() ** rough) * (0.5 + 0.5 * peak)
        pts.append((x, base_y - h))
    poly(d, [(pts[0][0], H), (pts[0][0], pts[0][1])] + pts[1:] + [(pts[-1][0], H)], rgba(color))
    if rim:
        d.line([(int(x), int(y)) for x, y in pts], fill=rgba(rim, 170), width=2)
    if snow:
        for i in range(1, len(pts)):
            x0, y0 = pts[i - 1]
            x1, y1 = pts[i]
            top = min(y0, y1)
            if top < base_y - span_h * 0.62:
                poly(d, [(x0, y0), (x1, y1), (x1 + 4, y1 + 18), (x0 + 2, y0 + 24)], rgba((222, 242, 255), 215))
                d.line([(int(x0), int(y0)), (int(x0 + 2), int(y0 + 24))], fill=rgba((150, 200, 240), 150), width=1)


def cloud_layer(layer, phase, seed, y, count, scale, color, shade, alpha=205, speed=1.0):
    rng = random.Random(seed)
    d = ImageDraw.Draw(layer)
    span = W + 420
    for i in range(count):
        bx = rng.uniform(0, span)
        by = y + rng.uniform(-28, 28)
        sw = rng.uniform(0.6, 1.5) * scale
        sh = sw * rng.uniform(0.22, 0.38)
        cx = ((bx + phase * span * speed * rng.uniform(0.6, 1.1)) % span) - 210
        for j in range(5):
            ox = (j - 2) * sw * 0.26
            oy = math.sin(j * 1.7 + i) * sh * 0.25
            rw = sw * (0.42 - abs(j - 2) * 0.05)
            rh = sh * (0.9 - abs(j - 2) * 0.14)
            d.ellipse([cx + ox - rw, by + oy - rh, cx + ox + rw, by + oy + rh], fill=rgba(color, alpha))
        for j in range(3):
            ox = (j - 1) * sw * 0.24
            d.ellipse([cx + ox - sw * 0.3, by + sh * 0.25, cx + ox + sw * 0.3, by + sh * 0.55], fill=rgba(shade, alpha // 2))


def aurora_layer(phase, ribbons, y_top, y_span, strength=1.0):
    ys = np.arange(H, dtype=np.float32)[:, None]
    xs = np.arange(W, dtype=np.float32)[None, :]
    acc = np.zeros((H, W, 3), np.float32)
    for center_y, amp, x_freq, t_freq, col, w, a in ribbons:
        wave = center_y + amp * np.sin(x_freq * xs * 0.01 + phase * math.tau * t_freq)
        wave += amp * 0.35 * np.sin(x_freq * 2.3 * xs * 0.01 - phase * math.tau * t_freq + 1.3)
        width = w * (0.75 + 0.25 * np.sin(xs * 0.012 + phase * math.tau * 1.5))
        dist = np.abs(ys - wave) / width
        fall = np.exp(-dist * dist * 2.2)
        vertical = np.clip((ys - y_top) / max(1.0, y_span) * 1.6, 0.0, 1.0)
        curtain = 0.55 + 0.45 * np.sin(xs * 0.09 + phase * math.tau * 2.0 + ys * 0.002)
        v = fall * (1.0 - vertical * 0.8) * curtain * a * strength
        acc += v[:, :, None] * np.array(col, np.float32)[None, None, :]
    return Image.fromarray(np.clip(acc, 0, 255).astype(np.uint8), "RGB")


def vignette(img, strength=0.45, color=(8, 6, 18)):
    arr = np.asarray(img, np.float32)
    yy, xx = np.mgrid[0:H, 0:W]
    nx = (xx / (W - 1) - 0.5) * 2
    ny = (yy / (H - 1) - 0.5) * 2
    d = np.clip((nx * nx * 0.75 + ny * ny * 0.75) - 0.35, 0, 1)
    k = (d * strength)[:, :, None]
    out = arr * (1 - k) + np.array(color, np.float32) * k
    return Image.fromarray(np.clip(out, 0, 255).astype(np.uint8), "RGB")


def floor_grain(img, y0, seed=1, amount=9, tint=(255, 255, 255)):
    arr = np.asarray(img, np.float32)
    rng = np.random.default_rng(seed)
    h = H - y0
    n = rng.normal(0, 1, (h, W, 1)).astype(np.float32)
    n = (n + np.roll(n, 1, 1) + np.roll(n, 1, 0)) / 3.0
    region = arr[y0:, :, :]
    region += n * amount * (np.array(tint, np.float32) / 255.0)
    arr[y0:, :, :] = np.clip(region, 0, 255)
    return Image.fromarray(arr.astype(np.uint8), "RGB")


def glass_floor(base, floor_y, top_color, bot_color, tile=54, seam=(20, 24, 34), sheen=None, perspective=1.0):
    d = ImageDraw.Draw(base, "RGBA")
    for y in range(int(floor_y), H):
        f = (y - floor_y) / max(1.0, H - floor_y)
        c = tuple(int(top_color[k] + (bot_color[k] - top_color[k]) * f) for k in range(3))
        d.line([(0, y), (W, y)], fill=rgba(c, 255))
    rows = 12
    for r in range(rows + 1):
        f = (r / rows) ** (1.0 / perspective)
        y = floor_y + f * (H - floor_y)
        width = max(1, int(1 + f * 2))
        d.line([(0, int(y)), (W, int(y))], fill=rgba(seam, 120), width=width)
        d.line([(0, int(y) + width), (W, int(y) + width)], fill=rgba((255, 255, 255), 18), width=1)
    step = tile
    for i in range(-2, W // max(8, step) + 3):
        x_top = i * step
        x_bot = (i - W / 2 / step) * (step * 1.65) + W / 2
        d.line([(x_top, floor_y), (x_bot, H)], fill=rgba(seam, 70), width=1)
    if sheen:
        for k in range(5):
            y = floor_y + (H - floor_y) * (0.18 + k * 0.13)
            d.line([(0, int(y)), (W, int(y))], fill=rgba(sheen, 20 + k * 3), width=2 + k)
    return base


def texture_finish(img, seed=1):
    arr = np.asarray(img.convert("RGB"), np.float32)
    rng = np.random.default_rng(seed)
    noise = rng.normal(0, 3.2, (H, W, 1)).astype(np.float32)
    tile = np.tile(BAYER, (H // 4 + 1, W // 4 + 1))[:H, :W, None]
    arr = np.clip(arr + noise + tile * 5.0, 0, 255)
    return Image.fromarray(arr.astype(np.uint8), "RGB")


def save_stage(name, frame0, pal_img=None):
    base_rgb = frame0.convert("RGB")
    base_q = base_rgb.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG).convert("RGB")
    base_q.save(STAGES / f"{name}.png", optimize=True)
    thumb = base_q.resize((240, 135), Image.Resampling.LANCZOS)
    thumb.save(STAGES / "thumbs" / f"{name}.png", optimize=True)
    pal = (pal_img or base_rgb).quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    outdir = STAGES / "animation" / name
    outdir.mkdir(parents=True, exist_ok=True)
    return pal


def render_loop(name, static_img, dynamic_fn, pal_img=None):
    pal = save_stage(name, dynamic_fn(static_img, 0.0), pal_img)
    outdir = STAGES / "animation" / name
    for k in range(8):
        for suffix, phase in (("", k / 8.0), ("-mid", (k + 0.5) / 8.0)):
            frame = dynamic_fn(static_img, phase).convert("RGB")
            q = frame.quantize(palette=pal, dither=Image.Dither.FLOYDSTEINBERG)
            q.save(outdir / f"{k:02}{suffix}.png", optimize=True)


def glacier_static():
    sky = gradient(
        W, H,
        [(0.0, "#050b1c"), (0.28, "#071426"), (0.47, "#0b2a3e"), (0.60, "#15506a"), (0.72, "#0e2f44"), (1.0, "#07101c")],
        step=7,
    )
    layer = new_rgba()
    d = ImageDraw.Draw(layer)
    d.ellipse([170, 70, 280, 180], fill=rgba((225, 244, 255), 245))
    d.ellipse([196, 86, 270, 160], fill=rgba((248, 253, 255), 255))
    d.ellipse([236, 104, 286, 156], fill=rgba((205, 232, 250), 190))
    moon_glow = new_rgba()
    dm = ImageDraw.Draw(moon_glow)
    for r, a in ((190, 18), (130, 26), (84, 42)):
        dm.ellipse([225 - r, 125 - r, 225 + r, 125 + r], fill=rgba((150, 220, 255), a))
    sky = add(sky, blur(moon_glow, 34))
    sky = over(sky, layer)
    star = new_rgba()
    starfield(star, 0.0, 230, 470, 11)
    sky = add(sky, star, 0.9)
    aur = aurora_layer(0.0, [
        (150, 78, 1.2, 0.5, (70, 255, 170), 165, 0.50),
        (225, 95, 0.9, 0.4, (60, 210, 195), 150, 0.36),
        (305, 62, 1.5, 0.55, (140, 110, 255), 130, 0.28),
        (115, 52, 1.8, 0.45, (140, 255, 190), 105, 0.32),
    ], 0, 420)
    sky = add(sky, blur(aur, 10), 0.9)
    sky = add(sky, blur(aur, 26), 0.45)
    ridges = new_rgba()
    mountain_ridge(ridges, 3, 640, 205, (48, 92, 126), rim=(160, 220, 246), snow=True, points=26, rough=0.4)
    mountain_ridge(ridges, 9, 660, 145, (28, 64, 94), rim=(118, 186, 224), snow=True, points=30, rough=0.4)
    sky = over(sky, ridges)
    clouds = new_rgba()
    cloud_layer(clouds, 0.0, 22, 370, 5, 210, (120, 200, 225), (40, 95, 135), alpha=70)
    sky = over(sky, clouds)
    horizon = 655
    mid = new_rgba()
    dm = ImageDraw.Draw(mid)
    dm.rectangle([0, horizon, W, H], fill=rgba((8, 24, 42), 255))
    water = gradient(W, H - horizon, [(0.0, "#134a62"), (0.35, "#0b2d46"), (1.0, "#050f1c")], step=8)
    sky.paste(water, (0, horizon))
    refl = sky.crop((0, 280, W, horizon)).transpose(Image.Transpose.FLIP_TOP_BOTTOM).resize((W, H - horizon), Image.Resampling.BILINEAR)
    refl = refl.filter(ImageFilter.GaussianBlur(1.2))
    arr_s = np.asarray(sky, np.float32)
    arr_r = np.asarray(refl, np.float32)
    rng = np.random.default_rng(5)
    yy = np.arange(H - horizon)[:, None]
    xx = np.arange(W)[None, :]
    shift = (np.sin(yy * 0.09 + xx * 0.012) * (1.5 + yy * 0.02)).astype(np.int32)
    idx = (xx + shift) % W
    arr_r = arr_r[np.arange(H - horizon)[:, None], idx]
    fade = (1.0 - yy / (H - horizon) * 0.72)[:, :, None]
    arr_s[horizon:, :, :] = arr_s[horizon:, :, :] * 0.28 + arr_r * fade * 0.62
    sky = Image.fromarray(np.clip(arr_s, 0, 255).astype(np.uint8), "RGB")
    base = sky
    ice = new_rgba()
    di = ImageDraw.Draw(ice)
    di.polygon([(0, 430), (230, 392), (390, 520), (360, 690), (0, 700)], fill=rgba((38, 88, 122), 255))
    di.polygon([(0, 430), (230, 392), (300, 470), (150, 540), (0, 578)], fill=rgba((108, 188, 218), 235))
    di.polygon([(0, 470), (150, 540), (245, 650), (0, 690)], fill=rgba((54, 118, 156), 255))
    di.line([(0, 430), (230, 392), (390, 520), (360, 690)], fill=rgba((206, 242, 255), 235), width=5)
    di.polygon([(W, 410), (W - 250, 372), (W - 390, 545), (W - 320, 700), (W, 720)], fill=rgba((32, 74, 104), 255))
    di.polygon([(W, 410), (W - 250, 372), (W - 310, 455), (W - 120, 520), (W, 555)], fill=rgba((92, 170, 202), 230))
    di.polygon([(W, 460), (W - 120, 520), (W - 220, 660), (W, 710)], fill=rgba((44, 102, 138), 255))
    di.line([(W, 410), (W - 250, 372), (W - 390, 545), (W - 320, 700)], fill=rgba((206, 242, 255), 235), width=5)
    for bx, by, bw, bh, tilt in ((520, 610, 240, 54, -0.05), (1010, 690, 300, 52, 0.04), (700, 560, 130, 34, 0.08), (1260, 620, 150, 38, -0.06)):
        pts = [(bx - bw / 2, by), (bx - bw / 2 + 30, by - bh), (bx + bw / 2 - 20, by - bh + 4), (bx + bw / 2, by + 6)]
        di.polygon(pts, fill=rgba((82, 150, 186), 255))
        di.polygon([pts[0], pts[1], (pts[1][0] + 18, pts[1][1] + 12), (bx - bw * 0.1, by + 4)], fill=rgba((170, 225, 245), 220))
        di.line(pts + [pts[0]], fill=rgba((220, 247, 255), 230), width=3)
    base = over(base, blur(ice, 0.4))
    floor_y = 706
    dg = ImageDraw.Draw(base, "RGBA")
    dg.polygon([(0, floor_y), (W, floor_y), (W, H), (0, H)], fill=rgba((14, 21, 30), 255))
    for k in range(60):
        rng2 = random.Random(100 + k)
        x0 = rng2.randrange(0, W)
        y0 = rng2.randrange(floor_y + 8, H)
        ln = rng2.randrange(20, 130)
        dg.line([(x0, y0), (x0 + ln, y0 + rng2.randrange(-3, 4))], fill=rgba((52, 82, 102), rng2.randrange(18, 55)), width=2)
    for k in range(9):
        x = int(W * (0.08 + k * 0.105))
        dg.polygon([(x - 70, floor_y), (x + 70, floor_y), (x + 190, H), (x - 220, H)], fill=rgba((24, 82, 112), 28))
    for cx in (110, 310, 1390, 1550):
        for j in range(4):
            rng3 = random.Random(cx + j * 13)
            bx = cx + rng3.randrange(-50, 50)
            by = floor_y + rng3.randrange(-6, 34)
            hh = rng3.randrange(24, 78)
            ww = rng3.randrange(10, 28)
            pts = [(bx, by), (bx + ww * 0.3, by - hh * 0.7), (bx + ww, by - hh), (bx + ww * 1.25, by - hh * 0.3), (bx + ww * 0.9, by + 8)]
            dg.polygon(pts, fill=rgba((88, 162, 195), 235))
            dg.polygon([pts[1], pts[2], (pts[2][0] - 3, pts[2][1] + hh * 0.4), (pts[1][0] + 2, pts[1][1] + hh * 0.25)], fill=rgba((206, 246, 255), 235))
            dg.line(pts + [pts[0]], fill=rgba((236, 252, 255), 240), width=2)
    base = floor_grain(base, floor_y, seed=17, amount=7, tint=(130, 200, 230))
    base = vignette(base, 0.5, (5, 12, 26))
    return base


def glacier_dynamic(static_img, phase):
    frame = static_img.copy()
    aur = aurora_layer(phase, [
        (150, 78, 1.2, 0.5, (74, 255, 176), 165, 0.36),
        (225, 95, 0.9, 0.4, (60, 214, 200), 150, 0.26),
        (305, 62, 1.5, 0.55, (146, 116, 255), 130, 0.20),
        (115, 52, 1.8, 0.45, (150, 255, 194), 105, 0.24),
    ], 0, 420)
    frame = add(frame, blur(aur, 12), 0.75)
    star = new_rgba()
    starfield(star, phase, 70, 360, 41, tint=(200, 240, 255))
    frame = add(frame, star, 0.8)
    flakes = new_rgba()
    d = ImageDraw.Draw(flakes)
    rng = random.Random(77)
    for i in range(120):
        x = (rng.uniform(0, W) + phase * rng.uniform(40, 180)) % W
        y = (rng.uniform(0, H) + phase * rng.uniform(120, 360) + rng.uniform(0, 80)) % H
        s = rng.choice([2, 2, 3, 4])
        a = rng.randrange(60, 170)
        d.ellipse([x, y, x + s, y + s], fill=rgba((220, 248, 255), a))
    frame = over(frame, flakes)
    glint = new_rgba()
    dg = ImageDraw.Draw(glint)
    rng = random.Random(91)
    for i in range(26):
        x = rng.randrange(40, W - 40)
        y = rng.randrange(700, H - 30)
        tw = max(0.0, math.sin(phase * math.tau * 2 + rng.random() * math.tau))
        if tw > 0.35:
            ln = int(6 + tw * 18)
            a = int(tw * 190)
            dg.line([(x - ln, y), (x + ln, y)], fill=rgba((235, 252, 255), a), width=2)
            dg.line([(x, y - ln), (x, y + ln)], fill=rgba((235, 252, 255), a), width=2)
    frame = add(frame, blur(glint, 1.0), 0.9)
    shimmer = new_rgba()
    ds = ImageDraw.Draw(shimmer)
    for k in range(14):
        y = 730 + k * 15
        ox = math.sin(phase * math.tau + k * 0.8) * 40
        ln = 220 + (k % 4) * 130
        x = (k * 263 + ox) % W
        a = int(18 + 14 * math.sin(phase * math.tau * 2 + k))
        ds.line([(x - ln, y), (x + ln, y)], fill=rgba((90, 240, 215), max(0, a)), width=2)
    return add(frame, blur(shimmer, 2.0), 0.8)


def sky_static():
    sky = gradient(W, H, [(0.0, "#1b5fa8"), (0.25, "#3b96e0"), (0.48, "#8fd0f6"), (0.62, "#cfefff"), (0.72, "#ffe6b8"), (1.0, "#7cbfe8")], step=8)
    sun = new_rgba()
    ds = ImageDraw.Draw(sun)
    for r, a in ((190, 28), (124, 44), (72, 80), (38, 250)):
        ds.ellipse([1320 - r, 168 - r, 1320 + r, 168 + r], fill=rgba((255, 243, 198), a))
    sky = add(sky, blur(sun, 20), 0.9)
    clouds = new_rgba()
    cloud_layer(clouds, 0.0, 31, 300, 8, 260, (255, 252, 240), (173, 208, 232), alpha=190)
    cloud_layer(clouds, 0.0, 47, 455, 9, 210, (246, 252, 255), (146, 190, 220), alpha=180)
    sky = over(sky, clouds)
    islands = new_rgba()
    di = ImageDraw.Draw(islands)
    def island(cx, base_y, w, h, seed):
        rng = random.Random(seed)
        di.polygon([(cx - w * 0.55, base_y), (cx - w * 0.28, base_y - h * 0.55), (cx, base_y - h * 0.7), (cx + w * 0.32, base_y - h * 0.5), (cx + w * 0.56, base_y), (cx + w * 0.18, base_y + h * 0.72), (cx - w * 0.16, base_y + h * 0.95), (cx - w * 0.36, base_y + h * 0.45)], fill=rgba((92, 74, 64), 255))
        di.polygon([(cx - w * 0.55, base_y), (cx - w * 0.28, base_y - h * 0.55), (cx, base_y - h * 0.7), (cx + w * 0.32, base_y - h * 0.5), (cx + w * 0.56, base_y), (cx + w * 0.3, base_y + h * 0.14), (cx - w * 0.32, base_y + h * 0.12)], fill=rgba((78, 168, 96), 255))
        di.polygon([(cx - w * 0.44, base_y - h * 0.2), (cx - w * 0.28, base_y - h * 0.5), (cx, base_y - h * 0.62), (cx + w * 0.22, base_y - h * 0.48), (cx + w * 0.2, base_y - h * 0.22), (cx - w * 0.22, base_y - h * 0.16)], fill=rgba((108, 196, 118), 255))
        for k in range(7):
            x = cx - w * 0.3 + rng.random() * w * 0.6
            y0 = base_y - h * 0.25
            di.line([(x, y0), (x + rng.uniform(-8, 8), y0 - h * 0.35 - rng.random() * h * 0.15)], fill=rgba((30, 92, 58), 210), width=2)
    island(250, 560, 300, 120, 3)
    island(1390, 530, 330, 130, 8)
    island(840, 590, 420, 150, 12)
    island(590, 485, 160, 64, 21)
    island(1130, 470, 180, 70, 23)
    for bx, by, bw, bh in ((780, 468, 120, 24), (1210, 462, 90, 20), (1610, 486, 140, 28)):
        di.rectangle([bx - bw // 2, by, bx + bw // 2, by + bh], fill=rgba((216, 200, 168), 245))
        di.rectangle([bx - bw // 2, by, bx + bw // 2, by + 4], fill=rgba((246, 232, 200), 245))
        for k in range(3):
            di.rectangle([bx - bw // 2 + 10 + k * (bw // 3), by + 7, bx - bw // 2 + 10 + k * (bw // 3) + 6, by + bh - 2], fill=rgba((52, 42, 48), 210))
    sky = over(sky, islands)
    pillars = new_rgba()
    dp = ImageDraw.Draw(pillars)
    for cx, bw in ((730, 34), (870, 34)):
        dp.rectangle([cx - bw // 2, 500, cx + bw // 2, 700], fill=rgba((196, 178, 146), 255))
        dp.rectangle([cx - bw // 2, 500, cx - bw // 2 + 8, 700], fill=rgba((236, 220, 188), 230))
        dp.rectangle([cx - bw // 2 - 8, 490, cx + bw // 2 + 8, 506], fill=rgba((226, 210, 180), 255))
    sky = over(sky, pillars)
    return sky


def sky_static2():
    base = sky_static()
    floor_y = 700
    d = ImageDraw.Draw(base, "RGBA")
    for y in range(floor_y, H):
        f = (y - floor_y) / (H - floor_y)
        c = tuple(int(a + (b - a) * f) for a, b in zip((222, 204, 170), (160, 136, 108)))
        d.line([(0, y), (W, y)], fill=rgba(c, 255))
    rows = 13
    for r in range(rows + 1):
        f = (r / rows) ** 0.82
        y = floor_y + f * (H - floor_y)
        d.line([(0, int(y)), (W, int(y))], fill=rgba((86, 74, 62), 110), width=max(1, int(1 + f * 2)))
    for i in range(-2, 26):
        xt = i * 82
        xb = W / 2 + (i - 10) * 132
        d.line([(xt, floor_y), (xb, H)], fill=rgba((92, 78, 62), 70), width=2)
    for k in range(18):
        rng = random.Random(300 + k)
        x = rng.randrange(0, W)
        y = rng.randrange(floor_y + 20, H - 20)
        w = rng.randrange(24, 90)
        d.ellipse([x, y, x + w, y + w * 0.22], fill=rgba((104, 134, 74), rng.randrange(60, 130)))
        d.ellipse([x - 8, y - 4, x + w * 0.4, y + 10], fill=rgba((150, 204, 104), 150))
    for x0, x1, col in ((0, 110, (68, 128, 74)), (W - 130, W, (68, 128, 74))):
        d.polygon([(x0, floor_y - 8), (x1, floor_y - 12), (x1 + (20 if x0 == 0 else -20), floor_y + 26), (x0, floor_y + 22)], fill=rgba(col, 235))
    for cx in (90, 1580):
        d.rectangle([cx - 9, 556, cx + 9, 720], fill=rgba((118, 86, 62), 255))
        d.rectangle([cx - 12, 548, cx + 12, 560], fill=rgba((176, 140, 98), 255))
        d.line([(cx, 560), (cx + (60 if cx < 500 else -60), 610)], fill=rgba((206, 188, 132), 240), width=5)
        d.line([(cx, 560), (cx + (60 if cx < 500 else -60), 610)], fill=rgba((255, 232, 158), 90), width=9)
    base = floor_grain(base, floor_y, seed=41, amount=7, tint=(255, 236, 200))
    base = vignette(base, 0.28, (18, 34, 56))
    return base


def sky_dynamic(static_img, phase):
    frame = static_img.copy()
    clouds = new_rgba()
    cloud_layer(clouds, phase, 61, 205, 5, 210, (255, 252, 244), (176, 218, 240), alpha=120, speed=1.2)
    cloud_layer(clouds, phase, 71, 350, 4, 250, (255, 250, 235), (150, 198, 228), alpha=100, speed=0.7)
    frame = over(frame, clouds)
    wind = new_rgba()
    dw = ImageDraw.Draw(wind)
    for cx, cy, sc in ((860, 452, 1.0), (1210, 442, 0.8)):
        ang = phase * math.tau
        for k in range(4):
            a = ang + k * math.pi / 2
            tipx, tipy = cx + math.cos(a) * 42 * sc, cy + math.sin(a) * 42 * sc
            px, py = -math.sin(a) * 6 * sc, math.cos(a) * 6 * sc
            dw.line([(cx - math.cos(a) * 9 * sc, cy - math.sin(a) * 9 * sc), (tipx + px, tipy + py)], fill=rgba((238, 224, 192), 245), width=4)
            dw.line([(tipx + px, tipy + py), (tipx - px, tipy - py)], fill=rgba((252, 244, 220), 245), width=3)
        dw.ellipse([cx - 6 * sc, cy - 6 * sc, cx + 6 * sc, cy + 6 * sc], fill=rgba((90, 64, 52), 255))
    frame = over(frame, wind)
    water = new_rgba()
    dww = ImageDraw.Draw(water)
    for cx, by, ln in ((780, 536, 200), (894, 522, 120)):
        for k in range(4):
            off = (phase * 24 + k * 12) % 36
            dww.line([(cx, by + off), (cx, by + off + 11)], fill=rgba((210, 246, 255), 165), width=5)
        dww.ellipse([cx - 36, by + 34, cx + 36, by + 48], fill=rgba((236, 252, 255), 70))
    frame = over(frame, water)
    air = new_rgba()
    da = ImageDraw.Draw(air)
    ax = (phase * 900 + 300) % (W + 300) - 150
    ay = 250 + math.sin(phase * math.tau) * 14
    da.ellipse([ax - 62, ay - 16, ax + 62, ay + 16], fill=rgba((232, 220, 184), 230))
    da.ellipse([ax - 28, ay - 26, ax + 38, ay - 4], fill=rgba((246, 234, 198), 240))
    da.polygon([(ax - 60, ay + 4), (ax - 96, ay + 16), (ax - 58, ay + 14)], fill=rgba((196, 158, 92), 240))
    da.rectangle([ax - 16, ay + 12, ax + 20, ay + 24], fill=rgba((120, 86, 62), 235))
    da.rectangle([ax - 10, ay + 16, ax + 14, ay + 36], fill=rgba((238, 214, 160), 205))
    frame = over(frame, air)
    birds = new_rgba()
    db = ImageDraw.Draw(birds)
    for k in range(9):
        bx = (k * 211 + phase * 180) % (W + 100) - 50
        by = 170 + math.sin(k * 1.7 + phase * math.tau) * 26 + k * 12
        flap = math.sin(phase * math.tau * 4 + k) * 7
        db.line([(bx - 12, by - flap), (bx, by), (bx + 12, by - flap)], fill=rgba((34, 58, 78), 220), width=3)
    frame = over(frame, birds)
    petals = new_rgba()
    dp = ImageDraw.Draw(petals)
    rng = random.Random(505)
    for i in range(46):
        x = (rng.uniform(0, W) + phase * rng.uniform(180, 420)) % W
        y = (rng.uniform(0, H) + phase * rng.uniform(90, 260) + math.sin(phase * math.tau + i) * 18) % H
        s = rng.choice([4, 5, 6])
        col = rng.choice([(255, 186, 210), (255, 222, 234), (255, 164, 196)])
        dp.ellipse([x, y, x + s * 1.6, y + s * 0.8], fill=rgba(col, rng.randrange(140, 230)))
    frame = over(frame, petals)
    sun = new_rgba()
    dsu = ImageDraw.Draw(sun)
    tw = 0.5 + 0.5 * math.sin(phase * math.tau)
    dsu.ellipse([1320 - 90 - tw * 18, 170 - 90 - tw * 18, 1320 + 90 + tw * 18, 170 + 90 + tw * 18], fill=rgba((255, 246, 200), int(35 + tw * 25)))
    return add(frame, blur(sun, 26), 0.8)


def atlantis_static():
    sky = gradient(W, H, [(0.0, "#0b4560"), (0.18, "#0c5a74"), (0.4, "#082a48"), (0.62, "#061a3a"), (0.78, "#041426"), (1.0, "#020a16")], step=7)
    ceiling = new_rgba()
    dc = ImageDraw.Draw(ceiling)
    for k in range(16):
        rng = random.Random(70 + k)
        y = 20 + k * 17
        for i in range(9):
            x = rng.randrange(-100, W)
            w = rng.randrange(160, 420)
            dc.arc([x, y - 26, x + w, y + 34], 0, 180, fill=rgba((140, 245, 236), rng.randrange(30, 90)), width=rng.choice([2, 3, 4]))
    sky = add(sky, blur(ceiling, 2.0), 1.0)
    shafts = new_rgba()
    ds = ImageDraw.Draw(shafts)
    for k in range(6):
        x = 120 + k * 280 + math.sin(k * 2.1) * 40
        w = 70 + (k % 3) * 36
        ds.polygon([(x, 0), (x + w, 0), (x + w + 240, 760), (x + 190, 760)], fill=rgba((120, 240, 235), 32))
    sky = add(sky, blur(shafts, 16), 0.85)
    far = new_rgba()
    df = ImageDraw.Draw(far)
    def dome(cx, base_y, w, h):
        df.rectangle([cx - w // 2, base_y - h * 0.5, cx + w // 2, base_y], fill=rgba((12, 62, 82), 255))
        df.pieslice([cx - w // 2, base_y - h, cx + w // 2, base_y - h + w * 0.72], 180, 360, fill=rgba((16, 84, 102), 255))
        for k in range(7):
            x = cx - w // 2 + 18 + k * (w - 36) // 6
            df.rectangle([x, base_y - h * 0.5, x + 12, base_y], fill=rgba((8, 46, 66), 255))
        df.ellipse([cx - w * 0.1, base_y - h - 16, cx + w * 0.1, base_y - h + 16], fill=rgba((42, 146, 152), 255))
    dome(420, 700, 520, 280)
    dome(1180, 700, 620, 320)
    for x in (120, 220, 760, 930, 1450, 1550):
        df.rectangle([x, 420, x + 34, 730], fill=rgba((14, 56, 74), 255))
        df.rectangle([x - 8, 408, x + 42, 426], fill=rgba((24, 86, 100), 255))
    sky = over(sky, far)
    whale = new_rgba()
    dw = ImageDraw.Draw(whale)
    wx, wy = 1180, 330
    dw.ellipse([wx - 220, wy - 56, wx + 200, wy + 54], fill=rgba((10, 46, 68), 220))
    dw.polygon([(wx + 160, wy), (wx + 262, wy - 50), (wx + 232, wy), (wx + 268, wy + 46)], fill=rgba((10, 46, 68), 220))
    dw.ellipse([wx - 188, wy + 20, wx + 172, wy + 58], fill=rgba((36, 104, 120), 130))
    sky = over(sky, blur(whale, 1.2))
    temple = new_rgba()
    dt = ImageDraw.Draw(temple)
    dt.polygon([(0, 700), (0, 480), (160, 430), (360, 470), (470, 570), (440, 700)], fill=rgba((10, 42, 58), 255))
    dt.polygon([(W, 700), (W, 470), (W - 180, 420), (W - 360, 462), (W - 480, 568), (W - 450, 700)], fill=rgba((9, 38, 54), 255))
    for k in range(6):
        x = 70 + k * 66
        dt.rectangle([x, 520, x + 26, 706], fill=rgba((22, 76, 88), 255))
        dt.rectangle([x - 6, 506, x + 32, 526], fill=rgba((34, 104, 110), 235))
        dt.line([(x, 560), (x, 690)], fill=rgba((74, 170, 166), 130), width=2)
    for k in range(6):
        x = W - 96 - k * 66
        dt.rectangle([x, 520, x + 26, 706], fill=rgba((22, 76, 88), 255))
        dt.rectangle([x - 6, 506, x + 32, 526], fill=rgba((34, 104, 110), 235))
        dt.line([(x, 560), (x, 690)], fill=rgba((74, 170, 166), 130), width=2)
    sky = over(sky, temple)
    statue = new_rgba()
    dst = ImageDraw.Draw(statue)
    sx, sy = 590, 735
    dst.rectangle([sx - 78, sy - 34, sx + 78, sy], fill=rgba((52, 78, 82), 255))
    dst.rectangle([sx - 58, sy - 52, sx + 58, sy - 28], fill=rgba((70, 100, 102), 255))
    dst.polygon([(sx - 42, sy - 52), (sx - 30, sy - 190), (sx, sy - 236), (sx + 34, sy - 188), (sx + 42, sy - 52)], fill=rgba((62, 106, 108), 255))
    dst.ellipse([sx - 28, sy - 292, sx + 32, sy - 232], fill=rgba((84, 134, 132), 255))
    dst.polygon([(sx + 26, sy - 200), (sx + 118, sy - 226), (sx + 96, sy - 188), (sx + 40, sy - 166)], fill=rgba((62, 106, 108), 255))
    dst.ellipse([sx - 20, sy - 282, sx - 4, sy - 268], fill=rgba((16, 48, 54), 235))
    dst.ellipse([sx + 10, sy - 282, sx + 26, sy - 268], fill=rgba((16, 48, 54), 235))
    dst.line([(sx + 4, sy - 268), (sx - 2, sy - 250), (sx + 8, sy - 246)], fill=rgba((40, 78, 82), 230), width=3)
    dst.line([(sx - 12, sy - 236), (sx + 12, sy - 236)], fill=rgba((16, 48, 54), 210), width=2)
    dst.line([(sx + 34, sy - 292), (sx + 24, sy - 264)], fill=rgba((40, 78, 82), 200), width=3)
    dst.arc([sx - 32, sy - 310, sx + 36, sy - 262], 200, 340, fill=rgba((118, 166, 150), 180), width=4)
    dst.line([(sx - 26, sy - 170), (sx - 2, sy - 130)], fill=rgba((30, 68, 74), 180), width=3)
    dst.line([(sx + 42, sy - 140), (sx + 28, sy - 88)], fill=rgba((30, 68, 74), 180), width=3)
    for k in range(18):
        rng = random.Random(800 + k)
        ex = sx - 80 + rng.random() * 160
        ey = sy - 250 + rng.random() * 180
        dst.ellipse([ex, ey, ex + 6, ey + 6], fill=rgba((120, 196, 150), 120))
    sky = over(sky, statue)
    floor_y = 730
    d = ImageDraw.Draw(sky, "RGBA")
    d.rectangle([0, floor_y, W, H], fill=rgba((8, 38, 54), 255))
    rows = 8
    for r in range(rows + 1):
        f = (r / rows) ** 0.8
        y = floor_y + f * (H - floor_y)
        d.line([(0, int(y)), (W, int(y))], fill=rgba((28, 88, 96), 140), width=max(1, int(1 + f * 2)))
    for i in range(-2, 22):
        xb = W / 2 + (i - 9) * 150
        d.line([(i * 88, floor_y), (xb, H)], fill=rgba((24, 78, 88), 110), width=2)
    for k in range(44):
        rng = random.Random(900 + k)
        x = rng.randrange(0, W)
        y = rng.randrange(floor_y + 12, H - 10)
        w = rng.randrange(20, 80)
        col = rng.choice([(42, 128, 130), (62, 160, 150), (30, 96, 112)])
        d.ellipse([x, y, x + w, y + w * 0.28], fill=rgba(col, rng.randrange(50, 120)))
    for k in range(26):
        rng = random.Random(1300 + k)
        tx = rng.randrange(-30, W)
        ty = rng.randrange(floor_y + 26, H - 18)
        tw = rng.randrange(34, 96)
        th = rng.randrange(10, 26)
        d.polygon([(tx, ty), (tx + tw, ty), (tx + tw + 14, ty + th), (tx - 12, ty + th)], outline=rgba((116, 196, 176), rng.randrange(35, 80)), width=2)
        if rng.random() < 0.45:
            d.line([(tx + tw * 0.2, ty + th * 0.4), (tx + tw * 0.6, ty + th * 0.5)], fill=rgba((255, 216, 138), rng.randrange(60, 130)), width=2)
    for side in (0, 1):
        edge = 0 if side == 0 else W
        sign = 1 if side == 0 else -1
        for k in range(7):
            bx = edge + sign * (40 + k * 26)
            bh = 140 + (k * 53) % 120
            col = (12, 58, 62) if k % 2 == 0 else (18, 82, 74)
            pts = [(bx, floor_y + 12), (bx + sign * 10, floor_y + 10 - bh), (bx + sign * 42, floor_y + 14 - bh * 0.72), (bx + sign * 30, floor_y + 14)]
            d.polygon(pts, fill=rgba(col, 255))
            d.line([pts[1], pts[2]], fill=rgba((86, 190, 160), 190), width=3)
            for j in range(5):
                d.line([(bx + sign * (8 + j * 6), floor_y - j * 22), (bx + sign * (22 + j * 6), floor_y - j * 22 - 8)], fill=rgba((48, 140, 124), 160), width=2)
    for cx, col in ((250, (255, 106, 122)), (1430, (255, 150, 120)), (1080, (255, 106, 122))):
        for j in range(7):
            rng = random.Random(cx + j)
            bx = cx + rng.randrange(-60, 60)
            by = floor_y + rng.randrange(-4, 30)
            hh = rng.randrange(28, 80)
            d.line([(bx, by), (bx + rng.randrange(-12, 12), by - hh)], fill=rgba(col, 220), width=rng.choice([4, 5, 6]))
            d.line([(bx, by), (bx - 14 + rng.randrange(-4, 4), by - hh * 0.7)], fill=rgba((255, 190, 170), 180), width=3)
    sky = floor_grain(sky, floor_y, seed=23, amount=6, tint=(120, 220, 220))
    return vignette(sky, 0.55, (2, 10, 24))


def atlantis_dynamic(static_img, phase):
    frame = static_img.copy()
    caust = new_rgba()
    dc = ImageDraw.Draw(caust)
    for k in range(18):
        x = ((k * 137 + phase * 220) % (W + 320)) - 160
        w = 260 + (k % 4) * 90
        y = 40 + k * 46
        for j in range(3):
            oy = math.sin(phase * math.tau * 2 + k * 0.7 + j) * 22
            dc.arc([x - w // 2, y + oy, x + w // 2, y + oy + 78], 200, 340, fill=rgba((80, 230, 225), 26), width=5)
    frame = add(frame, blur(caust, 3.0), 0.85)
    bubbles = new_rgba()
    db = ImageDraw.Draw(bubbles)
    rng = random.Random(1234)
    for i in range(90):
        x = rng.uniform(0, W)
        sp = rng.uniform(0.35, 1.0)
        y = H - ((rng.uniform(0, H) + phase * H * sp) % (H + 80)) + 40
        x += math.sin(phase * math.tau * (1 + sp) + i) * 16
        r = rng.uniform(2, 7)
        a = rng.randrange(70, 190)
        db.ellipse([x - r, y - r, x + r, y + r], outline=rgba((170, 252, 246), a), width=2)
        db.ellipse([x - r * 0.35, y - r * 0.5, x - r * 0.05, y - r * 0.2], fill=rgba((240, 255, 255), a))
    frame = over(frame, bubbles)
    jellies = new_rgba()
    dj = ImageDraw.Draw(jellies)
    for k in range(5):
        rng = random.Random(300 + k)
        cx = (rng.uniform(100, W - 100) + math.sin(phase * math.tau + k) * 40) % W
        cy = 200 + k * 90 + math.sin(phase * math.tau * 1.5 + k * 1.3) * 36
        pulse = 1.0 + 0.12 * math.sin(phase * math.tau * 2 + k)
        rw = rng.uniform(28, 46) * pulse
        rh = rw * 0.62
        col = rng.choice([(160, 255, 232), (255, 150, 190), (160, 190, 255)])
        dj.pieslice([cx - rw, cy - rh, cx + rw, cy + rh], 180, 360, fill=rgba(col, 120))
        dj.ellipse([cx - rw, cy - rh * 0.4, cx + rw, cy + rh * 0.45], fill=rgba(col, 60))
        for t in range(4):
            tx = cx - rw * 0.6 + t * rw * 0.4
            dj.line([(tx, cy + rh * 0.3), (tx + math.sin(phase * math.tau * 2 + t) * 12, cy + rh + 52)], fill=rgba(col, 90), width=2)
    frame = add(frame, blur(jellies, 1.6), 0.85)
    fish = new_rgba()
    df = ImageDraw.Draw(fish)
    for school in range(3):
        lead = (phase * (260 + school * 80) + school * 620) % (W + 300) - 150
        for k in range(18):
            fx = lead + (k * 23 - 190) % 420 - 120
            fy = 260 + school * 150 + math.sin(k * 1.7 + phase * math.tau * 2 + school) * 26
            col = [(255, 190, 96), (140, 236, 255), (255, 122, 150)][school]
            df.polygon([(fx - 10, fy), (fx + 8, fy - 6), (fx + 8, fy + 6)], fill=rgba(col, 210))
            df.polygon([(fx - 8, fy), (fx - 18, fy - 6), (fx - 18, fy + 6)], fill=rgba(col, 160))
    frame = over(frame, fish)
    wisps = new_rgba()
    dw = ImageDraw.Draw(wisps)
    rng = random.Random(444)
    for i in range(70):
        x = (rng.uniform(0, W) + math.sin(phase * math.tau + i) * 30) % W
        y = (rng.uniform(0, H) + phase * rng.uniform(30, 120)) % H
        tw = 0.4 + 0.6 * math.sin(phase * math.tau * 2 + i * 1.3) ** 2
        r = rng.uniform(2, 5)
        dw.ellipse([x - r * 2, y - r * 2, x + r * 2, y + r * 2], fill=rgba((120, 255, 230), int(60 * tw)))
        dw.ellipse([x - r, y - r, x + r, y + r], fill=rgba((220, 255, 250), int(155 * tw)))
    frame = add(frame, blur(wisps, 1.2), 0.9)
    return frame


def foundry_static():
    sky = gradient(W, H, [(0.0, "#101a24"), (0.24, "#1d2a36"), (0.45, "#3a3640"), (0.58, "#7a4636"), (0.68, "#c26438"), (0.74, "#5a3230"), (1.0, "#120e10")], step=7)
    haze = new_rgba()
    dh = ImageDraw.Draw(haze)
    for k in range(9):
        y = 180 + k * 36
        dh.rectangle([0, y, W, y + 16], fill=rgba((255, 150, 80), 12))
    sky = add(sky, blur(haze, 12), 1.0)
    skyline = new_rgba()
    dsl = ImageDraw.Draw(skyline)
    rng = random.Random(55)
    for i in range(24):
        x = i * 76 + rng.randrange(-20, 20)
        w = rng.randrange(42, 96)
        h = rng.randrange(110, 340)
        dsl.rectangle([x, 690 - h, x + w, 720], fill=rgba((26, 32, 40), 255))
        for r in range(h // 28):
            for c in range(w // 18):
                if rng.random() < 0.28:
                    dsl.rectangle([x + 8 + c * 18, 690 - h + 10 + r * 28, x + 14 + c * 18, 690 - h + 16 + r * 28], fill=rgba((255, 190, 100), rng.randrange(70, 160)))
    for sx in (240, 760, 1240, 1480):
        dsl.rectangle([sx, 220, sx + 34, 700], fill=rgba((24, 28, 36), 255))
        dsl.rectangle([sx - 8, 210, sx + 42, 226], fill=rgba((40, 46, 54), 255))
        for k in range(4):
            rng2 = random.Random(sx + k)
            ox = sx + 17 + math.sin(k * 2 + sx) * 40
            oy = 150 - k * 44
            dsl.ellipse([ox - 30, oy - 30, ox + 30, oy + 30], fill=rgba((62, 58, 60), 150))
            dsl.ellipse([ox - 16, oy - 16, ox + 16, oy + 16], fill=rgba((30, 30, 36), 120))
    dsl.rectangle([640, 300, 720, 700], fill=rgba((28, 32, 40), 255))
    dsl.pieslice([640, 230, 720, 370], 180, 360, fill=rgba((38, 44, 52), 255))
    dsl.ellipse([662, 296, 698, 332], outline=rgba((230, 170, 90), 230), width=4)
    dsl.line([(680, 314), (680, 286)], fill=rgba((230, 170, 90), 230), width=3)
    dsl.line([(680, 314), (704, 314)], fill=rgba((230, 170, 90), 230), width=3)
    sky = over(sky, skyline)
    gantry = new_rgba()
    dg = ImageDraw.Draw(gantry)
    for y in (330, 410):
        dg.line([(0, y), (W, y)], fill=rgba((38, 36, 42), 255), width=10)
        for k in range(18):
            dg.line([(k * 100, y), (k * 100 + 50, y + 80)], fill=rgba((44, 42, 48), 230), width=4)
            dg.line([(k * 100 + 100, y), (k * 100 + 50, y + 80)], fill=rgba((44, 42, 48), 230), width=4)
    for x in range(60, W, 180):
        dg.rectangle([x, 322, x + 14, 720], fill=rgba((34, 34, 40), 255))
    sky = over(sky, gantry)
    pipes = new_rgba()
    dp = ImageDraw.Draw(pipes)
    for k in range(9):
        y = 470 + k * 22
        col = (150, 96, 58) if k % 2 == 0 else (92, 88, 92)
        dp.line([(0, y), (260 + (k % 3) * 40, y)], fill=rgba(col, 255), width=12)
        dp.line([(0, y - 3), (260, y - 3)], fill=rgba((236, 170, 110), 170), width=3)
        dp.line([(W, y - 20), (W - 280 - (k % 4) * 30, y - 20)], fill=rgba(col, 255), width=12)
        dp.line([(W, y - 23), (W - 280, y - 23)], fill=rgba((236, 170, 110), 170), width=3)
    for vx in (150, 360, 1310, 1520):
        dp.ellipse([vx - 36, 600, vx + 36, 672], fill=rgba((116, 104, 92), 255), outline=rgba((44, 40, 44), 255), width=5)
        dp.ellipse([vx - 24, 612, vx + 24, 660], fill=rgba((60, 56, 58), 255), outline=rgba((210, 150, 90), 200), width=3)
        dp.line([(vx - 16, 636), (vx + 16, 636)], fill=rgba((210, 170, 110), 230), width=4)
        dp.line([(vx, 620), (vx, 652)], fill=rgba((210, 170, 110), 230), width=4)
    sky = over(sky, pipes)
    cog_layer = new_rgba()
    dc = ImageDraw.Draw(cog_layer)
    def gear(cx, cy, r, teeth, col, rim):
        pts = []
        for i in range(teeth * 2):
            a = i / (teeth * 2) * math.tau
            rr = r * (1.0 if i % 2 == 0 else 0.82)
            pts.append((cx + math.cos(a) * rr, cy + math.sin(a) * rr))
        dc.polygon(pts, fill=rgba(col, 255))
        dc.ellipse([cx - r * 0.68, cy - r * 0.68, cx + r * 0.68, cy + r * 0.68], fill=rgba((60, 52, 52), 255))
        dc.ellipse([cx - r * 0.26, cy - r * 0.26, cx + r * 0.26, cy + r * 0.26], fill=rgba(rim, 255))
        for k in range(6):
            a = k / 6 * math.tau
            dc.ellipse([cx + math.cos(a) * r * 0.48 - r * 0.13, cy + math.sin(a) * r * 0.48 - r * 0.13, cx + math.cos(a) * r * 0.48 + r * 0.13, cy + math.sin(a) * r * 0.48 + r * 0.13], fill=rgba((32, 34, 40), 255))
    gear(360, 610, 170, 14, (132, 92, 60), (210, 152, 92))
    gear(1150, 620, 190, 16, (94, 88, 90), (200, 146, 94))
    gear(560, 680, 92, 10, (110, 82, 62), (206, 152, 100))
    gear(1000, 664, 110, 12, (86, 84, 90), (196, 144, 98))
    sky = over(sky, cog_layer)
    return sky


def foundry_static2():
    base = foundry_static()
    floor_y = 704
    d = ImageDraw.Draw(base, "RGBA")
    for y in range(floor_y, H):
        f = (y - floor_y) / (H - floor_y)
        c = tuple(int(a + (b - a) * f) for a, b in zip((74, 68, 68), (28, 26, 30)))
        d.line([(0, y), (W, y)], fill=rgba(c, 255))
    for r in range(9):
        f = (r / 8) ** 0.8
        y = int(floor_y + f * (H - floor_y))
        d.line([(0, y), (W, y)], fill=rgba((20, 18, 22), 200), width=3)
        d.line([(0, y - 4), (W, y - 4)], fill=rgba((150, 126, 104), 70), width=2)
    for i in range(-2, 14):
        xt = i * 130
        xb = W / 2 + (i - 6) * 205
        d.line([(xt, floor_y), (xb, H)], fill=rgba((22, 20, 24), 170), width=3)
    for k in range(32):
        rng = random.Random(410 + k)
        x = rng.randrange(0, W - 20)
        y = rng.randrange(floor_y + 10, H - 10)
        for r in range(3):
            for c in range(3):
                d.ellipse([x + c * 9, y + r * 7, x + c * 9 + 4, y + r * 7 + 4], fill=rgba((150, 132, 112), 170))
    for x0 in range(-10, W, 120):
        d.polygon([(x0, H - 30), (x0 + 56, H - 30), (x0 + 78, H), (x0 + 22, H)], fill=rgba((230, 168, 40), 190))
        d.polygon([(x0 + 48, H - 30), (x0 + 78, H - 30), (x0 + 100, H), (x0 + 70, H)], fill=rgba((26, 24, 26), 200))
    for k in range(10):
        x = 100 + k * 170
        d.rectangle([x, floor_y + 44, x + 220, floor_y + 78], fill=rgba((18, 18, 22), 150))
        d.line([(x, floor_y + 44), (x + 220, floor_y + 44)], fill=rgba((255, 150, 60), 90), width=2)
    base = floor_grain(base, floor_y, seed=33, amount=8, tint=(255, 210, 170))
    glow = new_rgba()
    dgl = ImageDraw.Draw(glow)
    for vx in (170, 520, 1320, 1500):
        dgl.ellipse([vx - 150, 600, vx + 150, 760], fill=rgba((255, 118, 42), 46))
    base = add(base, blur(glow, 34), 0.9)
    for k in range(14):
        rng = random.Random(1700 + k)
        x = rng.randrange(60, W - 120)
        y = rng.randrange(floor_y + 26, H - 30)
        d2 = ImageDraw.Draw(base, "RGBA")
        d2.line([(x, y), (x + rng.randrange(30, 90), y + rng.randrange(-6, 6))], fill=rgba((255, 132, 48), rng.randrange(50, 120)), width=2)
    return vignette(base, 0.46, (10, 8, 12))


def foundry_dynamic(static_img, phase):
    frame = static_img.copy()
    gears = new_rgba()
    dg = ImageDraw.Draw(gears)
    def rot_gear(cx, cy, r, teeth, col, rim, ang):
        pts = []
        for i in range(teeth * 2):
            a = i / (teeth * 2) * math.tau + ang
            rr = r * (1.0 if i % 2 == 0 else 0.82)
            pts.append((cx + math.cos(a) * rr, cy + math.sin(a) * rr))
        dg.polygon(pts, fill=rgba(col, 235))
        dg.ellipse([cx - r * 0.62, cy - r * 0.62, cx + r * 0.62, cy + r * 0.62], fill=rgba((48, 42, 44), 235))
        dg.ellipse([cx - r * 0.22, cy - r * 0.22, cx + r * 0.22, cy + r * 0.22], fill=rgba(rim, 245))
        for k in range(6):
            a = k / 6 * math.tau + ang
            dg.ellipse([cx + math.cos(a) * r * 0.44 - r * 0.11, cy + math.sin(a) * r * 0.44 - r * 0.11, cx + math.cos(a) * r * 0.44 + r * 0.11, cy + math.sin(a) * r * 0.44 + r * 0.11], fill=rgba((28, 28, 34), 240))
    rot_gear(990, 600, 72, 10, (112, 86, 64), (230, 170, 100), phase * math.tau)
    rot_gear(700, 640, 46, 8, (96, 80, 72), (214, 156, 98), -phase * math.tau * 1.4)
    frame = over(frame, gears)
    steam = new_rgba()
    ds = ImageDraw.Draw(steam)
    for vent, vy in ((260, 670), (700, 690), (1420, 668), (1180, 690)):
        for k in range(8):
            p = (phase + k / 8.0) % 1.0
            x = vent + math.sin(p * 5 + k) * 26 * p
            y = vy - p * 210
            r = 10 + p * 46
            a = int(90 * (1 - p) ** 1.4)
            ds.ellipse([x - r, y - r * 0.8, x + r, y + r * 0.8], fill=rgba((198, 190, 186), a))
    frame = over(frame, blur(steam, 2.0))
    embers = new_rgba()
    de = ImageDraw.Draw(embers)
    rng = random.Random(808)
    for i in range(120):
        x = (rng.uniform(0, W) + phase * rng.uniform(60, 160) + math.sin(phase * math.tau * 2 + i) * 24) % W
        y = (rng.uniform(0, H) - phase * rng.uniform(140, 420)) % H
        r = rng.choice([2, 2, 3])
        c = rng.choice([(255, 168, 70), (255, 114, 42), (255, 210, 122)])
        de.ellipse([x - r, y - r, x + r, y + r], fill=rgba(c, rng.randrange(130, 240)))
    frame = add(frame, blur(embers, 1.0), 1.0)
    furnace = new_rgba()
    dfr = ImageDraw.Draw(furnace)
    for vx in (170, 520, 1320, 1500):
        flick = 0.75 + 0.25 * math.sin(phase * math.tau * 2 + vx)
        r = int(150 * flick)
        dfr.ellipse([vx - r, 658 - r * 0.6, vx + r, 658 + r * 0.6], fill=rgba((255, 120, 46), 22))
    frame = add(frame, blur(furnace, 26), 0.9)
    sparks = new_rgba()
    dsp = ImageDraw.Draw(sparks)
    rng = random.Random(919)
    for i in range(34):
        x = rng.randrange(0, W)
        y = rng.randrange(720, H - 10)
        tw = max(0.0, math.sin(phase * math.tau * 2 + i * 1.7))
        if tw > 0.4:
            dsp.line([(x - 12, y), (x + 12, y)], fill=rgba((255, 206, 130), int(tw * 150)), width=2)
    return add(frame, blur(sparks, 1.2), 0.9)


def hollow_static():
    sky = gradient(W, H, [(0.0, "#0c0820"), (0.25, "#1a1238"), (0.48, "#30204e"), (0.64, "#4a345e"), (0.72, "#1a1230"), (1.0, "#0a0814")], step=7)
    sky = vignette(sky, 0.45, (8, 4, 16))
    clouds = new_rgba()
    cloud_layer(clouds, 0.0, 88, 190, 7, 220, (72, 58, 104), (32, 24, 56), alpha=120)
    cloud_layer(clouds, 0.0, 95, 310, 6, 250, (108, 88, 144), (48, 36, 78), alpha=90)
    sky = over(sky, clouds)
    glow = new_rgba()
    dg = ImageDraw.Draw(glow)
    for r, a in ((280, 16), (210, 24), (150, 38)):
        dg.ellipse([1255 - r, 225 - r, 1255 + r, 225 + r], fill=rgba((186, 168, 232), a))
    sky = add(sky, blur(glow, 36), 1.0)
    moon = new_rgba()
    dm = ImageDraw.Draw(moon)
    dm.ellipse([1110, 80, 1400, 370], fill=rgba((232, 224, 200), 250))
    dm.ellipse([1150, 120, 1270, 220], fill=rgba((208, 198, 176), 70))
    dm.ellipse([1250, 230, 1350, 330], fill=rgba((204, 194, 170), 70))
    dm.ellipse([1170, 210, 1218, 250], fill=rgba((240, 234, 214), 80))
    sky = over(sky, moon)
    stars = new_rgba()
    starfield(stars, 0.0, 130, 350, 21, tint=(220, 206, 255))
    sky = add(sky, stars, 0.8)
    forest = new_rgba()
    df = ImageDraw.Draw(forest)
    rng = random.Random(33)
    for layer, col, base_y, hh, count in ((0, (32, 24, 52), 630, 170, 34), (1, (18, 12, 34), 670, 260, 26)):
        for i in range(count):
            x = i * (W / count) + rng.randrange(-20, 20)
            h = hh * rng.uniform(0.6, 1.2)
            df.rectangle([x - 5, base_y - h, x + 5, base_y + 80], fill=rgba(col, 255))
            for k in range(5):
                by = base_y - h + k * h * 0.16
                ln = h * (0.25 + 0.08 * k)
                df.line([(x, by + 20), (x - ln, by - 14)], fill=rgba(col, 255), width=max(3, int(8 - k)))
                df.line([(x, by + 14), (x + ln * 0.9, by - 22)], fill=rgba(col, 255), width=max(3, int(8 - k)))
    sky = over(sky, forest)
    manor = new_rgba()
    dmn = ImageDraw.Draw(manor)
    dmn.polygon([(0, 740), (0, 420), (150, 360), (320, 420), (520, 360), (690, 430), (740, 740)], fill=rgba((24, 18, 40), 255))
    dmn.rectangle([120, 470, 240, 700], fill=rgba((28, 22, 46), 255))
    dmn.polygon([(100, 470), (180, 390), (260, 470)], fill=rgba((18, 14, 34), 255))
    dmn.rectangle([300, 500, 440, 700], fill=rgba((26, 20, 44), 255))
    dmn.polygon([(285, 500), (370, 410), (455, 500)], fill=rgba((16, 12, 32), 255))
    dmn.rectangle([330, 370, 354, 440], fill=rgba((20, 16, 38), 255))
    for wx, wy in ((150, 520), (190, 520), (330, 540), (382, 540), (330, 610), (382, 610), (560, 560), (620, 520)):
        dmn.rectangle([wx, wy, wx + 22, wy + 30], fill=rgba((252, 170, 66), 235))
        dmn.line([(wx + 11, wy), (wx + 11, wy + 30)], fill=rgba((80, 48, 30), 255), width=2)
        dmn.line([(wx, wy + 15), (wx + 22, wy + 15)], fill=rgba((80, 48, 30), 255), width=2)
    dmn.rectangle([1220, 500, 1450, 720], fill=rgba((22, 16, 38), 255))
    dmn.polygon([(1200, 500), (1335, 400), (1470, 500)], fill=rgba((14, 10, 30), 255))
    dmn.rectangle([1290, 330, 1330, 440], fill=rgba((18, 12, 34), 255))
    dmn.polygon([(1280, 340), (1310, 270), (1340, 340)], fill=rgba((14, 10, 30), 255))
    for wx, wy in ((1250, 550), (1310, 550), (1370, 550), (1250, 630), (1310, 630), (1370, 630)):
        dmn.rectangle([wx, wy, wx + 22, wy + 30], fill=rgba((140, 255, 90), 220) if (wx + wy) % 3 == 0 else rgba((252, 170, 66), 230))
    sky = over(sky, manor)
    fence = new_rgba()
    dfn = ImageDraw.Draw(fence)
    for x in range(0, W, 34):
        h = 96 + ((x * 17) % 30)
        dfn.polygon([(x, 720), (x + 6, 720 - h), (x + 14, 720 - h + 14), (x + 20, 720)], fill=rgba((26, 20, 36), 255))
        dfn.line([(x + 6, 720 - h), (x + 14, 720 - h + 14)], fill=rgba((118, 104, 132), 190), width=2)
    dfn.rectangle([0, 660, W, 668], fill=rgba((28, 22, 40), 255))
    dfn.rectangle([0, 690, W, 698], fill=rgba((28, 22, 40), 255))
    sky = over(sky, fence)
    return sky


def hollow_static2():
    base = hollow_static()
    floor_y = 712
    d = ImageDraw.Draw(base, "RGBA")
    for y in range(floor_y, H):
        f = (y - floor_y) / (H - floor_y)
        c = tuple(int(a + (b - a) * f) for a, b in zip((38, 34, 56), (14, 12, 24)))
        d.line([(0, y), (W, y)], fill=rgba(c, 255))
    rows = 8
    for r in range(rows + 1):
        f = (r / rows) ** 0.8
        y = floor_y + f * (H - floor_y)
        seg_w = 84 + r * 10
        off = (r % 2) * seg_w * 0.5
        d.line([(0, int(y)), (W, int(y))], fill=rgba((10, 8, 18), 190), width=max(2, int(1 + f * 2)))
        for x in range(-int(seg_w), W + int(seg_w), int(seg_w)):
            d.line([(x + off, y), (x + off - 8 - f * 12, y + (H - floor_y) / rows)], fill=rgba((10, 8, 18), 160), width=max(1, int(f * 2)))
        for k in range(10):
            rng = random.Random(r * 31 + k)
            x = rng.randrange(0, W)
            py = y + rng.randrange(0, max(1, int((H - floor_y) / rows)))
            pw = rng.randrange(20, 70)
            d.ellipse([x, py, x + pw, py + rng.randrange(4, 12)], fill=rgba((96, 92, 128), rng.randrange(16, 42)))
    for k, (px, py, pw) in enumerate(((300, 770, 210), (890, 840, 280), (1320, 760, 180), (590, 890, 180))):
        d.ellipse([px - pw, py - pw * 0.16, px + pw, py + pw * 0.18], fill=rgba((8, 8, 18), 170))
        d.ellipse([px - pw * 0.82, py - pw * 0.12, px + pw * 0.8, py + pw * 0.1], fill=rgba((64, 100, 136), 80))
        d.ellipse([px - pw * 0.55, py - pw * 0.08, px + pw * 0.2, py + pw * 0.03], fill=rgba((190, 220, 255), 70))
    for k in range(30):
        rng = random.Random(600 + k)
        x = rng.randrange(0, W)
        y = rng.randrange(floor_y + 10, H - 6)
        col = rng.choice([(210, 110, 50), (168, 78, 44), (232, 168, 74), (120, 74, 54)])
        w = rng.randrange(9, 22)
        d.polygon([(x, y), (x + w * 0.55, y - w * 0.35), (x + w, y + w * 0.08), (x + w * 0.45, y + w * 0.4)], fill=rgba(col, rng.randrange(140, 230)))
    for px, py in ((120, 726), (1540, 732), (420, 780), (1220, 742)):
        d.ellipse([px - 28, py - 22, px + 28, py + 22], fill=rgba((226, 116, 34), 255))
        d.ellipse([px - 24, py - 30, px + 24, py + 10], fill=rgba((240, 140, 50), 255))
        d.polygon([(px, py - 34), (px + 8, py - 20), (px - 8, py - 20)], fill=rgba((88, 128, 52), 255))
        d.polygon([(px - 14, py - 6), (px - 4, py - 14), (px - 2, py - 2)], fill=rgba((60, 24, 14), 255))
        d.polygon([(px + 14, py - 6), (px + 4, py - 14), (px + 2, py - 2)], fill=rgba((60, 24, 14), 255))
        d.rectangle([px - 10, py + 4, px + 10, py + 9], fill=rgba((60, 24, 14), 255))
    base = floor_grain(base, floor_y, seed=57, amount=7, tint=(190, 176, 220))
    return vignette(base, 0.55, (6, 4, 14))


def hollow_dynamic(static_img, phase):
    frame = static_img.copy()
    clouds = new_rgba()
    cloud_layer(clouds, phase, 105, 250, 5, 240, (82, 66, 118), (26, 20, 46), alpha=120, speed=0.7)
    frame = over(frame, clouds)
    fog = new_rgba()
    df = ImageDraw.Draw(fog)
    for k in range(7):
        y = 660 + k * 34
        x = ((k * 311 + phase * (180 + k * 40)) % (W + 500)) - 250
        w = 380 + (k % 3) * 160
        df.ellipse([x, y - 38, x + w, y + 52], fill=rgba((104, 84, 148), 30))
    frame = over(frame, blur(fog, 16))
    bats = new_rgba()
    db = ImageDraw.Draw(bats)
    for k in range(12):
        bx = (k * 179 + phase * 260) % (W + 120) - 60
        by = 170 + (k * 53) % 240 + math.sin(phase * math.tau * 2 + k) * 28
        flap = math.sin(phase * math.tau * 6 + k * 1.3) * 11
        col = rgba((16, 10, 26), 235)
        db.polygon([(bx - 16, by - flap), (bx - 4, by), (bx - 8, by + 6)], fill=col)
        db.polygon([(bx + 16, by - flap), (bx + 4, by), (bx + 8, by + 6)], fill=col)
        db.ellipse([bx - 4, by - 4, bx + 4, by + 4], fill=col)
    frame = over(frame, bats)
    pump = new_rgba()
    dp = ImageDraw.Draw(pump)
    for i, (px, py) in enumerate(((120, 726), (1540, 732), (420, 780), (1220, 742))):
        flick = 0.7 + 0.3 * math.sin(phase * math.tau * 3 + i * 2.1)
        r = int(72 * flick)
        dp.ellipse([px - r, py - r * 0.8, px + r, py + r * 0.8], fill=rgba((255, 132, 40), int(58 * flick)))
        dp.polygon([(px - 12, py - 4), (px - 3, py + 3), (px - 8, py + 9)], fill=rgba((255, 226, 120), int(200 * flick)))
    frame = add(frame, blur(pump, 10), 0.9)
    wisps = new_rgba()
    dw = ImageDraw.Draw(wisps)
    cols = [(140, 255, 110), (160, 230, 255), (255, 176, 96)]
    for k in range(9):
        rng = random.Random(700 + k)
        x = (rng.uniform(80, W - 80) + math.sin(phase * math.tau + k) * 90) % W
        y = 360 + k * 46 + math.sin(phase * math.tau * 1.5 + k * 2) * 48
        col = cols[k % 3]
        r = 9 + 4 * math.sin(phase * math.tau * 2 + k)
        for j in range(3):
            rr = r * (1.6 - j * 0.4)
            dw.ellipse([x - rr, y - rr, x + rr, y + rr], fill=rgba(col, 26 + j * 16))
        dw.ellipse([x - 3, y - 3, x + 3, y + 3], fill=rgba((250, 255, 236), 220))
    frame = add(frame, blur(wisps, 2.0), 0.9)
    leaves = new_rgba()
    dl = ImageDraw.Draw(leaves)
    rng = random.Random(733)
    for i in range(56):
        x = (rng.uniform(0, W) + phase * rng.uniform(160, 380) + math.sin(phase * math.tau * 2 + i) * 34) % W
        y = (rng.uniform(0, H) + phase * rng.uniform(180, 420)) % H
        s = rng.choice([4, 5, 6, 7])
        col = rng.choice([(220, 110, 48), (168, 78, 44), (232, 168, 74)])
        ang = phase * math.tau * 2 + i
        dx, dy = math.cos(ang) * s, math.sin(ang) * s * 0.5
        dl.polygon([(x - dx, y - dy), (x + dy, y - dx * 0.5), (x + dx, y + dy), (x - dy, y + dx * 0.5)], fill=rgba(col, rng.randrange(160, 230)))
    frame = over(frame, leaves)
    flash = max(0.0, math.sin(phase * math.tau)) ** 8
    if flash > 0.02:
        veil = Image.new("RGBA", (W, H), (156, 184, 255, int(42 * flash)))
        frame = add(frame, veil, 1.0)
    return frame


def orbital_static():
    sky = gradient(W, H, [(0.0, "#02040c"), (0.28, "#040814"), (0.52, "#081228"), (0.7, "#0a1630"), (0.78, "#06101e"), (1.0, "#03060e")], step=6)
    neb = new_rgba()
    dn = ImageDraw.Draw(neb)
    for k in range(7):
        rng = random.Random(10 + k)
        x = rng.randrange(100, W - 100)
        y = rng.randrange(40, 420)
        rw = rng.randrange(150, 380)
        col = [(70, 54, 170), (30, 110, 150), (140, 54, 140)][k % 3]
        dn.ellipse([x - rw, y - rw * 0.45, x + rw, y + rw * 0.45], fill=rgba(col, 28))
    sky = add(sky, blur(neb, 36), 0.8)
    stars = new_rgba()
    starfield(stars, 0.0, 420, 650, 77, tint=(210, 230, 255), sizes=(1, 2))
    sky = add(sky, stars, 1.0)
    earth = new_rgba()
    de = ImageDraw.Draw(earth)
    cx, cy, r = 1080, 930, 560
    de.ellipse([cx - r, cy - r, cx + r, cy + r], fill=rgba((24, 82, 156), 255))
    de.ellipse([cx - r, cy - r, cx + r, cy + r], outline=rgba((128, 206, 255), 230), width=10)
    for pts, col in (
        ([(760, 560), (860, 500), (990, 520), (1040, 600), (940, 680), (820, 650)], (56, 150, 88)),
        ([(1100, 500), (1240, 470), (1360, 560), (1280, 650), (1140, 620)], (64, 142, 82)),
        ([(980, 690), (1100, 670), (1180, 750), (1050, 800)], (72, 152, 90)),
        ([(1380, 690), (1500, 650), (1640, 720), (1560, 850)], (58, 134, 82)),
    ):
        de.polygon(pts, fill=rgba(col, 235))
    clouds_e = new_rgba()
    dce = ImageDraw.Draw(clouds_e)
    for k in range(34):
        rng = random.Random(40 + k)
        x = 640 + rng.random() * 840
        y = 480 + rng.random() * 280
        rw = rng.randrange(34, 86)
        rh = rng.randrange(5, 14)
        for j in range(3):
            dce.ellipse([x - rw + j * rw * 0.4, y - rh + j * 3, x + rw * 0.6 + j * rw * 0.4, y + rh + j * 3], fill=rgba((232, 246, 255), rng.randrange(55, 105)))
    for k in range(36):
        rng = random.Random(90 + k)
        x = 650 + rng.random() * 850
        y = 620 + rng.random() * 240
        de.rectangle([x, y, x + rng.randrange(2, 5), y + 2], fill=rgba((255, 214, 130), rng.randrange(120, 230)))
    sky = over(sky, earth)
    sky = over(sky, clouds_e)
    rim = new_rgba()
    dr = ImageDraw.Draw(rim)
    dr.arc([cx - r, cy - r, cx + r, cy + r], 190, 350, fill=rgba((160, 226, 255), 170), width=16)
    sky = add(sky, blur(rim, 12), 0.8)
    station = new_rgba()
    ds = ImageDraw.Draw(station)
    sx, sy = 420, 270
    ds.ellipse([sx - 230, sy - 62, sx + 230, sy + 62], outline=rgba((150, 166, 190), 220), width=14)
    ds.ellipse([sx - 120, sy - 32, sx + 120, sy + 32], outline=rgba((92, 108, 136), 220), width=10)
    ds.line([(sx - 230, sy), (sx + 230, sy)], fill=rgba((116, 132, 160), 230), width=5)
    ds.line([(sx, sy - 62), (sx, sy + 62)], fill=rgba((116, 132, 160), 230), width=5)
    for k in range(4):
        a = k * math.pi / 2
        ds.rectangle([sx + math.cos(a) * 64 - 8, sy + math.sin(a) * 64 - 8, sx + math.cos(a) * 64 + 8, sy + math.sin(a) * 64 + 8], fill=rgba((236, 176, 84), 235))
    moon = new_rgba()
    dmo = ImageDraw.Draw(moon)
    dmo.ellipse([1420, 110, 1530, 220], fill=rgba((188, 194, 208), 240))
    dmo.ellipse([1440, 130, 1476, 166], fill=rgba((154, 160, 176), 170))
    dmo.ellipse([1486, 166, 1512, 192], fill=rgba((152, 160, 176), 160))
    sky = over(sky, station)
    sky = over(sky, moon)
    return sky


def orbital_static2():
    base = orbital_static()
    floor_y = 704
    d = ImageDraw.Draw(base, "RGBA")
    for y in range(floor_y, H):
        f = (y - floor_y) / (H - floor_y)
        c = tuple(int(a + (b - a) * f) for a, b in zip((44, 58, 78), (14, 20, 32)))
        d.line([(0, y), (W, y)], fill=rgba(c, 255))
    for r in range(9):
        f = (r / 8) ** 0.82
        y = int(floor_y + f * (H - floor_y))
        d.line([(0, y), (W, y)], fill=rgba((8, 14, 24), 220), width=3)
        d.line([(0, y - 4), (W, y - 4)], fill=rgba((150, 200, 230), 60), width=2)
    for i in range(-2, 16):
        xt = i * 118
        xb = W / 2 + (i - 7) * 186
        d.line([(xt, floor_y), (xb, H)], fill=rgba((8, 14, 24), 190), width=3)
    for k in range(28):
        rng = random.Random(520 + k)
        x = rng.randrange(0, W)
        y = rng.randrange(floor_y + 20, H - 16)
        d.rectangle([x, y, x + rng.randrange(24, 70), y + 3], fill=rgba((20, 34, 52), 150))
    for x in (190, 790, 1380):
        for k in range(7):
            y = floor_y + 26 + k * 26
            w = 60 + k * 10
            d.line([(x - w, y), (x + w, y)], fill=rgba((60, 232, 255), 150), width=4)
            d.line([(x - w * 0.7, y), (x + w * 0.7, y)], fill=rgba((190, 250, 255), 150), width=2)
    for x in (30, W - 60):
        d.rectangle([x, floor_y - 70, x + 30, H], fill=rgba((36, 46, 62), 255))
        d.rectangle([x, floor_y - 70, x + 8, H], fill=rgba((120, 148, 178), 230))
        d.rectangle([x + 4, floor_y - 22, x + 26, floor_y + 4], fill=rgba((54, 232, 255), 180))
    for cx, cw, ch in ((60, 150, 120), (W - 220, 170, 150)):
        d.rectangle([cx, floor_y - ch, cx + cw, floor_y + 10], fill=rgba((38, 46, 62), 255))
        d.rectangle([cx + 12, floor_y - ch + 16, cx + cw - 12, floor_y - ch + 62], fill=rgba((26, 96, 122), 230))
        d.rectangle([cx + 18, floor_y - ch + 22, cx + cw - 18, floor_y - ch + 34], fill=rgba((80, 232, 255), 180))
        d.rectangle([cx + 18, floor_y - ch + 42, cx + cw - 60, floor_y - ch + 50], fill=rgba((255, 190, 80), 190))
    base = floor_grain(base, floor_y, seed=63, amount=6, tint=(150, 210, 255))
    return vignette(base, 0.5, (2, 6, 16))


def orbital_dynamic(static_img, phase):
    frame = static_img.copy()
    stars = new_rgba()
    starfield(stars, phase, 160, 560, 121, tint=(200, 230, 255))
    frame = add(frame, stars, 0.9)
    clouds = new_rgba()
    dc = ImageDraw.Draw(clouds)
    for k in range(8):
        rng = random.Random(140 + k)
        cx = 660 + rng.random() * 760 + math.sin(phase * math.tau + k) * 26
        cy = 490 + rng.random() * 240
        rw = rng.randrange(40, 90)
        dc.ellipse([cx - rw, cy - rw * 0.16, cx + rw, cy + rw * 0.16], fill=rgba((236, 248, 255), 38))
    frame = over(frame, blur(clouds, 2.0))
    shuttles = new_rgba()
    dsh = ImageDraw.Draw(shuttles)
    for k in range(4):
        rng = random.Random(170 + k)
        x = ((rng.uniform(0, W) + phase * rng.uniform(500, 900)) % (W + 300)) - 150
        y = 120 + k * 110 + math.sin(phase * math.tau + k) * 16
        dsh.polygon([(x - 24, y), (x + 16, y - 8), (x + 30, y), (x + 16, y + 8)], fill=rgba((196, 214, 234), 245))
        dsh.polygon([(x - 12, y - 4), (x - 36, y - 14), (x - 28, y)], fill=rgba((114, 156, 196), 235))
        col = [(255, 184, 74), (60, 232, 255), (255, 58, 138), (210, 240, 255)][k]
        dsh.line([(x - 24, y), (x - 90, y)], fill=rgba(col, 200), width=4)
        dsh.line([(x - 24, y), (x - 58, y)], fill=rgba((255, 255, 255), 200), width=2)
    frame = over(frame, shuttles)
    dots = new_rgba()
    dd = ImageDraw.Draw(dots)
    for k in range(40):
        rng = random.Random(200 + k)
        x = (rng.uniform(0, W) + phase * rng.uniform(40, 120)) % W
        y = (rng.uniform(420, H) + math.sin(phase * math.tau + k) * 12) % H
        dd.rectangle([x, y, x + 2, y + 2], fill=rgba((150, 236, 255), rng.randrange(70, 170)))
    frame = add(frame, dots, 0.8)
    strips = new_rgba()
    dstrip = ImageDraw.Draw(strips)
    pulse = 0.55 + 0.45 * math.sin(phase * math.tau)
    for x in (190, 790, 1380):
        for k in range(7):
            y = 730 + k * 26
            w = 60 + k * 10
            dstrip.line([(x - w, y), (x + w, y)], fill=rgba((60, 232, 255), int(45 * pulse)), width=8)
    frame = add(frame, blur(strips, 5), 1.0)
    glint = new_rgba()
    dg = ImageDraw.Draw(glint)
    tw = max(0.0, math.sin(phase * math.tau * 2))
    if tw > 0.1:
        x, y = 1560, 130
        ln = int(20 + tw * 40)
        dg.line([(x - ln, y), (x + ln, y)], fill=rgba((255, 234, 180), int(tw * 190)), width=2)
        dg.line([(x, y - ln), (x, y + ln)], fill=rgba((255, 234, 180), int(tw * 190)), width=2)
    frame = add(frame, blur(glint, 1.2), 0.9)
    ring = new_rgba()
    dring = ImageDraw.Draw(ring)
    for k in range(5):
        a = phase * math.tau * 0.35 + k * math.tau / 5
        x = 420 + math.cos(a) * 230
        y = 270 + math.sin(a) * 62
        r = 5 + 3 * math.sin(phase * math.tau * 3 + k)
        dring.ellipse([x - r * 2, y - r * 2, x + r * 2, y + r * 2], fill=rgba((60, 232, 255), 70))
        dring.ellipse([x - r, y - r, x + r, y + r], fill=rgba((236, 252, 255), 230))
    return add(frame, blur(ring, 1.4), 0.9)


SCENES = {
    "glacier_lagoon": (glacier_static, glacier_dynamic),
    "sky_archipelago": (sky_static2, sky_dynamic),
    "atlantis_depths": (atlantis_static, atlantis_dynamic),
    "steampunk_foundry": (foundry_static2, foundry_dynamic),
    "haunted_hollow": (hollow_static2, hollow_dynamic),
    "orbital_station": (orbital_static2, orbital_dynamic),
}


def main():
    only = set(__import__("sys").argv[1:])
    for name, (static_fn, dynamic_fn) in SCENES.items():
        if only and name not in only:
            continue
        base = texture_finish(static_fn(), len(name))
        render_loop(name, base, dynamic_fn)
        print(f"generated {name}")


if __name__ == "__main__":
    main()
