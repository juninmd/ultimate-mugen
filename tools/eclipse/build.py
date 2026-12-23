import multiprocessing
import pathlib
import sys
import tempfile

import numpy as np
from PIL import Image

OUT = pathlib.Path(__file__).resolve().parents[2] / "assets/stages/eclipse"
HAZE = np.array([0.40, 0.13, 0.22])
ABYSS = np.array([0.03, 0.017, 0.035])
COLORS = {"sky": 256, "colossi": 72, "ruins": 96, "floor": 112, "floor_edge": 96, "slab": 80, "chain": 24}


def paint(job):
    name, folder = job
    path = f"{folder}/{name}.png"
    if name == "sky":
        import sky

        Image.fromarray((sky.paint() * 255).astype("uint8")).save(path)
    else:
        import ground
        import layers

        getattr(ground if hasattr(ground, name) else layers, name)(path)
    finish(name, path)
    return name


def hazed(pixels, strength, floor):
    height = np.linspace(0, 1, pixels.shape[0])[:, None, None]
    amount = strength + (floor - strength) * np.clip((height - 0.45) / 0.55, 0, 1) ** 1.6
    return pixels * (1 - amount) + HAZE * amount


def bayer(shape):
    grid = np.zeros((1, 1))
    for _ in range(3):
        grid = np.block([[4 * grid, 4 * grid + 2], [4 * grid + 3, 4 * grid + 1]])
    rows, columns = np.indices(shape[:2])
    return grid[rows % 8, columns % 8] / 64 - 0.5


def spread(pixels, solid, steps=6):
    for _ in range(steps):
        total, weight = np.zeros_like(pixels), np.zeros(solid.shape)
        for shift, axis in ((1, 0), (-1, 0), (1, 1), (-1, 1)):
            near = np.roll(solid, shift, axis)
            total += np.roll(pixels, shift, axis) * near[..., None]
            weight += near
        fill = (~solid) & (weight > 0)
        pixels[fill] = total[fill] / weight[fill][:, None]
        solid = solid | fill
    pixels[~solid] = pixels[solid].mean(0) if solid.any() else 0
    return pixels


def finish(name, path):
    image = np.asarray(Image.open(path)).astype(float) / 255
    pixels, alpha = image[..., :3].copy(), image[..., 3] if image.shape[2] == 4 else None
    if name == "colossi":
        glowing = pixels[..., 0] - pixels[..., 2] > 0.62
        pixels = np.where(glowing[..., None], pixels, hazed(pixels, 0.20, 0.62))
    if name == "ruins":
        pixels = hazed(pixels * 0.74, 0.10, 0.34)
    if name == "sky":
        pixels = pixels + bayer(pixels.shape)[..., None] * 0.030
    if name in ("floor", "floor_edge"):
        depth = np.linspace(0, 1, pixels.shape[0])[:, None, None]
        pixels = pixels + (ABYSS - pixels) * np.clip((depth - 0.5) / 0.48, 0, 1)
    if alpha is not None:
        alpha = np.clip((alpha - 0.12) / 0.76, 0, 1)
        alpha = np.round(alpha * 6) / 6
        pixels = spread(pixels, alpha > 0.5)
        if name == "colossi":
            alpha = alpha * np.clip(np.linspace(1, 0, len(alpha)) / 0.07, 0, 1)[:, None]
    flat = Image.fromarray((np.clip(pixels, 0, 1) * 255).astype("uint8"))
    flat = flat.quantize(COLORS[name], Image.Quantize.MEDIANCUT, 0, None, Image.Dither.NONE).convert("RGB")
    if alpha is not None:
        flat.putalpha(Image.fromarray((alpha * 255).astype("uint8")))
    OUT.mkdir(parents=True, exist_ok=True)
    flat.save(OUT / f"{name}.png", optimize=True)


if __name__ == "__main__":
    wanted = sys.argv[1:] or list(COLORS)
    with tempfile.TemporaryDirectory() as folder, multiprocessing.get_context("spawn").Pool(3, maxtasksperchild=1) as pool:
        for done in pool.imap_unordered(paint, [(name, folder) for name in wanted], 1):
            print("painted", done)
