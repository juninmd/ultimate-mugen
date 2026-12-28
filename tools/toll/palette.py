import forge

GOLD = (1.0, 0.64, 0.26)
EMBER = (1.0, 0.36, 0.12)
FROST = (0.40, 0.72, 0.95)


def materials():
    return {
        "stone": [
            forge.stone(f"stone{k}", (0.070 * v, 0.066 * v, 0.072 * v), (0.33 * v, 0.31 * v, 0.33 * v), scale=1.3, bump=0.5)
            for k, v in enumerate((0.75, 1.0, 1.25))
        ],
        "earth": forge.stone("earth", (0.060, 0.034, 0.020), (0.260, 0.160, 0.090), scale=0.9, bump=0.5),
        "wood": forge.stone("wood", (0.050, 0.024, 0.014), (0.270, 0.140, 0.072), scale=2.6, bump=0.55),
        "dark": forge.stone("dark", (0.016, 0.012, 0.016), (0.100, 0.070, 0.066), scale=2.0, bump=0.4),
        "bronze": forge.stone("bronze", (0.050, 0.070, 0.050), (0.420, 0.330, 0.170), scale=1.1, bump=0.22, metal=0.75, rough=0.36),
        "gold": forge.stone("gold", (0.240, 0.130, 0.034), (0.900, 0.620, 0.240), scale=2.4, bump=0.15, metal=0.9, rough=0.28),
        "steel": forge.stone("steel", (0.200, 0.230, 0.270), (0.760, 0.820, 0.880), scale=0.8, bump=0.08, metal=0.8, rough=0.22),
        "wrap": [forge.stone(f"wrap{k}", low, high, scale=4.0, bump=0.5) for k, (low, high) in enumerate((((0.014, 0.020, 0.050), (0.090, 0.120, 0.260)), ((0.110, 0.012, 0.016), (0.460, 0.050, 0.050)), ((0.030, 0.026, 0.024), (0.160, 0.140, 0.120))))],
        "straw": [forge.stone(f"straw{k}", low, high, scale=1.5, bump=0.1, rough=0.7) for k, (low, high) in enumerate((((0.150, 0.080, 0.026), (0.560, 0.330, 0.110)), ((0.240, 0.140, 0.050), (0.800, 0.540, 0.240))))],
        "plume": [forge.stone(f"plume{k}", low, high, scale=1.8, bump=0.1, rough=0.9) for k, (low, high) in enumerate((((0.540, 0.360, 0.200), (1.0, 0.840, 0.580)), ((0.420, 0.270, 0.160), (0.900, 0.700, 0.460))))],
        "cloth": [forge.stone(f"cloth{k}", low, high, scale=1.2, bump=0.3, rough=0.9) for k, (low, high) in enumerate((((0.120, 0.014, 0.014), (0.480, 0.066, 0.050)), ((0.020, 0.040, 0.080), (0.110, 0.190, 0.330))))],
        "frost": forge.stone("frost", (0.380, 0.470, 0.560), (0.860, 0.930, 1.0), scale=1.2, bump=0.25, rough=0.6),
        "rope": forge.stone("rope", (0.24, 0.17, 0.09), (0.70, 0.54, 0.32), scale=4.0, bump=0.6),
    }


def dusk_light(top=2.6, side=2.6, under=1.0):
    forge.sun((0.20, 0.62, -0.72), (1.0, 0.86, 0.68), top)
    forge.sun((-0.85, 0.30, -0.15), GOLD, side)
    forge.sun((0.85, 0.32, -0.15), FROST, side * 0.7)
    forge.sun((0.0, 0.50, 0.85), EMBER, under)
