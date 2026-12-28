import forge

FIRE = (1.0, 0.34, 0.06)
AURORA = (0.16, 1.0, 0.72)


def materials():
    return {
        "ice": [
            forge.stone(f"ice{k}", (0.105 * v, 0.290 * v, 0.460 * v), (0.46 * v, 0.76 * v, 0.90 * v), scale=0.42, bump=0.30, rough=0.08)
            for k, v in enumerate((0.55, 0.9, 1.2))
        ],
        "snow": forge.stone("snow", (0.42, 0.54, 0.70), (0.86, 0.92, 1.0), scale=0.9, bump=0.30, rough=0.85),
        "stone": [
            forge.stone(f"stone{k}", (0.050 * v, 0.062 * v, 0.098 * v), (0.235 * v, 0.275 * v, 0.370 * v), scale=1.5, bump=0.55)
            for k, v in enumerate((0.8, 1.1))
        ],
        "iron": forge.stone("iron", (0.020, 0.018, 0.026), (0.150, 0.120, 0.120), scale=2.2, bump=0.35, metal=0.7, rough=0.42),
        "silver": forge.stone("silver", (0.20, 0.25, 0.34), (0.72, 0.80, 0.92), scale=2.4, bump=0.12, metal=0.8, rough=0.26),
        "cloth": forge.stone("cloth", (0.018, 0.030, 0.090), (0.110, 0.170, 0.400), scale=0.9, bump=0.25, rough=0.7),
        "wood": forge.stone("wood", (0.022, 0.012, 0.010), (0.140, 0.075, 0.045), scale=2.8, bump=0.6),
        "coal": forge.glow("coal", FIRE, 1.7),
        "frost": forge.glow("frost", (0.42, 0.86, 1.0), 0.9),
        "heart": forge.glow("heart", (0.62, 0.95, 1.0), 1.5),
    }


def polar_light(top=3.2, side=2.4, under=1.5):
    forge.sun((0.25, 0.60, -0.75), (0.80, 0.92, 1.0), top)
    forge.sun((-0.85, 0.30, -0.20), (0.30, 1.0, 0.78), side)
    forge.sun((0.85, 0.30, -0.15), (0.62, 0.42, 1.0), side * 0.9)
    forge.sun((0.0, 0.50, 0.85), (0.40, 0.66, 1.0), under)
