import numpy as np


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
