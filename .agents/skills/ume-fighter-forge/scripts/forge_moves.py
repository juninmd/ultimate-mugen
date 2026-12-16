from forge_kit import EFFECT_BY_ELEMENT, MOTIONS, hit, snd

BUTTONS = {"x": "punch", "y": "punch", "z": "punch", "a": "kick", "b": "kick", "c": "kick"}
EX_PAIR = {"punch": "x+y", "kick": "a+b"}
PROJECTILE_VARIANTS = {"x": ([5.5, 0], 1.0), "y": ([7.5, 0], 1.1), "a": ([3.2, 0], 0.9), "b": ([5.0, 0.6], 0.95)}
TYPE_PHASES = {
    "projectile": ["wind-up, energy gathering in the hands", "release, arms thrust forward", "follow-through, recovering"],
    "rising": ["crouched anticipation", "rising uppercut, fist high", "peak of the rise, body stretched up"],
    "rush": ["dash start, leaning forward", "first strike of a flurry", "second strike of a flurry", "finishing blow"],
    "teleport": ["vanishing, body blurred into a stance", "reappearing mid-strike", "strike recovery"],
    "counter": ["counter stance, ready to parry", "catching the attack", "counter strike"],
    "grab": ["lunging grab", "holding the opponent", "slamming the opponent"],
    "dive": ["air dive start", "diving strike, foot forward", "landing from the dive"],
    "beam": ["charging a beam, hands cupped", "firing the beam, arms locked", "beam aftermath, exhausted stance"],
}


def poses_for(spec):
    names = spec.get("poses")
    if names:
        return names
    count = len(TYPE_PHASES[spec["type"]])
    return [f"{spec['id']}{i}" for i in range(count)]


def command(spec, default_motion):
    if "input" in spec:
        return spec["input"]
    motion = MOTIONS[spec.get("motion", default_motion)]
    return f"{motion}, {spec.get('button', 'x')}"


def effect_anims(prefix, element, kind="orb", length=None):
    fx = EFFECT_BY_ELEMENT.get(element or "neutral", "orb") if kind == "orb" else kind
    frame = lambda phase, nohit=False: {"effect": {k: v for k, v in {"type": fx, "size": 13, "phase": phase, "length": length, "nohit": nohit or None}.items() if v is not None}, "ticks": 3}
    burst = lambda phase: {"effect": {"type": "burst", "size": 18, "phase": phase, "nohit": True}, "ticks": 3}
    return {f"{prefix}Fx": {"frames": [frame(p * 0.9) for p in range(4)]}, f"{prefix}Hit": {"frames": [burst(p * 0.25) for p in range(4)]}}


def special_body(spec, kind):
    t, p, el = spec["type"], poses_for(spec), spec.get("element")
    anim, extra = {}, {}
    dmg = spec.get("damage")
    if t == "projectile":
        anim = {"frames": [f"{p[0]}*8", f"{p[1]}*4", f"{p[1]}*10", f"{p[2]}*8", "idle0*3"]}
        extra = {"projectile": {"at": 2, "anim": f"{spec['id']}Fx", "hitAnim": f"{spec['id']}Hit", "speed": [5.5, 0], "offset": [44, -68], "damage": dmg or 70, "level": "medium", "element": el}, "sounds": snd(2, 3)}
    elif t == "beam":
        anim = {"frames": [f"{p[0]}*14", f"{p[1]}*6", f"{p[1]}*40", f"{p[2]}*12", "idle0*4"]}
        extra = {"projectile": {"at": 2, "anim": f"{spec['id']}Fx", "hitAnim": f"{spec['id']}Hit", "speed": [9, 0], "offset": [50, -68], "damage": dmg or 26, "hits": spec.get("hits", 8), "level": "medium", "removeTime": 90, "priority": 6, "missTime": 3, "hitflag": "MAFP", "element": el}, "sounds": snd(2, 4)}
    elif t == "rising":
        anim = {"frames": [f"{p[0]}*3", {"pose": p[1], "ticks": 4, "hit": {"part": "handF", "radius": 13}}, {"pose": p[2], "ticks": 4, "hit": {"part": "handF", "radius": 12}}, f"{p[2]}*10", "jumpDown*-1"]}
        extra = {"invuln": [1, 3], "moves": [{"at": 2, "vel": [2.4, -8.6]}], "hits": [hit(2, dmg or 70, "heavy", launch=True, hitstun=24, knockback=[-1, -3], element=el), hit(3, 40, "heavy", launch=True, knockback=[-3, -8], element=el)], "sounds": snd(2, 3)}
    elif t == "rush":
        each = dmg or 24
        anim = {"frames": [f"{p[0]}*5", {"pose": p[1], "ticks": 3, "hit": {"part": "handF", "radius": 10}}, {"pose": p[2], "ticks": 3, "hit": {"part": "handB", "radius": 11}}, {"pose": p[1], "ticks": 3, "hit": {"part": "handF", "radius": 10}}, {"pose": p[3], "ticks": 5, "hit": {"part": "footF", "radius": 12}}, f"{p[3]}*8", "idle0*3"]}
        extra = {"moves": [{"at": 2, "vel": [4, 0]}, {"at": 4, "vel": [3, 0]}, {"at": 5, "vel": [1.5, 0]}],
                 "hits": [hit(a, each, "light", hitstun=20, knockback=[-1, 0], element=el) for a in (2, 3, 4)] + [hit(5, each * 2.2, "heavy", knockback=[-5, 0], element=el)], "sounds": snd(2, 2)}
    elif t == "teleport":
        anim = {"frames": [f"{p[0]}*4", {"pose": p[0], "ticks": 3, "hurt": "none"}, {"pose": p[1], "ticks": 4, "hit": {"part": "handF", "radius": 12}}, f"{p[2]}*10", "idle0*3"]}
        extra = {"teleport": {"at": 2, "mode": "behind"}, "invuln": [1, 2], "cost": spec.get("cost", 200), "hits": [hit(3, dmg or 58, "heavy", knockback=[-4, 0], element=el)], "sounds": snd(1, 2)}
    elif t == "counter":
        anim = {"frames": [f"{p[0]}*4", f"{p[0]}*6", f"{p[1]}*3", {"pose": p[2], "ticks": 4, "hit": {"part": "handF", "radius": 12}}, f"{p[2]}*6", "idle0*4"]}
        extra = {"parry": {"window": [1, 3]}, "hits": [hit(4, dmg or 62, "heavy", launch=True, knockback=[-3, -6], element=el)], "sounds": snd(1, 5)}
    elif t == "grab":
        anim = {"frames": [f"{p[0]}*4", {"pose": p[0], "ticks": 3, "hit": {"part": "handF", "radius": 22}}, f"{p[1]}*10", f"{p[2]}*12", "idle0*6"]}
        extra = {"throw": {"damage": dmg or 120, "bind": [30, 0], "launch": [-3, -7], "at": 2}, "sounds": snd(1, 5)}
    elif t == "dive":
        anim = {"frames": [f"{p[0]}*4", {"pose": p[1], "ticks": 6, "hit": {"part": "footF", "radius": 12}}, {"pose": p[1], "ticks": 12, "hit": {"part": "footF", "radius": 12}}, f"{p[2]}*6"]}
        extra = {"when": "air", "moves": [{"at": 2, "vel": [4.5, 6]}], "hits": [hit(2, dmg or 64, "heavy", guard="high", launch=True, knockback=[-2, -4], element=el)], "sounds": snd(2, 2)}
    else:
        raise SystemExit(f"{spec['id']}: unknown type {t}")
    return anim, extra


def build_move(spec, kind, default_motion):
    anim, extra = special_body(spec, kind)
    move = {"id": spec["id"], "name": spec["name"], "input": command(spec, default_motion), "kind": kind, "anim": spec["id"]}
    move.update({k: v for k, v in extra.items() if v is not None})
    for k in ("cost", "simple", "armor", "afterimage", "flash", "shake", "voice"):
        if k in spec:
            move[k] = spec[k]
    anims = {spec["id"]: anim}
    if spec["type"] in ("projectile", "beam"):
        anims.update(effect_anims(spec["id"], spec.get("element"), "beam" if spec["type"] == "beam" else "orb", 160 if spec["type"] == "beam" else None))
        move["projectile"] = {k: v for k, v in move["projectile"].items() if v is not None}
    return anims, move


def projectile_variants(spec, base):
    out = []
    for button, (speed, scale) in PROJECTILE_VARIANTS.items():
        if button == spec.get("button", "x"):
            continue
        v = {**base, "id": f"{spec['id']}_{button}", "name": f"{spec['name']} ({button.upper()})", "input": f"{MOTIONS[spec.get('motion', 'qcf')]}, {button}"}
        v.pop("simple", None)
        v["projectile"] = {**base["projectile"], "speed": speed, "damage": round(base["projectile"]["damage"] * scale, 1)}
        out.append(v)
    return out


def ex_version(move):
    pair = EX_PAIR[BUTTONS.get(move["input"].split(", ")[-1], "punch")]
    ex = {**move, "id": f"ex_{move['id']}", "name": f"{move['name']} EX", "input": move["input"].rsplit(", ", 1)[0] + ", " + pair, "cost": 500, "fx": "aura"}
    ex.pop("simple", None)
    if "hits" in ex:
        ex["hits"] = [{**h, "damage": round(h["damage"] * 1.3, 1)} for h in ex["hits"]]
    if "projectile" in ex:
        ex["projectile"] = {**ex["projectile"], "damage": round(ex["projectile"]["damage"] * 1.3, 1), "hits": max(2, ex["projectile"].get("hits", 1))}
    if "throw" in ex:
        ex["throw"] = {**ex["throw"], "damage": round(ex["throw"]["damage"] * 1.3, 1)}
    return ex


def super_dressing(move, ultimate=False):
    move["invuln"] = [1, 7] if ultimate else [1, 3]
    move["superPause"] = {"at": 1, "time": 22, "darken": True}
    move["shake"] = {"at": 2, "time": 18, "ampl": 5, "freq": 75}
    move["afterimage"] = {"time": 45, "length": 10, "framegap": 2, "trans": "add"}
    move["sounds"] = snd(1, 4)
    return move
