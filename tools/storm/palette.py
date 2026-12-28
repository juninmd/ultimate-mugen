import forge

BOLT = (0.22, 0.95, 0.85)
AMBER = (1.0, 0.70, 0.25)


def recolored(material, color):
    for wire in list(material.node_tree.links):
        if wire.to_socket.name == "Emission Color" and wire.from_node.type == "VALTORGB":
            wire.from_node.color_ramp.elements[0].color = (*color, 1)
    return material


def materials():
    return {
        "block": forge.stone("block", (0.040, 0.062, 0.072), (0.20, 0.27, 0.29), scale=1.6, bump=0.55),
        "rock": forge.stone("rock", (0.022, 0.036, 0.044), (0.13, 0.18, 0.20), scale=0.9, bump=0.8),
        "wood": forge.stone("wood", (0.13, 0.022, 0.018), (0.42, 0.085, 0.050), scale=1.8, bump=0.4, squash=0.3),
        "cap": forge.stone("cap", (0.020, 0.026, 0.032), (0.085, 0.10, 0.115), scale=2.0, bump=0.3, rough=0.5),
        "gold": forge.stone("gold", (0.16, 0.13, 0.05), (0.58, 0.46, 0.20), scale=3.0, bump=0.2, metal=0.85, rough=0.36),
        "bronze": forge.stone("bronze", (0.06, 0.13, 0.11), (0.52, 0.36, 0.18), scale=2.2, bump=0.25, metal=0.8, rough=0.38),
        "rope": forge.stone("rope", (0.24, 0.20, 0.13), (0.62, 0.55, 0.40), scale=6.0, bump=0.5),
        "paper": forge.glow("paper", (0.80, 0.90, 0.92), 0.55),
        "wall": recolored(forge.stone("wall", (0.016, 0.028, 0.036), (0.10, 0.145, 0.165), cracks=3.0, scale=1.5, bump=0.9), BOLT),
        "paving": [
            forge.stone(f"paving{k}", (0.075 * v, 0.105 * v, 0.120 * v), (0.27 * v, 0.34 * v, 0.36 * v), scale=2.6, bump=0.7, squash=0.36, rough=0.45)
            for k, v in enumerate((0.78, 1.0, 1.22))
        ],
        "hot": forge.glow("hot", BOLT, 0.75),
        "rune": forge.glow("rune", BOLT, 3.0),
        "lamp": forge.glow("lamp", AMBER, 4.0),
    }


def void_light(top=4.4, side=2.2, under=1.0):
    forge.sun((0.25, 0.55, -0.80), (0.78, 0.94, 1.0), top)
    forge.sun((-0.85, 0.25, -0.25), (0.30, 0.95, 0.85), side)
    forge.sun((0.80, 0.35, 0.00), (0.35, 0.55, 0.90), side)
    forge.sun((0.0, 0.55, 0.85), (0.15, 0.75, 0.70), under)
