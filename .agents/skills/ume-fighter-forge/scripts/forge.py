import argparse
import json
import os
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from forge_kit import ARCHETYPES, CORE_POSES, core_anims, normal_poses, normals
from forge_moves import TYPE_PHASES, build_move, ex_version, poses_for, projectile_variants, super_dressing

SUPER_DAMAGE = {"rush": 34, "beam": 26, "projectile": 120, "rising": 110, "teleport": 160, "grab": 220, "counter": 180, "dive": 150}
ULT_DAMAGE = {"rush": 62, "beam": 40, "projectile": 300, "rising": 260, "teleport": 330, "grab": 380, "counter": 340, "dive": 300}
REQUIRED = ("id", "name", "series", "author", "color", "archetype", "profile", "special", "super", "ultimate")


def load_spec(path):
    with open(path, "rb") as f:
        spec = tomllib.load(f)
    missing = [k for k in REQUIRED if k not in spec]
    if missing:
        raise SystemExit(f"spec is missing: {', '.join(missing)}")
    if spec["archetype"] not in ARCHETYPES:
        raise SystemExit(f"archetype must be one of {sorted(ARCHETYPES)}")
    first = spec["special"][0]
    if first.get("motion", "qcf") != "qcf" or first.get("button", "x") != "x" or "input" in first:
        raise SystemExit("the first special must be qcf + x (roster smoke test and real-input audit depend on it)")
    return spec


def shot_list(spec):
    shots = [(n, r, d, "core") for n, r, d in CORE_POSES] + [(n, r, d, "normal") for n, r, d in normal_poses()]
    for group in ("special", "super"):
        for s in spec[group]:
            for pose, phase in zip(poses_for(s), TYPE_PHASES[s["type"]]):
                shots.append((pose, 0.9 if s["type"] == "dive" else 1.0, f"{s['name']}: {phase}", s["id"]))
    u = spec["ultimate"]
    for pose, phase in zip(poses_for(u), TYPE_PHASES[u["type"]]):
        shots.append((pose, 1.0, f"{u['name']}: {phase}", u["id"]))
    seen, out = set(), []
    for shot in shots:
        if shot[0] not in seen:
            seen.add(shot[0])
            out.append(shot)
    return out


def build(spec):
    name_of = lambda mid, label: spec.get("names", {}).get(mid, label)
    anims = core_anims()
    normal_anims, moves = normals(name_of)
    anims.update(normal_anims)
    specials, exs = [], []
    for i, s in enumerate(spec["special"]):
        a, m = build_move({**s, "simple": s.get("simple", f"sp{i + 1}")} if i < 3 else s, "special", "qcf")
        anims.update(a)
        specials.append(m)
        if s.get("ex", True):
            ex = ex_version(m)
            if all(e["input"] != ex["input"] for e in exs):
                exs.append(ex)
        if s["type"] == "projectile" and s.get("variants", True):
            specials += projectile_variants(s, m)
    link_cancels(moves, [s["id"] for s in spec["special"] if s["type"] in ("projectile", "rising", "rush")])
    burst = {"id": "escape_burst", "name": name_of("escape_burst", "Escape Burst"), "input": "x+a+b", "kind": "special", "when": "stand", "anim": "strong",
             "cost": 500, "burst": True, "invuln": [1, 3], "hits": [{"at": 2, "damage": 30, "level": "heavy", "launch": True, "knockback": [-6, -4], "hitstop": 12}]}
    supers = []
    for i, s in enumerate(spec["super"]):
        s = {**s, "damage": s.get("damage", SUPER_DAMAGE[s["type"]]), "cost": s.get("cost", 1000)}
        a, m = build_move(s, "super", "dqcf" if i % 2 == 0 else "dqcb")
        anims.update(a)
        supers.append(super_dressing(m))
    u = {**spec["ultimate"], "damage": spec["ultimate"].get("damage", ULT_DAMAGE[spec["ultimate"]["type"]]), "cost": 3000,
         "input": "~D, DF, F, D, DF, F, x+y"}
    u["id"] = u["id"] if u["id"].startswith("ult_") else f"ult_{u['id']}"
    a, m = build_move(u, "super", "dqcf")
    anims.update(a)
    supers.append(super_dressing(m, ultimate=True))
    stats = {**ARCHETYPES[spec["archetype"]], "power": 3000, "height": 100, "width": [16, 15], **spec.get("stats", {})}
    art = {"type": "sprites", "style": {"colors": spec.get("colors", {})}, "poses": {}}
    out = {"format": "umf/2", "id": spec["id"], "name": spec["name"], "series": spec["series"], "author": spec["author"],
           "description": spec.get("description", ""), "color": spec["color"], "winQuote": spec.get("winQuote", ""),
           "intro": spec.get("intro", ""), "taunt": spec.get("taunt", ""), "element": spec.get("element", "neutral"),
           "stats": stats, "art": art, "palettes": spec.get("palettes", []), "anims": anims,
           "moves": moves + specials + exs + [burst] + supers, "profile": spec["profile"]}
    for key in ("form", "awakeningPalette", "abilities", "passives", "rivals", "helpers", "scripts", "stage"):
        if key in spec:
            out[key] = spec[key]
    return out


CHAINS = {"jab": ["strong", "lkick", "hkick", "cjab", "clk"], "lkick": ["strong", "hkick", "cjab", "clk", "sweep"], "strong": ["hkick", "sweep"],
          "hkick": [], "cjab": ["clk", "sweep", "strong"], "clk": ["sweep", "strong"], "sweep": None, "ajab": None, "akick": None}


def link_cancels(moves, specials):
    for m in moves:
        if CHAINS.get(m["id"]) is not None:
            m["cancels"] = CHAINS[m["id"]] + specials


def check_counts(doc):
    kinds = {k: sum(1 for m in doc["moves"] if m["kind"] == k) for k in ("normal", "special", "super")}
    projectiles = sum(1 for m in doc["moves"] if "projectile" in m)
    problems = [f"{k} {kinds[k]} < {floor}" for k, floor in (("normal", 17), ("special", 9), ("super", 3)) if kinds[k] < floor]
    if projectiles < 3:
        problems.append(f"projectiles {projectiles} < 3")
    seen = {}
    for m in doc["moves"]:
        key = (m["input"], m.get("when", "stand"))
        if "rekka" not in m and key in seen:
            problems.append(f"{m['id']} and {seen[key]} share input {key[0]} ({key[1]})")
        seen.setdefault(key, m["id"])
    ids = [m["id"] for m in doc["moves"]]
    problems += [f"duplicate move id {i}" for i in sorted({i for i in ids if ids.count(i) > 1})]
    return kinds, projectiles, problems


def main():
    ap = argparse.ArgumentParser(prog="forge")
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("shotlist", "build"):
        p = sub.add_parser(name)
        p.add_argument("spec")
        p.add_argument("--out", required=True)
    p = sub.add_parser("art")
    p.add_argument("spec")
    p.add_argument("--sprites", required=True)
    p.add_argument("--write-meta", action="store_true")
    p = sub.add_parser("normalize")
    p.add_argument("--src", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--spec", required=True)
    p.add_argument("--mode", choices=("ref", "ratio"), default="ratio")
    p.add_argument("--background")
    args = ap.parse_args()
    spec = load_spec(args.spec)
    if args.cmd == "shotlist":
        shots = shot_list(spec)
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(f"# {spec['name']} shot list ({len(shots)} poses + portrait)\n\nCanvas 400x400 RGBA, facing right, feet on y=392, standing body 320 px tall.\n\n")
            f.write("| # | file | height ratio | pose | used by |\n|---|---|---|---|---|\n")
            for i, (n, r, d, g) in enumerate(shots, 1):
                f.write(f"| {i} | {n}.png | {r} | {d} | {g} |\n")
            f.write(f"| {len(shots) + 1} | portrait.png | - | high-res bust portrait for the UI | ui |\n")
        print(f"{len(shots)} poses -> {args.out}")
    elif args.cmd == "build":
        doc = build(spec)
        kinds, projectiles, problems = check_counts(doc)
        if problems:
            raise SystemExit("; ".join(problems))
        with open(args.out, "w", encoding="utf-8") as f:
            json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
        print(f"{args.out}: {len(doc['anims'])} anims, {kinds} moves, {projectiles} projectiles")
    else:
        from forge_art import check_art, normalize
        shots = shot_list(spec)
        if args.cmd == "art":
            sys.exit(check_art(args.sprites, shots, args.write_meta))
        normalize(args.src, args.out, shots, args.mode, args.background)


if __name__ == "__main__":
    main()
