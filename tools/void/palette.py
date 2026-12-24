import forge

CYAN = (0.10, 0.85, 1.0)
GOLD = (1.0, 0.62, 0.12)


def recolored(material, color):
    tree = material.node_tree
    for wire in list(tree.links):
        if wire.to_socket.name == "Emission Color" and wire.from_node.type == "VALTORGB":
            wire.from_node.color_ramp.elements[0].color = (*color, 1)
    return material


def materials():
    return {
        "marble": forge.stone("marble", (0.17, 0.16, 0.24), (0.56, 0.54, 0.68), scale=1.4, bump=0.35, rough=0.55),
        "block": forge.stone("block", (0.075, 0.070, 0.125), (0.31, 0.29, 0.42), scale=1.6, bump=0.55),
        "gold": forge.stone("gold", (0.36, 0.20, 0.05), (0.86, 0.58, 0.20), scale=3.0, bump=0.2, metal=0.85, rough=0.34),
        "rock": forge.stone("rock", (0.040, 0.034, 0.080), (0.20, 0.17, 0.32), scale=0.9, bump=0.8),
        "wall": recolored(forge.stone("wall", (0.030, 0.026, 0.065), (0.16, 0.14, 0.26), cracks=3.2, scale=1.5, bump=0.9), CYAN),
        "paving": [
            forge.stone(f"paving{k}", (0.17 * v, 0.16 * v, 0.23 * v), (0.50 * v, 0.47 * v, 0.58 * v), scale=2.6, bump=0.7, squash=0.36)
            for k, v in enumerate((0.78, 1.0, 1.22))
        ],
        "hot": forge.glow("hot", CYAN, 0.85),
        "rune": forge.glow("rune", CYAN, 3.2),
        "flare": forge.glow("flare", GOLD, 3.0),
        "shade": forge.stone("shade", (0.010, 0.009, 0.026), (0.030, 0.026, 0.060), scale=2.0),
    }


def void_light(top=5.0, side=2.4, under=1.6):
    forge.sun((0.30, 0.55, -0.80), (0.86, 0.84, 1.0), top)
    forge.sun((-0.85, 0.20, -0.20), (1.0, 0.30, 0.85), side)
    forge.sun((0.80, 0.30, 0.05), (0.30, 0.55, 1.0), side)
    forge.sun((0.0, 0.55, 0.85), (0.15, 0.80, 1.0), under)
