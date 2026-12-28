import forge

PETAL = (1.0, 0.56, 0.76)
MOONLIT = (0.62, 0.76, 1.0)
JADE = (0.24, 0.62, 0.74)


def materials():
    return {
        "stone": [
            forge.stone(f"stone{k}", (0.026 * v, 0.036 * v, 0.062 * v), (0.150 * v, 0.190 * v, 0.290 * v), scale=1.3, bump=0.5)
            for k, v in enumerate((0.75, 1.0, 1.25))
        ],
        "slate": forge.stone("slate", (0.012, 0.022, 0.044), (0.080, 0.130, 0.220), scale=0.8, bump=0.12, rough=0.22),
        "bark": forge.stone("bark", (0.014, 0.012, 0.022), (0.110, 0.082, 0.110), scale=2.6, bump=0.7),
        "bloom": [
            forge.stone(f"bloom{k}", low, high, scale=1.5, bump=0.35, rough=0.8)
            for k, (low, high) in enumerate((((0.420, 0.140, 0.270), (0.960, 0.520, 0.700)), ((0.560, 0.260, 0.380), (1.0, 0.740, 0.840)), ((0.260, 0.080, 0.220), (0.760, 0.330, 0.580))))
        ],
        "petal": forge.glow("petal", (1.0, 0.62, 0.78), 0.85),
        "blade": forge.glow("blade", (0.86, 0.80, 1.0), 0.95),
        "steel": forge.stone("steel", (0.180, 0.190, 0.270), (0.680, 0.700, 0.900), scale=0.8, bump=0.08, metal=0.8, rough=0.2),
        "gold": forge.stone("gold", (0.150, 0.090, 0.040), (0.720, 0.500, 0.260), scale=2.4, bump=0.15, metal=0.9, rough=0.28),
        "wrap": forge.stone("wrap", (0.030, 0.020, 0.060), (0.170, 0.110, 0.280), scale=4.0, bump=0.5),
        "rope": forge.stone("rope", (0.24, 0.21, 0.22), (0.70, 0.64, 0.62), scale=4.0, bump=0.6),
        "paper": forge.glow("paper", (0.92, 0.90, 1.0), 0.8),
        "moss": forge.stone("moss", (0.010, 0.036, 0.044), (0.050, 0.150, 0.160), scale=1.8, bump=0.4),
    }


def night_light(top=2.4, side=2.0, under=1.0):
    forge.sun((0.25, 0.62, -0.72), MOONLIT, top)
    forge.sun((-0.85, 0.32, -0.15), PETAL, side)
    forge.sun((0.85, 0.32, -0.15), JADE, side)
    forge.sun((0.0, 0.50, 0.85), (0.92, 0.36, 0.66), under)
