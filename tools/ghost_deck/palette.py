import forge

GHOST = (0.22, 1.0, 0.72)
AMBER = (1.0, 0.36, 0.04)


def materials():
    return {
        "plank": [
            forge.stone(f"plank{k}", (0.040 * v, 0.026 * v, 0.020 * v), (0.290 * v, 0.180 * v, 0.105 * v), scale=2.4, bump=0.8, squash=0.30, rough=0.55)
            for k, v in enumerate((0.72, 1.0, 1.28))
        ],
        "hull": forge.stone("hull", (0.018, 0.015, 0.018), (0.125, 0.086, 0.068), scale=1.4, bump=0.9),
        "mast": forge.stone("mast", (0.030, 0.026, 0.027), (0.180, 0.140, 0.110), scale=1.8, bump=0.6),
        "iron": forge.stone("iron", (0.030, 0.036, 0.042), (0.20, 0.23, 0.25), scale=2.6, bump=0.35, metal=0.85, rough=0.36),
        "gold": forge.stone("gold", (0.12, 0.070, 0.022), (0.52, 0.33, 0.105), scale=3.0, bump=0.25, metal=0.85, rough=0.34),
        "sail": forge.stone("sail", (0.050, 0.068, 0.076), (0.27, 0.33, 0.33), scale=0.9, bump=0.5),
        "rope": forge.stone("rope", (0.050, 0.040, 0.032), (0.26, 0.20, 0.14), scale=6.0, bump=0.6),
        "skin": forge.stone("skin", (0.034, 0.010, 0.036), (0.27, 0.075, 0.150), scale=0.8, bump=0.8, rough=0.34),
        "belly": forge.stone("belly", (0.16, 0.070, 0.105), (0.62, 0.34, 0.36), scale=1.4, bump=0.4, rough=0.36),
        "shell": forge.stone("shell", (0.12, 0.13, 0.13), (0.50, 0.52, 0.46), scale=3.0, bump=0.7),
        "ghost": forge.glow("ghost", GHOST, 1.5),
        "pale": forge.glow("pale", GHOST, 0.9),
        "amber": forge.glow("amber", AMBER, 1.0),
        "pupil": forge.glow("pupil", (0.0, 0.0, 0.0), 0.0),
    }


def night_light(top=4.2, side=2.4, under=1.2):
    forge.sun((0.25, 0.55, -0.80), (0.62, 0.86, 1.0), top * 0.8)
    forge.sun((-0.85, 0.30, -0.15), (0.20, 1.0, 0.76), side)
    forge.sun((0.85, 0.35, -0.10), (0.42, 0.50, 1.0), side * 0.9)
    forge.sun((0.0, 0.55, 0.85), (0.12, 0.80, 0.66), under * 1.6)
