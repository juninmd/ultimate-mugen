import multiprocessing
import pathlib
import sys
import tempfile

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parents[1] / "assets/stages/whiteout"
sys.path.append(str(HERE.parent / "void"))
sys.path.append(str(HERE.parent / "eclipse"))
sys.path.append(str(HERE.parent / "finale"))

import finishing

COLORS = {"sky": 256, "rampart": 144, "brazier": 96, "brazier_iced": 96, "icicle": 72, "floor": 128, "floor_edge": 112}
WIDTH = {"sky": 960, "rampart": 1024, "brazier": 230, "brazier_iced": 230, "icicle": 120}
PALACE = (860, 40)
RELICS = ("brazier", "brazier_iced", "icicle")
DEEP = np.array([0.020, 0.050, 0.098])
MIST = np.array([0.17, 0.32, 0.48])
HAZE = {"rampart": (0.03, 0.34)}
DIM = {"rampart": 0.60}
DUSK = {"floor": 0.70, "floor_edge": 0.70, "brazier_iced": 0.86}


def paint(job):
    name, folder = job
    path = f"{folder}/{name}.png"
    if name == "sky":
        import court
        import heavens

        court.palace(f"{folder}/palace.png")
        palace = shrink(Image.open(f"{folder}/palace.png"), PALACE[0])
        sheet = Image.new("RGBA", (1280, 720))
        sheet.paste(palace, (640 - PALACE[0] // 2, PALACE[1]))
        view = heavens.paint(np.asarray(sheet).astype(float) / 255)
        Image.fromarray((view * 255).astype("uint8")).save(path)
    else:
        import court
        import relic

        getattr(relic if name in RELICS else court, name)(path)
    finish(name, path)
    return name


def shrink(image, width):
    size = (width, round(image.height * width / image.width))
    if image.mode != "RGBA":
        return image.resize(size, Image.Resampling.LANCZOS)
    return image.convert("RGBa").resize(size, Image.Resampling.LANCZOS).convert("RGBA")


def finish(name, path):
    image = Image.open(path)
    if name in WIDTH:
        image = shrink(image, WIDTH[name])
    if name in ("brazier", "brazier_iced", "icicle"):
        image = image.crop(image.getchannel("A").getbbox())
    image = np.asarray(image).astype(float) / 255
    pixels, alpha = image[..., :3].copy(), image[..., 3] if image.shape[2] == 4 else None
    height = np.linspace(0, 1, pixels.shape[0])[:, None, None]
    if name in HAZE:
        near, low = HAZE[name]
        amount = near + (low - near) * np.clip((height - 0.45) / 0.55, 0, 1) ** 1.6
        pixels = (pixels * (1 - amount) + MIST * amount) * DIM[name]
    pixels = pixels * DUSK.get(name, 1.0)
    if name == "sky":
        pixels = pixels + finishing.bayer(pixels.shape)[..., None] * 0.030
    if name in ("floor", "floor_edge"):
        pixels = pixels + (DEEP - pixels) * np.clip((height - 0.5) / 0.48, 0, 1)
    if alpha is not None:
        alpha = np.round(np.clip((alpha - 0.12) / 0.76, 0, 1) * 6) / 6
        pixels = finishing.spread(pixels, alpha > 0.5)
    flat = Image.fromarray((np.clip(pixels, 0, 1) * 255).astype("uint8"))
    flat = flat.quantize(COLORS[name], Image.Quantize.MAXCOVERAGE if name == "sky" else Image.Quantize.MEDIANCUT, 0, None, Image.Dither.NONE).convert("RGB")
    if alpha is not None:
        flat.putalpha(Image.fromarray((alpha * 255).astype("uint8")))
    OUT.mkdir(parents=True, exist_ok=True)
    flat.save(OUT / f"{name}.png", optimize=True)


if __name__ == "__main__":
    wanted = sys.argv[1:] or list(COLORS)
    with tempfile.TemporaryDirectory() as folder, multiprocessing.get_context("spawn").Pool(2, maxtasksperchild=1) as pool:
        for done in pool.imap_unordered(paint, [(name, folder) for name in wanted], 1):
            print("painted", done, flush=True)
    import plate

    plate.paint()
