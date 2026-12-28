import numpy as np

WIDE, TALL = 1360, 800
STOPS = (
    (0.00, (0.07, 0.10, 0.34)),
    (0.24, (0.11, 0.16, 0.46)),
    (0.38, (0.32, 0.24, 0.60)),
    (0.49, (0.70, 0.30, 0.56)),
    (0.58, (0.98, 0.42, 0.38)),
    (0.66, (1.00, 0.62, 0.28)),
    (0.74, (1.00, 0.82, 0.44)),
    (1.00, (1.00, 0.86, 0.56)),
)


def noise(shape, cells, rng):
    rows, columns = shape
    grid = rng.random((cells[0] + 2, cells[1] + 2))
    y, x = np.linspace(0, cells[0], rows, endpoint=False), np.linspace(0, cells[1], columns, endpoint=False)
    i, j = y.astype(int), x.astype(int)
    fy, fx = y - i, x - j
    fy, fx = (fy * fy * (3 - 2 * fy))[:, None], (fx * fx * (3 - 2 * fx))[None]
    top = grid[i][:, j] * (1 - fx) + grid[i][:, j + 1] * fx
    low = grid[i + 1][:, j] * (1 - fx) + grid[i + 1][:, j + 1] * fx
    return top * (1 - fy) + low * fy


def billows(shape, cells, seed, octaves=6):
    rng = np.random.default_rng(seed)
    total, weight, amount = np.zeros(shape), 0.0, 1.0
    for k in range(octaves):
        total += noise(shape, (cells[0] * 2**k, cells[1] * 2**k), rng) * amount
        weight, amount = weight + amount, amount * 0.55
    return total / weight


def paint(sun=(0.468, 0.640)):
    v = np.linspace(0, 1, TALL)[:, None]
    u = np.linspace(0, 1, WIDE)[None]
    places = [s for s, _ in STOPS]
    sky = np.stack([np.interp(v[:, 0], places, [c[k] for _, c in STOPS]) for k in range(3)], -1)[:, None].repeat(WIDE, 1)
    away = np.hypot((u - sun[0]) * 1.5, (v - sun[1]) * 1.25)
    sky += np.exp(-(away / 0.22) ** 2)[..., None] * np.array([0.35, 0.28, 0.10])
    for seed, cells, cover, reach in ((5, (9, 5), 0.55, 0.10), (12, (17, 7), 0.56, 0.07), (31, (34, 9), 0.55, 0.06)):
        body = billows((TALL, WIDE), cells, seed)
        above = np.roll(body, 9, 0)
        thick = np.clip((body - cover) / reach, 0, 1) * np.clip((0.72 - v) / 0.10, 0, 1)
        edge = np.clip((above - body) * 16 + 0.42, 0, 1)[..., None]
        warm = np.exp(-(away / 0.55) ** 2)[..., None]
        lit = np.array([1.0, 0.46, 0.42]) * (1 - warm) + np.array([1.0, 0.72, 0.36]) * warm
        dark = np.array([0.26, 0.17, 0.42]) * (1 - warm) + np.array([0.66, 0.27, 0.40]) * warm
        steps = np.round(edge * 5) / 5
        cloud = dark * (1 - steps) + lit * steps
        cover_now = (np.round(np.clip(thick, 0, 1) * 5) / 5)[..., None] * 0.92
        sky = sky * (1 - cover_now) + cloud * cover_now
    disc = np.clip((0.017 - np.hypot(u - sun[0], (v - sun[1]) * TALL / WIDE)) * 900, 0, 1)[..., None]
    return np.clip(sky * (1 - disc) + np.array([1.0, 0.97, 0.80]) * disc, 0, 1).astype(np.float32)
