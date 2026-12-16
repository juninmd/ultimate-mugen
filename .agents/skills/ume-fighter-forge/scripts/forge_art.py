import hashlib
import json
import os
import re
from collections import deque

from PIL import Image

CANVAS, AXIS_X, AXIS_Y, REF = 400, 200, 392, 320
AIRBORNE = re.compile(r"^(jump(?!Start)|flip|hitAir|fall|air|recover|ajab|akick|bounce)")
EXTS = (".png", ".webp", ".jpg", ".jpeg")


def opaque_box(img):
    return img.getchannel("A").point(lambda a: 255 if a > 15 else 0).getbbox()


def find_source(folder, name):
    for ext in EXTS:
        path = os.path.join(folder, name + ext)
        if os.path.exists(path):
            return path
    return None


def strip_background(img, color, tolerance=28):
    w, h = img.size
    px = img.load()
    ref = color or px[0, 0][:3]
    close = lambda c: sum(abs(a - b) for a, b in zip(c[:3], ref)) <= tolerance * 3
    seen = bytearray(w * h)
    todo = deque((x, y) for x in range(w) for y in (0, h - 1)) + deque((x, y) for y in range(h) for x in (0, w - 1))
    while todo:
        x, y = todo.popleft()
        if not (0 <= x < w and 0 <= y < h) or seen[y * w + x] or not close(px[x, y]):
            continue
        seen[y * w + x] = 1
        px[x, y] = (0, 0, 0, 0)
        todo.extend(((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)))
    return img


def prepare(path, background):
    img = Image.open(path).convert("RGBA")
    if img.getchannel("A").getextrema()[0] == 255:
        color = tuple(int(background.lstrip("#")[i:i + 2], 16) for i in (0, 2, 4)) if background else None
        img = strip_background(img, color)
    img.putalpha(img.getchannel("A").point(lambda a: 0 if a < 16 else a))
    box = opaque_box(img)
    if not box:
        raise ValueError("no opaque pixels")
    return img.crop(box)


def place(body, scale):
    w, h = max(1, round(body.width * scale)), max(1, round(body.height * scale))
    if w > CANVAS or h > AXIS_Y:
        raise ValueError(f"{w}x{h} does not fit the {CANVAS}px canvas at this scale; regenerate with a tighter pose")
    canvas = Image.new("RGBA", (CANVAS, CANVAS), (0, 0, 0, 0))
    canvas.alpha_composite(body.resize((w, h), Image.NEAREST), (AXIS_X - w // 2, AXIS_Y - h))
    return canvas


def normalize(src, out, shots, mode, background):
    os.makedirs(out, exist_ok=True)
    ref_scale = None
    if mode == "ref":
        idle = find_source(src, "idle0")
        if not idle:
            raise SystemExit("mode ref needs idle0 in the source folder")
        ref_scale = REF / prepare(idle, background).height
    done, failed = 0, []
    for name, ratio, _, _ in shots:
        path = find_source(src, name)
        if not path:
            continue
        try:
            body = prepare(path, background)
            scale = ref_scale or (ratio * REF / body.height)
            place(body, scale).save(os.path.join(out, name + ".png"))
            done += 1
        except ValueError as error:
            failed.append(f"{name}: {error}")
    print(f"normalized {done} poses into {out}")
    for line in failed:
        print("FAIL", line)
    if failed:
        raise SystemExit(1)


def check_art(folder, shots, write_meta):
    errors, warnings, hashes = [], [], {}
    idle_h = None
    for name, ratio, _, group in shots:
        path = os.path.join(folder, name + ".png")
        if not os.path.exists(path):
            errors.append(f"missing {name}.png")
            continue
        img = Image.open(path)
        if img.size != (CANVAS, CANVAS) or img.mode != "RGBA":
            errors.append(f"{name}.png is {img.size} {img.mode}, needs {CANVAS}x{CANVAS} RGBA")
            continue
        box = opaque_box(img)
        if not box:
            errors.append(f"{name}.png is empty")
            continue
        height = box[3] - box[1]
        if name == "idle0":
            idle_h = height
        if not AIRBORNE.match(name) and abs(box[3] - AXIS_Y) > 3:
            errors.append(f"{name}.png floor at {box[3]}, needs {AXIS_Y}")
        if abs(height / REF - ratio) > 0.2 * ratio:
            warnings.append(f"{name}.png height {height}px, expected about {round(ratio * REF)}px")
        hashes.setdefault(group, {})[name] = hashlib.sha1(img.tobytes()).hexdigest()
    for group, items in hashes.items():
        prefixes = {}
        for name, digest in items.items():
            prefixes.setdefault(name.rstrip("0123456789") if group == "normal" else group, []).append(digest)
        for prefix, digests in prefixes.items():
            if len(set(digests)) < min(3, len(digests)):
                errors.append(f"{prefix}: attack poses repeat the same image")
    if not os.path.exists(os.path.join(folder, "portrait.png")):
        warnings.append("missing portrait.png (UI bust)")
    if idle_h and abs(idle_h - REF) > REF * 0.03:
        warnings.append(f"idle0 body is {idle_h}px, standard refHeight is {REF}px")
    if write_meta and not errors:
        meta_path = os.path.join(folder, "meta.json")
        meta = json.load(open(meta_path)) if os.path.exists(meta_path) else {}
        meta["refHeight"] = REF
        frames = meta.setdefault("frames", {})
        for name, _, _, _ in shots:
            frames.setdefault(name, {}).update({"axisX": float(AXIS_X), "axisY": float(AXIS_Y), "refHeight": float(REF)})
        with open(meta_path, "w", encoding="utf-8") as f:
            json.dump(meta, f, indent=2)
    for line in warnings:
        print("WARN", line)
    for line in errors:
        print("FAIL", line)
    print(f"{len(shots)} poses checked: {len(errors)} errors, {len(warnings)} warnings")
    return 1 if errors else 0
