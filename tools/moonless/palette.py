import forge

BLOOD = (1.0, 0.10, 0.16)
MOON = (0.78, 0.72, 1.0)


def materials():
    return {
        "stone": [
            forge.stone(f"stone{k}", (0.040 * v, 0.036 * v, 0.062 * v), (0.235 * v, 0.215 * v, 0.320 * v), scale=1.3, bump=0.5)
            for k, v in enumerate((0.75, 1.0, 1.25))
        ],
        "lacquer": forge.stone("lacquer", (0.120, 0.012, 0.022), (0.520, 0.060, 0.070), scale=1.8, bump=0.30, rough=0.42),
        "dark": forge.stone("dark", (0.010, 0.010, 0.018), (0.070, 0.060, 0.095), scale=1.8, bump=0.35, rough=0.5),
        "tile": forge.stone("tile", (0.018, 0.022, 0.044), (0.120, 0.130, 0.215), scale=2.4, bump=0.4, rough=0.45),
        "wood": forge.stone("wood", (0.030, 0.014, 0.014), (0.180, 0.085, 0.065), scale=2.6, bump=0.55),
        "bronze": forge.stone("bronze", (0.110, 0.066, 0.030), (0.560, 0.390, 0.190), scale=2.4, bump=0.22, metal=0.85, rough=0.32),
        "rust": forge.stone("rust", (0.026, 0.030, 0.034), (0.130, 0.155, 0.150), scale=2.6, bump=0.5, metal=0.4, rough=0.7),
        "bamboo": [
            forge.stone(f"bamboo{k}", (0.018 * v, 0.040 * v, 0.046 * v), (0.090 * v, 0.175 * v, 0.170 * v), scale=1.4, bump=0.2, rough=0.5)
            for k, v in enumerate((0.7, 1.1))
        ],
        "rope": forge.stone("rope", (0.24, 0.20, 0.16), (0.66, 0.58, 0.46), scale=4.0, bump=0.6),
        "paper": forge.stone("paper", (0.50, 0.48, 0.58), (0.92, 0.90, 1.0), scale=1.2, bump=0.05, rough=0.9),
        "lily": forge.glow("lily", BLOOD, 0.85),
        "stem": forge.stone("stem", (0.020, 0.050, 0.030), (0.080, 0.160, 0.090), scale=2.0, bump=0.2),
        "face": forge.glow("face", (0.80, 0.86, 1.0), 0.95),
        "ember": forge.glow("ember", BLOOD, 1.4),
    }


def black_moon(top=2.4, side=2.2, under=1.0):
    forge.sun((0.20, 0.65, -0.72), MOON, top)
    forge.sun((-0.85, 0.35, -0.15), (1.0, 0.16, 0.24), side)
    forge.sun((0.85, 0.35, -0.15), (0.46, 0.34, 1.0), side)
    forge.sun((0.0, 0.50, 0.85), (0.70, 0.20, 0.42), under)
