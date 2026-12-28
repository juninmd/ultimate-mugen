import numpy as np
from PIL import Image

PIXEL = 2
FULL = (1672, 941)
GRID = (836, 471)
COLOURS = 250


def neighbours(pixels):
    near = np.pad(pixels, ((1, 1), (1, 1), (0, 0)), "edge")
    return (near[:-2, 1:-1] + near[2:, 1:-1] + near[1:-1, :-2] + near[1:-1, 2:]) / 4


def grade(pixels):
    tall, wide = pixels.shape[:2]
    small = Image.fromarray((np.clip(pixels, 0, 1) * 255).astype("uint8")).resize((wide // 8, tall // 8), Image.BOX)
    blurred = np.asarray(small.resize((wide, tall), Image.BICUBIC)).astype(float) / 255
    pixels = pixels + np.clip(blurred - 0.60, 0, 1) * 0.30
    grey = pixels.mean(-1, keepdims=True)
    pixels = np.clip(grey + (pixels - grey) * 1.24, 0, 1)
    pixels = pixels + (pixels * pixels * (3 - 2 * pixels) - pixels) * 0.45
    return np.clip(pixels + (pixels - neighbours(pixels)) * 0.70, 0, 1)


def picture(pixels):
    return Image.fromarray((pixels * 255).astype("uint8"))


def common_palette(sheets):
    tall = picture(np.concatenate(sheets))
    return tall.quantize(COLOURS, Image.Quantize.MEDIANCUT, 0, None, Image.Dither.NONE)


def settle(sheets):
    first, *rest = (np.asarray(sheet) for sheet in sheets)
    if len(rest) < 2:
        return sheets
    resting = np.all([sheet == rest[0] for sheet in rest], axis=0)
    calm = Image.fromarray(np.where(resting, rest[0], first).astype("uint8"), "P")
    calm.putpalette(sheets[0].getpalette())
    return [calm, *sheets[1:]]


def index(sheets):
    palette = common_palette([sheets[0], sheets[len(sheets) // 2]])
    return settle([picture(sheet).quantize(palette=palette, dither=Image.Dither.NONE) for sheet in sheets])


def enlarge(small):
    return small.resize((small.width * PIXEL, small.height * PIXEL), Image.NEAREST).crop((0, 0, *FULL))
