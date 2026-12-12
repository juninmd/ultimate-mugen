import glob
import json
import os
import re
import sys

from PIL import Image

GROUND = re.compile(r"^(walk|walkBack|run|turn|land|crouchStart|crouchEnd|crouchTurn|guardStart|guardEnd|hitLight|hitLowLight)$")
AIRBORNE = re.compile(r"(jump|fall|hitAir)")
TOLERANCE = 3
SKIP = {"npc_phantom"}


def lowest_row(path):
    box = Image.open(path).convert("RGBA").getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    return box[3] if box else None


def pose_name(frame):
    pose = frame.get("pose") if isinstance(frame, dict) else re.sub(r"\*\d+$", "", frame)
    return pose if isinstance(pose, str) else None


def main():
    problems = []
    for path in sorted(p for p in glob.glob("assets/chars/*.json") if not p.endswith("index.json")):
        data = json.load(open(path))
        fighter = data.get("id")
        if fighter in SKIP or "anims" not in data:
            continue
        frames = json.load(open(f"assets/chars/sprites/{fighter}/meta.json"))["frames"]
        for name, anim in data["anims"].items():
            if not GROUND.match(name):
                continue
            for frame in anim["frames"]:
                pose = pose_name(frame)
                png = f"assets/chars/sprites/{fighter}/{pose}.png"
                if pose not in frames or AIRBORNE.match(pose) or not os.path.exists(png):
                    continue
                bottom = lowest_row(png)
                if bottom is not None and abs(bottom - frames[pose]["axisY"]) > TOLERANCE:
                    problems.append(f"{fighter}/{pose}: feet {bottom - frames[pose]['axisY']:+.0f}px from axis")
    for line in sorted(set(problems)):
        print(line)
    print(f"total problems: {len(set(problems))}")
    return 1 if problems else 0


sys.exit(main())
