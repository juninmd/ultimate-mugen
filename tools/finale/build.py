import argparse
import importlib
import multiprocessing
import pathlib
import tempfile

import numpy as np
from PIL import Image

OUT = pathlib.Path(__file__).resolve().parents[2] / "assets/stages/finale"
PIXEL = 2
FULL = (1672, 941)
SHOT = (1280, 720)
PLATES = {
    "eclipse_moon": ("oboro", "moon", "fight"),
    "eclipse_sun": ("oboro", "sun", "fight"),
    "eclipse_void": ("oboro", "void", "fight"),
    "eclipse_gate": ("oboro", "moon", "gate"),
    "eclipse_throne": ("oboro", "moon", "throne"),
    "eclipse_dawn": ("oboro", "dawn", "gate"),
    "ash_gate": ("garan", "fire", "fight"),
    "ash_road": ("garan", "fire", "road"),
    "ash_maw": ("garan", "fire", "maw"),
    "ash_dawn": ("garan", "dawn", "road"),
    "crown_hall": ("valdric", "night", "fight"),
    "crown_aisle": ("valdric", "night", "aisle"),
    "crown_throne": ("valdric", "night", "throne"),
    "crown_dawn": ("valdric", "dawn", "aisle"),
}

ROSE = np.array([[1.0, 0.86, 1.06], [1.0, 0.7, 1.3]])


def rosy(pixels):
    fall = np.clip(np.linspace(0, 1, len(pixels)) * 2.2 - 0.35, 0, 1)[:, None, None]
    return np.clip(pixels * (ROSE[0] * (1 - fall) + ROSE[1] * fall) + np.array([0.0, 0.0, 0.07]) * fall, 0, 1)


def grade(image):
    pixels = np.asarray(image.convert("RGB")).astype(float) / 255
    blurred = np.asarray(image.convert("RGB").resize([s // 8 for s in image.size], Image.BOX).resize(image.size, Image.BICUBIC)).astype(float) / 255
    pixels = pixels + np.clip(blurred - 0.45, 0, 1) * 0.35
    grey = pixels.mean(-1, keepdims=True)
    pixels = grey + (pixels - grey) * 1.14
    pixels = np.clip(pixels, 0, 1)
    pixels = pixels + (pixels * pixels * (3 - 2 * pixels) - pixels) * 0.35
    near = np.pad(pixels, ((1, 1), (1, 1), (0, 0)), "edge")
    soft = (near[:-2, 1:-1] + near[2:, 1:-1] + near[1:-1, :-2] + near[1:-1, 2:]) / 4
    return np.clip(pixels + (pixels - soft) * 0.55, 0, 1)


def finish(raw, path, size):
    pixels = grade(Image.open(raw))
    if path.stem == "eclipse_dawn":
        pixels = rosy(pixels)
    small = Image.fromarray((pixels * 255).astype("uint8"))
    small = small.quantize(232, Image.Quantize.MEDIANCUT, 0, None, Image.Dither.NONE)
    whole = small.resize((small.width * PIXEL, small.height * PIXEL), Image.NEAREST).crop((0, 0, *size))
    whole.save(path, optimize=True)


def paint(job):
    name, folder, scale, samples = job
    artist, mood, eye = PLATES[name]
    size = FULL if eye == "fight" else SHOT
    grid = tuple(int(np.ceil(s / PIXEL * scale)) for s in size)
    from kit import forge

    importlib.import_module(artist).build(mood, eye, grid, samples)
    raw = f"{folder}/{name}.png"
    forge.render(raw)
    finish(raw, OUT / f"{name}.png", size if scale == 1 else tuple(v * PIXEL for v in grid))
    return name


def main():
    args = argparse.ArgumentParser()
    args.add_argument("names", nargs="*", default=[])
    args.add_argument("--scale", type=float, default=1)
    args.add_argument("--samples", type=int, default=128)
    args.add_argument("--jobs", type=int, default=2)
    chosen = args.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as folder:
        jobs = [(name, folder, chosen.scale, chosen.samples) for name in chosen.names or PLATES]
        with multiprocessing.get_context("spawn").Pool(chosen.jobs, maxtasksperchild=1) as pool:
            for name in pool.imap_unordered(paint, jobs):
                print(name, flush=True)


if __name__ == "__main__":
    main()
