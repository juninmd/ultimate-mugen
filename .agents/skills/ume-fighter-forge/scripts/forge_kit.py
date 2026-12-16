MOTIONS = {
    "qcf": "~D, DF, F", "qcb": "~D, DB, B", "dp": "F, D, DF", "rdp": "B, D, DB",
    "hcf": "~B, DB, D, DF, F", "hcb": "~F, DF, D, DB, B", "bf": "~B, F", "fb": "~F, B",
    "dqcf": "~D, DF, F, D, DF, F", "dqcb": "~D, DB, B, D, DB, B", "dd": "D, D",
}

ARCHETYPES = {
    "balanced": {"life": 1000, "attack": 100, "defense": 100, "walk": [4.0, 2.4], "run": [7, 5], "jump": [-8.4, -2.5, 0, 2.6], "airJumps": 1, "airDashes": 1},
    "rushdown": {"life": 960, "attack": 102, "defense": 98, "walk": [4.4, 2.6], "run": [8, 5.5], "jump": [-8.6, -2.6, 0, 2.9], "airJumps": 1, "airDashes": 2},
    "grappler": {"life": 1100, "attack": 108, "defense": 104, "walk": [3.2, 2.2], "run": [5.6, 4.4], "jump": [-7.8, -2.2, 0, 2.2], "airJumps": 0, "airDashes": 0},
    "zoner": {"life": 980, "attack": 98, "defense": 100, "walk": [3.6, 2.6], "run": [6.4, 5], "jump": [-8.4, -2.5, 0, 2.5], "airJumps": 1, "airDashes": 1},
    "aerial": {"life": 970, "attack": 100, "defense": 98, "walk": [4.0, 2.6], "run": [7.2, 5.2], "jump": [-9.0, -2.6, 0, 2.9], "airJumps": 2, "airDashes": 2},
    "power": {"life": 1050, "attack": 106, "defense": 102, "walk": [3.4, 2.3], "run": [6, 4.6], "jump": [-8.0, -2.3, 0, 2.4], "airJumps": 1, "airDashes": 1},
}

EFFECT_BY_ELEMENT = {"fire": "fire", "ice": "ice", "lightning": "lightning", "water": "water", "earth": "shockwave", "wind": "orb", "dark": "darkfire", "neutral": "orb"}

CORE_POSES = [
    ("idle0", 1.0, "fighting stance, breathing in"), ("idle1", 1.0, "stance, chest slightly lower"), ("idle2", 1.0, "stance, lowest breath"), ("idle3", 1.0, "stance, rising back"),
    ("turn", 1.0, "turning around mid-stance"), ("walk0", 1.0, "walk cycle contact, front foot down"), ("walk1", 1.0, "walk cycle down"), ("walk2", 1.0, "walk cycle passing"),
    ("walk3", 1.0, "walk cycle other contact"), ("walk4", 1.0, "walk cycle other down"), ("walk5", 1.0, "walk cycle other passing"),
    ("crouch0", 0.82, "going down into crouch"), ("crouch", 0.68, "crouching guard-ready"), ("crouch1", 0.67, "crouch breathing"),
    ("jumpStart", 0.9, "knees bent before jump"), ("jumpUp", 1.05, "rising jump, body stretched"), ("jumpTuck", 0.75, "jump apex, knees tucked"), ("jumpTop", 0.8, "jump apex, ready"),
    ("flip0", 0.7, "forward flip 1/4"), ("flip1", 0.65, "forward flip 2/4 upside down"), ("flip2", 0.7, "forward flip 3/4"), ("flip3", 0.8, "forward flip 4/4"),
    ("jumpDown", 1.0, "falling, legs reaching for the floor"), ("land", 0.85, "landing crouch"),
    ("run0", 0.95, "sprint stride 1"), ("run1", 0.95, "sprint stride 2"), ("run2", 0.95, "sprint stride 3"), ("run3", 0.95, "sprint stride 4"), ("hop", 0.95, "back dash hop"),
    ("guard", 1.0, "standing block, arms up"), ("crouchGuard", 0.68, "crouching block"), ("airGuard", 0.85, "air block"),
    ("guardHit", 1.0, "standing block pushed back"), ("crouchGuardHit", 0.68, "crouch block pushed back"), ("airGuardHit", 0.85, "air block pushed"),
    ("hitH1", 1.0, "hit high, head snapped back light"), ("hitH2", 0.97, "hit high medium recoil"), ("hitH3", 0.95, "hit high heavy recoil, bent back"),
    ("hitL1", 0.97, "hit in the stomach light"), ("hitL2", 0.93, "hit in the stomach, doubled over"), ("hitL3", 0.9, "hit low heavy, folded"),
    ("hitCrouch", 0.66, "hit while crouching"), ("hitAir1", 0.8, "hit in the air, flung back"), ("hitAir2", 0.7, "spinning in the air after hit"),
    ("fall1", 0.6, "knocked down, falling back"), ("fall2", 0.5, "falling, back toward floor"), ("bounce", 0.4, "bouncing off the floor"),
    ("lie", 0.3, "lying on the floor"), ("getUp1", 0.45, "getting up, on one knee"), ("getUp2", 0.7, "getting up, rising"), ("getUp3", 0.9, "back to stance"),
    ("dead", 0.3, "knocked out on the floor"), ("trip", 0.55, "tripped, legs swept"), ("recover0", 0.75, "air recovery tuck"),
    ("win0", 1.0, "victory pose start"), ("win1", 1.0, "victory pose held"), ("lose", 0.8, "defeated, kneeling exhausted"),
    ("intro0", 1.0, "round intro gesture"), ("intro1", 1.0, "intro, settling into stance"),
    ("powerup0", 1.0, "charging energy, fists clenched"), ("powerup1", 1.0, "charging energy, arms spread"), ("powerup2", 1.0, "charging energy, roaring"),
    ("taunt0", 1.0, "taunt gesture start"), ("taunt1", 1.0, "taunt gesture end"),
    ("dfLie", 0.3, "defeated, lying face up"), ("dfProp", 0.45, "defeated, propped on one elbow"), ("dfProp2", 0.5, "defeated, propped up, looking at the rival"),
    ("dfSit0", 0.55, "defeated, sitting up"), ("dfSit1", 0.55, "defeated, sitting, head down"), ("dfKneel0", 0.7, "defeated, kneeling"),
    ("dfKneel1", 0.7, "defeated, kneeling, fist on the floor"), ("dfReach0", 0.4, "defeated, reaching out from the floor"), ("dfReach1", 0.45, "defeated, arm stretched toward the rival"),
    ("lowKick", 0.68, "crouching low kick, leg extended"), ("airLowKick", 0.85, "air kick aimed downward"),
]

LEVELS = {"light": (3, 3, 7, 28), "medium": (5, 4, 10, 45), "heavy": (7, 5, 14, 64)}

NORMALS = [
    ("jab", "Jab", "x", "stand", "light", "handF"), ("strong", "Straight", "y", "stand", "heavy", "handF"),
    ("lkick", "Snap Kick", "a", "stand", "light", "footF"), ("hkick", "Roundhouse", "b", "stand", "heavy", "footF"),
    ("cjab", "Crouch Jab", "x", "crouch", "light", "handF"), ("clk", "Crouch Kick", "a", "crouch", "light", "footF"),
    ("sweep", "Sweep", "b", "crouch", "heavy", "footF"), ("ajab", "Air Punch", "x", "air", "medium", "handF"),
    ("akick", "Air Kick", "b", "air", "heavy", "footF"),
]

POSE_PROMPTS = {"stand": "standing", "crouch": "crouching", "air": "airborne"}


def strike_anim(prefix, level, part):
    start, active, recover, _ = LEVELS[level]
    radius = 10 if level == "light" else 12
    return {"frames": [f"{prefix}0*{start}", {"pose": f"{prefix}1", "ticks": active, "hit": {"part": part, "radius": radius}}, f"{prefix}2*{recover}", "idle0*2"]}


def hit(at, damage, level, **extra):
    out = {"at": at, "damage": damage, "level": level}
    out.update({k: v for k, v in extra.items() if v is not None})
    return out


def snd(at, index):
    return [{"at": at, "snd": [200, index]}]


def normals(name_of):
    anims, moves = {}, []
    for mid, label, button, when, level, part in NORMALS:
        anims[mid] = strike_anim(mid, level, part)
        m = {"id": mid, "name": name_of(mid, label), "input": button, "kind": "normal", "anim": mid,
             "hits": [hit(2, LEVELS[level][3], level, guard="low" if mid in ("clk", "sweep") else ("high" if when == "air" else None),
                          launch=True if mid == "sweep" else None)],
             "sounds": snd(1, 1 if level == "heavy" else 0)}
        if when != "stand":
            m["when"] = when
        moves.append(m)
    anims["throw"] = {"frames": [{"pose": "throw0", "ticks": 3, "hit": {"part": "handF", "radius": 24}}, "throw1*8", "throw2*8", "idle0*6"]}
    extra = [
        {"id": "throw", "name": name_of("throw", "Throw"), "input": "x+a", "kind": "normal", "anim": "throw", "throw": {"damage": 88, "bind": [32, 0], "launch": [-4, -6], "at": 1}, "sounds": snd(1, 5)},
        {"id": "overhead", "name": name_of("overhead", "Overhead"), "input": "x+b", "kind": "normal", "anim": "hkick", "hits": [hit(2, 60, "medium", guard="high", hitstun=20)], "sounds": snd(1, 1)},
        {"id": "launcher", "name": name_of("launcher", "Launcher"), "input": "y", "kind": "normal", "when": "crouch", "anim": "strong", "hits": [hit(2, 56, "heavy", launch=True, hitstun=22, knockback=[-1, -6])], "sounds": snd(1, 1)},
        {"id": "lunge", "name": name_of("lunge", "Lunge"), "input": "F+y", "kind": "normal", "anim": "strong", "moves": [{"at": 1, "vel": [5.5, 0]}, {"at": 3, "vel": [1.5, 0]}], "hits": [hit(2, 70, "heavy", hitstun=22, knockback=[-3, -1])], "sounds": snd(1, 0)},
        {"id": "slide", "name": name_of("slide", "Slide"), "input": "F+a", "kind": "normal", "when": "stand", "anim": "sweep", "moves": [{"at": 1, "vel": [3, 0]}, {"at": 3, "vel": [1.2, 0]}], "hits": [hit(2, 52, "heavy", guard="low", launch=True, knockback=[-2, -5])], "sounds": snd(1, 5)},
        {"id": "divekick", "name": name_of("divekick", "Dive Kick"), "input": "y", "kind": "normal", "when": "air", "anim": "akick", "moves": [{"at": 1, "vel": [1.8, 2.5]}], "hits": [hit(2, 58, "heavy", guard="high", launch=True, knockback=[-1, 4])], "sounds": snd(1, 1)},
        {"id": "jab2", "name": name_of("jab2", "Jab Follow"), "input": "x", "kind": "normal", "anim": "jab", "hits": [hit(2, 25, "light", knockback=[-0.6, 0])], "rekka": {"after": ["jab"], "window": [1, 18], "contact": True}, "sounds": snd(1, 0)},
        {"id": "lkick2", "name": name_of("lkick2", "Kick Follow"), "input": "a", "kind": "normal", "anim": "lkick", "hits": [hit(2, 30, "light", knockback=[-0.8, 0])], "rekka": {"after": ["lkick"], "window": [1, 18], "contact": True}, "sounds": snd(1, 0)},
        {"id": "strong2", "name": name_of("strong2", "Straight Follow"), "input": "y", "kind": "normal", "anim": "strong", "hits": [hit(2, 52, "medium", knockback=[-3, 0])], "rekka": {"after": ["strong"], "window": [1, 16], "contact": True}, "sounds": snd(1, 1)},
    ]
    return anims, moves + extra


def core_anims():
    return {
        "idle": {"frames": ["idle0*10", "idle1*8", "idle2*10", "idle3*8", "idle2*10", "idle1*8"]},
        "turn": {"frames": ["turn*3", "turn*3"]},
        "walk": {"frames": [f"walk{i}*7" for i in range(6)]}, "walkBack": {"frames": [f"walk{i}*7" for i in range(5, -1, -1)]},
        "crouchStart": {"frames": ["crouch0*3", "crouch*2"]}, "crouch": {"frames": ["crouch*14", "crouch1*14"]},
        "crouchEnd": {"frames": ["crouch0*3", "idle0*2"]}, "crouchTurn": {"frames": ["crouch*3", "crouch*3"]},
        "jumpStart": {"frames": ["jumpStart*2", "jumpStart*2"]}, "jumpUp": {"frames": ["jumpUp*4", "jumpTuck*2", "jumpTop*-1"]},
        "jumpFwd": {"frames": ["jumpUp*4", "flip0*4", "flip1*4", "flip2*4", "flip3*4", "jumpTop*-1"]},
        "jumpBack": {"frames": ["jumpUp*3", "jumpTuck*2", "jumpTop*-1"]}, "jumpDown": {"frames": ["jumpDown*-1"]},
        "land": {"frames": ["land*2", "jumpStart*2", "idle0*1"]},
        "run": {"frames": ["run0*3", "run1*3", "run2*3", "run3*3"]}, "hop": {"frames": ["hop*4", "hop*4", "land*2"]},
        "guardStart": {"frames": ["guard*2"]}, "crouchGuardStart": {"frames": ["crouchGuard*2"]}, "airGuardStart": {"frames": ["airGuard*2"]},
        "guard": {"frames": ["guard*-1"]}, "crouchGuard": {"frames": ["crouchGuard*-1"]}, "airGuard": {"frames": ["airGuard*-1"]},
        "guardEnd": {"frames": ["guard*3"]}, "guardHit": {"frames": ["guardHit*3", "guard*-1"]},
        "crouchGuardHit": {"frames": ["crouchGuardHit*3", "crouchGuard*-1"]}, "airGuardHit": {"frames": ["airGuardHit*3", "airGuard*-1"]},
        "hitLight": {"frames": ["hitH1*3", "hitH2*6", "idle0*3"]}, "hitMedium": {"frames": ["hitH2*3", "hitH1*8", "idle0*3"]},
        "hitHeavy": {"frames": ["hitH3*3", "hitH2*10", "hitH1*4"]},
        "hitLowLight": {"frames": ["hitL1*3", "hitL2*6", "idle0*3"]}, "hitLowMedium": {"frames": ["hitL2*3", "hitL1*8", "idle0*3"]},
        "hitLowHeavy": {"frames": ["hitL3*3", "hitL2*10", "hitL1*4"]},
        "hitCrouch": {"frames": ["hitCrouch*3", "crouch1*8", "crouch*3"]}, "hitAir": {"frames": ["hitAir1*4", "hitAir2*-1"]},
        "fall": {"frames": ["fall1*6", "fall2*-1"]}, "bounce": {"frames": ["bounce*3", "bounce*-1"]}, "bounceAir": {"frames": ["fall2*3", "bounce*-1"]},
        "lieDown": {"frames": ["lie*-1"]}, "getUp": {"frames": ["lie*6", "getUp1*8", "getUp2*7", "getUp3*5", "idle0*3"]},
        "dead": {"frames": ["dead*-1"]}, "trip": {"frames": ["trip*4", "fall1*-1"]},
        "airRecover": {"frames": ["flip0*3", "recover0*3", "flip2*3", "flip3*3", "jumpDown*-1"]},
        "win": {"frames": ["win0*14", "win1*14"]}, "lose": {"frames": ["lose*-1"]}, "draw": {"frames": ["intro1*-1"]},
        "intro": {"frames": ["intro0*40", "intro1*10", "idle0*10"]}, "taunt": {"frames": ["taunt0*12", "taunt1*24", "idle0*6"]},
        "powerUp": {"frames": ["powerup0*3", "powerup1*3", "powerup2*6"], "loop": 0},
    }


def normal_poses():
    out = []
    for mid, label, _, when, _, _ in NORMALS:
        for i, phase in enumerate(("anticipation", "impact, limb fully extended", "recovery")):
            out.append((f"{mid}{i}", 0.68 if when == "crouch" else (0.85 if when == "air" else 1.0), f"{label} ({POSE_PROMPTS[when]}) {phase}"))
    out += [("throw0", 1.0, "grabbing the opponent"), ("throw1", 1.0, "lifting the opponent"), ("throw2", 1.0, "tossing the opponent away")]
    return out
