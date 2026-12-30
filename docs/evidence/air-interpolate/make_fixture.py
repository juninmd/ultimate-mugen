#!/usr/bin/env python3
import pathlib
import sys
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[3]
SRC = ROOT / "assets/mugen/elecbyte.zip"

ACTION = """[Begin Action 0]
Clsn2Default: 2
 Clsn2[0] = -13,  0, 16,-79
 Clsn2[1] =   5,-79, -7,-93
0,0, 0,0, 30
Interpolate Offset
Interpolate Scale
Interpolate Angle
Interpolate Blend
0,0, 70,-25, 90, , AS160D96, 1.5, 1.3, 30

"""


def air_with_interpolation(text: str) -> str:
    begin = text.index("[Begin Action 0]")
    end = text.index("[Begin Action 5]", begin)
    return text[:begin] + ACTION + text[end:]


def main(out: str) -> None:
    target = pathlib.Path(out)
    with zipfile.ZipFile(SRC) as src, zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as dst:
        for name in src.namelist():
            if not name.startswith("chars/kfm/") or name.endswith("/"):
                continue
            base = name.rsplit("/", 1)[1]
            if base in ("intro.def", "ending.def", "intro.sff", "ending.sff", "movelist.dat"):
                continue
            data = src.read(name)
            if base == "kfm.air":
                data = air_with_interpolation(data.decode("utf-8-sig")).encode()
            if base == "kfm.def":
                text = data.decode("utf-8-sig")
                text = text.replace('name = "Kung Fu Man"', 'name = "Air Interp Demo"')
                text = text.replace('displayname = "Kung Fu Man"', 'displayname = "Air Interp Demo"')
                data = text.encode()
                base = "interpdemo.def"
            dst.writestr(f"chars/interpdemo/{base}", data)
    print(target)


if __name__ == "__main__":
    main(sys.argv[1])
