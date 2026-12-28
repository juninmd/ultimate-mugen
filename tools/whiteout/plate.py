import pathlib

import numpy as np
from PIL import Image

COURT = pathlib.Path(__file__).resolve().parents[2] / "assets/stages/whiteout"
PLATE = COURT.parent / "finale/white_court.png"
SIZE = (1672, 941)
GROUND = 800
COLORS = 256


def piece(name, scale=1.0):
    image = Image.open(COURT / f"{name}.png").convert("RGBA")
    return image.resize((round(image.width * scale), round(image.height * scale)), Image.Resampling.NEAREST)


def tiled(canvas, image, left, top):
    for x in range(left, canvas.width, image.width):
        canvas.alpha_composite(image.crop((max(0, -x), 0, min(image.width, canvas.width - x), min(image.height, canvas.height - top))), (max(0, x), top))


def paint():
    width, height = SIZE
    sky = Image.open(COURT / "sky.png").convert("RGBA")
    canvas = Image.new("RGBA", SIZE)
    canvas.paste(sky.resize((width, height), Image.Resampling.NEAREST), (0, 0))
    rampart, floor, brazier = piece("rampart", 1.6), piece("floor", 1.5), piece("brazier", 1.1)
    tiled(canvas, rampart, -750, GROUND - rampart.height + 76)
    tiled(canvas, floor, -200, GROUND)
    for x in (230, 1290):
        canvas.alpha_composite(brazier, (x, GROUND + 30 - brazier.height))
    pixels = np.asarray(canvas.convert("RGB")).astype(float)
    dim = np.clip((np.linspace(0, 1, height) - 0.9) / 0.1, 0, 1)[:, None, None]
    flat = Image.fromarray((pixels * (1 - 0.55 * dim)).astype("uint8"))
    flat.quantize(COLORS, Image.Quantize.MAXCOVERAGE, 0, None, Image.Dither.NONE).save(PLATE, optimize=True)
