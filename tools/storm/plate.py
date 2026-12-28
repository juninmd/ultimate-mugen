import pathlib

import numpy as np
from PIL import Image

STORM = pathlib.Path(__file__).resolve().parents[2] / "assets/stages/storm"
PLATE = STORM.parent / "finale/storm_eye.png"
SIZE = (1672, 941)
GROUND = 800
COLORS = 200


def piece(name, scale=1.0):
    image = Image.open(STORM / f"{name}.png").convert("RGBA")
    return image.resize((round(image.width * scale), round(image.height * scale)), Image.Resampling.NEAREST)


def tiled(canvas, image, left, top):
    for x in range(left, canvas.width, image.width):
        canvas.alpha_composite(image.crop((max(0, -x), 0, min(image.width, canvas.width - x), min(image.height, canvas.height - top))), (max(0, x), top))


def paint():
    width, height = SIZE
    sky = Image.open(STORM / "sky.png").convert("RGBA")
    canvas = Image.new("RGBA", SIZE)
    canvas.paste(sky.resize((width, height), Image.Resampling.NEAREST), (0, 0))
    gates, wreck, floor, rod = piece("gates", 1.35), piece("wreck", 1.6), piece("floor", 1.5), piece("rod", 1.7)
    tiled(canvas, gates, -180, GROUND - gates.height - 40)
    tiled(canvas, wreck, -420, GROUND - wreck.height + 40)
    tiled(canvas, floor, -200, GROUND)
    for x in (250, 1250):
        canvas.alpha_composite(rod, (x, GROUND + 24 - rod.height))
    pixels = np.asarray(canvas.convert("RGB")).astype(float)
    dim = np.clip((np.linspace(0, 1, height) - 0.9) / 0.1, 0, 1)[:, None, None]
    flat = Image.fromarray((pixels * (1 - 0.55 * dim)).astype("uint8"))
    flat.quantize(COLORS, Image.Quantize.MEDIANCUT, 0, None, Image.Dither.NONE).save(PLATE, optimize=True)
