import forge

ROSE = (1.0, 0.30, 0.52)
DAWN = (1.0, 0.66, 0.44)
AQUA = (0.36, 0.90, 0.92)


def materials():
    return {
        "stone": [
            forge.stone(f"stone{k}", (0.060 * v, 0.070 * v, 0.086 * v), (0.30 * v, 0.31 * v, 0.36 * v), scale=1.3, bump=0.5)
            for k, v in enumerate((0.75, 1.0, 1.25))
        ],
        "lacquer": forge.stone("lacquer", (0.150, 0.014, 0.030), (0.600, 0.070, 0.095), scale=1.8, bump=0.25, rough=0.35),
        "gold": forge.stone("gold", (0.200, 0.110, 0.034), (0.860, 0.600, 0.260), scale=2.4, bump=0.15, metal=0.9, rough=0.26),
        "bark": forge.stone("bark", (0.026, 0.018, 0.026), (0.150, 0.095, 0.105), scale=2.6, bump=0.6),
        "leaf": [
            forge.stone(f"leaf{k}", low, high, scale=1.4, bump=0.2, rough=0.6)
            for k, (low, high) in enumerate((((0.20, 0.018, 0.040), (0.74, 0.090, 0.120)), ((0.26, 0.050, 0.030), (0.90, 0.230, 0.110)), ((0.16, 0.020, 0.070), (0.62, 0.110, 0.260))))
        ],
        "glass": [
            forge.stone(f"glass{k}", low, high, scale=0.5, bump=0.12, rough=0.06)
            for k, (low, high) in enumerate((((0.32, 0.060, 0.150), (0.92, 0.420, 0.560)), ((0.44, 0.160, 0.240), (1.0, 0.660, 0.720)), ((0.12, 0.240, 0.300), (0.50, 0.840, 0.880))))
        ],
        "water": forge.stone("water", (0.012, 0.070, 0.100), (0.060, 0.250, 0.310), scale=0.7, bump=0.10, rough=0.05),
        "sheen": forge.stone("sheen", (0.180, 0.130, 0.190), (0.700, 0.420, 0.520), scale=0.5, bump=0.08, rough=0.05),
        "pad": forge.stone("pad", (0.014, 0.070, 0.050), (0.080, 0.300, 0.200), scale=1.6, bump=0.25, rough=0.5),
        "silver": forge.glow("silver", (0.62, 0.90, 0.96), 0.72),
        "paper": forge.glow("paper", (1.0, 0.60, 0.30), 1.5),
        "ash": forge.stone("ash", (0.050, 0.048, 0.060), (0.200, 0.190, 0.230), scale=1.6, bump=0.3),
        "heart": forge.glow("heart", (1.0, 0.74, 0.62), 1.5),
    }


def dawn_light(top=2.8, side=2.2, under=1.2):
    forge.sun((0.25, 0.62, -0.72), (1.0, 0.84, 0.80), top)
    forge.sun((-0.85, 0.32, -0.15), DAWN, side)
    forge.sun((0.85, 0.32, -0.15), AQUA, side * 0.8)
    forge.sun((0.0, 0.50, 0.85), ROSE, under)
