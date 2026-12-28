import multiprocessing
import pathlib
import sys
import tempfile

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parents[1] / "assets/stages/moonless"
sys.path.append(str(HERE.parent / "void"))
sys.path.append(str(HERE.parent / "eclipse"))
sys.path.append(str(HERE.parent / "finale"))

import finishing

COLORS = {"sky": 224, "grove": 144, "mirror": 96, "mirror_dull": 72, "floor": 128, "floor_edge": 112}
WIDTH = {"sky": 960, "grove": 1024, "mirror": 220, "mirror_dull": 220}
GATE = (900, 62)
RELICS = ("mirror", "mirror_dull")
DEEP = np.array([0.028, 0.018, 0.058])
MIST = np.array([0.20, 0.10, 0.27])
HAZE = {"grove": (0.0, 0.26)}
DIM = {"grove": 0.88}
DUSK = {"floor": 0.82, "floor_edge": 0.82, "mirror_dull": 0.8}


def paint(job):
    name, folder = job
    path = f"{folder}/{name}.png"
    if name == "sky":
        import shrine
        import heavens

        shrine.gate(f"{folder}/gate.png")
        gate = shrink(Image.open(f"{folder}/gate.png"), GATE[0])
        sheet = Image.new("RGBA", (1280, 720))
        sheet.paste(gate, (640 - GATE[0] // 2, GATE[1]))
        view = heavens.paint(np.asarray(sheet).astype(float) / 255)
        Image.fromarray((view * 255).astype("uint8")).save(path)
    else:
        import shrine
        import relic

        getattr(relic if name in RELICS else shrine, name)(path)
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
    if name in RELICS:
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
