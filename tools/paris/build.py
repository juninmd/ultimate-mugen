import argparse
import pathlib
import sys
import tempfile

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve()
sys.path[:0] = [str(HERE.parent), str(HERE.parents[1] / "finale")]
import finishing

STAGES = HERE.parents[2] / "assets/stages"
FRAMES = 16
MOVING = ((0.16, 0.86, 0.570, 0.765), (0.155, 0.215, 0.36, 0.45))


def shoot(made, path, window=None):
    from kit import forge

    made.render.use_border = window is not None
    if window:
        left, right, top, bottom = window
        made.render.border_min_x, made.render.border_max_x = left, right
        made.render.border_min_y, made.render.border_max_y = 1 - bottom, 1 - top
    forge.render(path)
    return np.asarray(Image.open(path).convert("RGBA")).astype(float) / 255


def film(folder, samples, frames):
    import scene

    made, advance = scene.build(finishing.GRID, samples)
    still = shoot(made, f"{folder}/still.png")[..., :3]
    yield still
    for frame in range(1, frames):
        advance(frame / frames)
        picture = still.copy()
        for window in MOVING:
            part = shoot(made, f"{folder}/part.png", window)
            covered = part[..., 3:] > 0.5
            picture = np.where(covered, part[..., :3], picture)
        yield picture


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--samples", type=int, default=128)
    args.add_argument("--frames", type=int, default=FRAMES)
    args.add_argument("--out", type=pathlib.Path, default=STAGES)
    chosen = args.parse_args()
    loop = chosen.out / "animation/paris"
    for folder in (loop, chosen.out / "thumbs"):
        folder.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as folder:
        sheets = [finishing.grade(sheet) for sheet in film(folder, chosen.samples, chosen.frames)]
    for frame, sheet in enumerate(finishing.index(sheets)):
        whole = finishing.enlarge(sheet)
        whole.save(loop / f"{frame // 2:02}{'-mid' if frame % 2 else ''}.png", optimize=True)
        if frame == 0:
            whole.save(chosen.out / "paris.png", optimize=True)
            whole.convert("RGB").resize((240, 135), Image.LANCZOS).save(chosen.out / "thumbs/paris.png", optimize=True)


if __name__ == "__main__":
    main()
