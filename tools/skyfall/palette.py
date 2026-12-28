import forge

STAR = (1.0, 0.040, 0.10)


def materials():
    return {
        "marble": [
            forge.stone(f"marble{k}", (0.150 * v, 0.135 * v, 0.175 * v), (0.58 * v, 0.53 * v, 0.60 * v), cracks=0.0, scale=1.1, bump=0.10, rough=0.30)
            for k, v in enumerate((0.75, 1.0, 1.2))
        ],
        "slate": [
            forge.stone(f"slate{k}", (0.022 * v, 0.018 * v, 0.036 * v), (0.120 * v, 0.092 * v, 0.165 * v), cracks=0.0, scale=1.4, bump=0.18, rough=0.36)
            for k, v in enumerate((0.8, 1.15))
        ],
        "rubble": forge.stone("rubble", (0.036, 0.026, 0.048), (0.270, 0.205, 0.290), cracks=0.0, scale=1.6, bump=0.9),
        "gold": forge.stone("gold", (0.30, 0.145, 0.030), (0.95, 0.58, 0.17), scale=3.0, bump=0.12, metal=0.75, rough=0.32),
        "steel": forge.stone("steel", (0.12, 0.12, 0.16), (0.62, 0.62, 0.72), scale=2.4, bump=0.12, metal=0.85, rough=0.28),
        "cloth": forge.stone("cloth", (0.13, 0.003, 0.010), (0.60, 0.020, 0.045), scale=0.9, bump=0.25, rough=0.7),
        "black": forge.stone("black", (0.012, 0.008, 0.016), (0.060, 0.040, 0.070), scale=1.2, bump=0.3),
        "star": forge.glow("star", STAR, 1.6),
        "ember": forge.glow("ember", STAR, 0.8),
        "core": forge.glow("core", (1.0, 0.30, 0.26), 1.35),
    }


def sky_light(top=3.4, side=2.6, under=2.2):
    forge.sun((0.30, 0.60, -0.75), (0.86, 0.80, 1.0), top)
    forge.sun((-0.85, 0.35, -0.15), (1.0, 0.26, 0.34), side)
    forge.sun((0.85, 0.30, -0.10), (0.46, 0.42, 1.0), side * 0.9)
    forge.sun((0.0, 0.50, 0.85), (1.0, 0.44, 0.24), under)
