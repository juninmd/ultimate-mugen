import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import numpy as np
from PIL import Image

import scenes

OUT = HERE.parents[1] / "assets/props/story"


def indexed(strip):
    pixels = np.asarray(strip).copy()
    pixels[pixels[..., 3] == 0] = 0
    colours, at = np.unique(pixels.reshape(-1, 4), axis=0, return_inverse=True)
    flat = Image.fromarray(at.reshape(pixels.shape[:2]).astype("uint8"), "P")
    flat.putpalette(colours[:, :3].astype("uint8").tobytes())
    flat.info["transparency"] = bytes(colours[:, 3].tolist())
    return flat


def main():
    for name in sys.argv[1:] or list(scenes.SCENES):
        strip = scenes.SCENES[name]()
        indexed(strip).save(OUT / f"{name}.png", optimize=True)
        print(name, strip.size)


if __name__ == "__main__":
    main()
