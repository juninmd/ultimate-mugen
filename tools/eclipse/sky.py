import numpy as np

W, H = 1280, 720
CENTER = (0.5, 0.35)
RADIUS = 0.105


def value_noise(x, y, seed):
    rng = np.random.default_rng(seed)
    grid = rng.random((256, 256))
    xi, yi = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - xi, y - yi
    fx, fy = fx * fx * fx * (fx * (fx * 6 - 15) + 10), fy * fy * fy * (fy * (fy * 6 - 15) + 10)
    at = lambda i, j: grid[(yi + j) & 255, (xi + i) & 255]
    top = at(0, 0) * (1 - fx) + at(1, 0) * fx
    bottom = at(0, 1) * (1 - fx) + at(1, 1) * fx
    return top * (1 - fy) + bottom * fy


def fbm(x, y, seed, octaves=6, gain=0.52, ridged=False):
    total, amplitude, norm = 0.0, 1.0, 0.0
    for octave in range(octaves):
        n = value_noise(x * 2**octave + 17.3 * octave, y * 2**octave + 9.1 * octave, seed + octave)
        total = total + amplitude * (1 - np.abs(2 * n - 1) if ridged else n)
        norm += amplitude
        amplitude *= gain
    return total / norm


def smooth(lo, hi, v):
    t = np.clip((v - lo) / (hi - lo), 0, 1)
    return t * t * (3 - 2 * t)


def ramp(t, stops):
    t = np.clip(t, 0, 1)
    xs = [s[0] for s in stops]
    return np.stack([np.interp(t, xs, [s[1][c] for s in stops]) for c in range(3)], -1)


def rgb(code):
    return tuple((int(code[i:i + 2], 16) / 255) ** 2.2 for i in (0, 2, 4))


def lerp(a, b, t):
    return a * (1 - t[..., None]) + np.asarray(b) * t[..., None]


def vortex(dx, dy, r, angle):
    twist = angle + 1.15 * np.log(r + 0.05)
    bend = fbm(dx * 2.6 + 70, dy * 3.4 + 70, 83, 4) * 1.5
    arms = fbm(np.cos(twist) * 2.0 + 40 + r * 2.8 + bend, np.sin(twist) * 2.0 + 40 + r * 2.8 - bend, 11, 7)
    warp = fbm(dx * 3 + 20 + arms * 1.6, dy * 5 + 20 - arms * 1.6, 23, 7)
    return arms * 0.45 + warp * 0.55


def sky():
    v, u = np.mgrid[0:H, 0:W]
    dx, dy = (u / W - CENTER[0]) * W / H, v / H - CENTER[1]
    r, angle = np.hypot(dx, dy), np.arctan2(dy, dx)
    clouds = vortex(dx, dy, r, angle)
    light = vortex(dx * 0.965, dy * 0.965, r * 0.965, angle)
    density = smooth(0.42, 0.60, clouds)
    edge = np.clip((clouds - light) * 9 + 0.5, 0, 1)
    base = ramp(r / 1.0, [(0, rgb("ff7a3a")), (0.16, rgb("b3223a")), (0.36, rgb("571440")), (0.65, rgb("22103a")), (1, rgb("0c0a1e"))])
    lit = ramp(r / 1.0, [(0, rgb("ffd9a0")), (0.18, rgb("ff7b45")), (0.38, rgb("c42c48")), (0.7, rgb("57224f")), (1, rgb("241a44"))])
    dark = ramp(r / 1.0, [(0, rgb("8a1d30")), (0.3, rgb("3d0f30")), (0.7, rgb("160b28")), (1, rgb("090716"))])
    image = lerp(base, lerp(dark, lit, edge ** 1.6), density * 0.92)
    stars = np.random.default_rng(5).random((H, W)) > 0.9988
    image += (stars * (1 - density) * smooth(0.35, 0.6, r))[..., None] * np.array([0.8, 0.8, 1.0])
    edge_distance = r - RADIUS
    rays = fbm(np.cos(angle) * 5 + 60, np.sin(angle) * 5 + 60, 41, 5, 0.6)
    rays = np.clip((rays - 0.36) * 3.2, 0, 1.6)
    outside = np.maximum(edge_distance, 0)
    corona = np.exp(-outside * 34) * (0.55 + rays) + np.exp(-outside * 8) * rays * 0.42 + np.exp(-outside * 3.1) * 0.10
    image += corona[..., None] * np.array([1.6, 0.52, 0.17])
    image += (np.exp(-np.abs(edge_distance) * 260) * 1.8)[..., None] * np.array([1.0, 0.72, 0.42])
    bead = np.hypot(dx - RADIUS * 0.72, dy + RADIUS * 0.70)
    image += (np.exp(-bead * 60) * 2.6 + 0.004 / (bead**2 * 60 + 0.004))[..., None] * np.array([1.0, 0.86, 0.62])
    disc = smooth(0.002, -0.002, edge_distance)
    image = lerp(image, np.array(rgb("08050f")), disc)
    image += (disc * smooth(0.72, 1.0, r / RADIUS))[..., None] * np.array([0.10, 0.02, 0.03])
    return image, u / W, v / H, dx


def ridge(image, u, v, base, height, seed, scale, color, haze, haze_depth):
    line = fbm(u * scale + seed, u * 0 + 3.7, seed, 8, 0.52, ridged=True)
    peaks = fbm(u * scale * 0.35 + seed * 2, u * 0 + 1.3, seed + 50, 3)
    top = base - height * (line * 0.75 + peaks * 0.75 - 0.45)
    inside = smooth(-0.0012, 0.0012, v - top)
    texture = fbm(u * scale * 2.2 + (v - top) * 7, v * 16, seed + 90, 6, 0.6, ridged=True)
    face = np.asarray(rgb(color)) * (0.55 + 0.9 * texture[..., None] ** 3)
    rim = np.exp(-np.clip(v - top, 0, 1) * 420) * np.exp(-((u - 0.5) * 3.0) ** 2)
    face = face + rim[..., None] * np.array([0.60, 0.13, 0.07])
    face = lerp(face, rgb(haze), smooth(0, haze_depth, v - top) * 0.85)
    return lerp(image, face, inside)


def lava_sea(image, u, v, dx):
    horizon = 0.735
    depth = np.clip(v - horizon, 1e-4, 1)
    inside = smooth(0, 0.004, v - horizon)
    px, pz = dx / (depth + 0.02) * 0.95, 0.80 / (depth + 0.02)
    crust = fbm(px + 90, pz * 2.4 + 90, 71, 7, 0.55, ridged=True)
    glow = smooth(0.72, 0.92, crust) * np.exp(-depth * 9)
    path = np.exp(-(dx / (0.10 + depth * 0.9)) ** 2) * np.exp(-depth * 5)
    sea = ramp(depth / 0.27, [(0, rgb("8e2a32")), (0.12, rgb("4a1530")), (0.45, rgb("1e0c22")), (1, rgb("0d0714"))])
    sea = sea + (glow * 0.60)[..., None] * np.array([1.0, 0.27, 0.06])
    sea = sea + (path * (0.10 + 0.40 * crust**4))[..., None] * np.array([1.0, 0.36, 0.14])
    return lerp(image, sea, inside)


def paint():
    image, u, v, dx = sky()
    image = ridge(image, u, v, 0.735, 0.20, 31, 5.0, "3a1636", "8c2a3c", 0.17)
    image = ridge(image, u, v, 0.745, 0.13, 57, 8.0, "1f0d26", "5e1c34", 0.12)
    image = lava_sea(image, u, v, dx)
    vignette = 1 - 0.32 * smooth(0.55, 1.05, np.hypot(dx * 0.95, (v - 0.45) * 1.25))
    image = image * vignette[..., None]
    image = image * (1 + image / 4) / (1 + image)
    return np.clip(image * 1.22, 0, 1) ** (1 / 2.2)
