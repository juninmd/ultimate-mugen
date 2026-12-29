import forge

BLOOD = (1.0, 0.045, 0.07)


def materials():
    return {
        "ashlar": [
            forge.stone(f"ashlar{k}", (0.060 * v, 0.058 * v, 0.085 * v), (0.230 * v, 0.215 * v, 0.270 * v), cracks=0.0, scale=1.2, bump=0.25, rough=0.45)
            for k, v in enumerate((0.75, 1.0, 1.3))
        ],
        "slate": [
            forge.stone(f"slate{k}", (0.020 * v, 0.018 * v, 0.030 * v), (0.095 * v, 0.082 * v, 0.120 * v), cracks=0.0, scale=1.5, bump=0.25, rough=0.34)
            for k, v in enumerate((0.85, 1.2))
        ],
        "iron": forge.stone("iron", (0.040, 0.042, 0.056), (0.200, 0.205, 0.245), scale=2.2, bump=0.25, metal=0.6, rough=0.42),
        "edge": forge.stone("edge", (0.17, 0.17, 0.21), (0.52, 0.52, 0.62), scale=2.4, bump=0.10, metal=0.7, rough=0.30),
        "gold": forge.stone("gold", (0.24, 0.115, 0.026), (0.82, 0.48, 0.15), scale=3.0, bump=0.12, metal=0.7, rough=0.34),
        "cloth": forge.stone("cloth", (0.09, 0.003, 0.010), (0.46, 0.015, 0.035), scale=0.9, bump=0.25, rough=0.75),
        "wood": forge.stone("wood", (0.045, 0.022, 0.014), (0.200, 0.105, 0.060), scale=2.6, bump=0.4, squash=0.3),
        "rope": forge.stone("rope", (0.18, 0.115, 0.060), (0.52, 0.37, 0.21), scale=6.0, bump=0.5),
        "wax": forge.stone("wax", (0.50, 0.42, 0.33), (0.85, 0.76, 0.62), scale=3.0, bump=0.1),
        "black": forge.stone("black", (0.010, 0.008, 0.014), (0.048, 0.036, 0.058), scale=1.2, bump=0.3),
        "blood": forge.glow("blood", BLOOD, 1.15),
        "flame": forge.glow("flame", (1.0, 0.34, 0.07), 1.7),
    }


def hall_light(top=3.0, side=2.4, under=1.6):
    forge.sun((0.30, 0.60, -0.75), (0.80, 0.82, 1.0), top)
    forge.sun((-0.85, 0.35, -0.15), (1.0, 0.50, 0.26), side)
    forge.sun((0.85, 0.30, -0.10), (0.42, 0.46, 1.0), side * 0.9)
    forge.sun((0.0, 0.50, 0.85), (1.0, 0.46, 0.22), under)
