import multiprocessing
import pathlib
import sys
import tempfile

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parents[1] / "assets/stages/skyfall"
sys.path.append(str(HERE.parent / "void"))
sys.path.append(str(HERE.parent / "eclipse"))
sys.path.append(str(HERE.parent / "finale"))

import finishing

COLORS = {"sky": 256, "ruins": 144, "pylon": 112, "stump": 80, "lance": 80, "debris": 80, "floor": 128, "floor_edge": 112}
WIDTH = {"sky": 960, "ruins": 1024, "pylon": 230, "stump": 230, "lance": 330, "debris": 300}
ISLAND = (740, -36)
RELICS = ("pylon", "stump", "lance", "debris")
DEEP = np.array([0.040, 0.014, 0.062])
MIST = np.array([0.52, 0.17, 0.34])
HAZE = {"ruins": (0.05, 0.22)}
DIM = {"ruins": 0.80}


def paint(job):
    name, folder = job
    path = f"{folder}/{name}.png"
    if name == "sky":
        import hall
        import heavens

        hall.seat(f"{folder}/seat.png")
        island = shrink(Image.open(f"{folder}/seat.png"), ISLAND[0])
        sheet = Image.new("RGBA", (1280, 720))
        sheet.paste(island, (640 - ISLAND[0] // 2, ISLAND[1]))
        view = heavens.paint(np.asarray(sheet).astype(float) / 255)
        Image.fromarray((view * 255).astype("uint8")).save(path)
    else:
        import hall
        import relic

        getattr(relic if name in RELICS else hall, name)(path)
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
    if name in ("pylon", "stump", "lance"):
        image = image.crop(image.getchannel("A").getbbox())
    image = np.asarray(image).astype(float) / 255
    pixels, alpha = image[..., :3].copy(), image[..., 3] if image.shape[2] == 4 else None
    height = np.linspace(0, 1, pixels.shape[0])[:, None, None]
    if name in HAZE:
        near, low = HAZE[name]
        amount = near + (low - near) * np.clip((height - 0.45) / 0.55, 0, 1) ** 1.6
        pixels = (pixels * (1 - amount) + MIST * amount) * DIM[name]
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
