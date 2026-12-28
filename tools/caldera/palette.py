import forge

LAVA = (1.0, 0.30, 0.045)
VIOLET = (0.60, 0.22, 1.0)


def molten(name, strength, scale, squash=1.0):
    material = forge.stone(name, (0.05, 0.008, 0.004), (0.22, 0.02, 0.008), 26.0, scale, 0.4, 0.0, 0.5, squash)
    tree = material.node_tree
    shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
    tone = next(n for n in tree.nodes if n.type == "VALTORGB")
    tone.color_ramp.elements[0].color, tone.color_ramp.elements[1].color = (0.60, 0.030, 0.006, 1), (1.0, 0.46, 0.07, 1)
    for wire in list(shader.inputs["Emission Color"].links) + list(shader.inputs["Emission Strength"].links):
        tree.links.remove(wire)
    tree.links.new(tone.outputs[0], shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = strength
    return material


def materials():
    return {
        "block": forge.stone("block", (0.022, 0.016, 0.026), (0.150, 0.105, 0.135), scale=1.7, bump=0.7),
        "rock": forge.stone("rock", (0.014, 0.010, 0.017), (0.105, 0.070, 0.090), scale=0.9, bump=0.9),
        "basalt": forge.stone("basalt", (0.018, 0.014, 0.024), (0.135, 0.095, 0.130), scale=1.1, bump=0.6),
        "iron": forge.stone("iron", (0.045, 0.030, 0.032), (0.26, 0.15, 0.12), scale=2.4, bump=0.35, metal=0.85, rough=0.38),
        "gold": forge.stone("gold", (0.11, 0.045, 0.020), (0.46, 0.21, 0.080), scale=3.0, bump=0.25, metal=0.85, rough=0.38),
        "bone": forge.stone("bone", (0.10, 0.060, 0.050), (0.46, 0.33, 0.26), scale=1.6, bump=0.5),
        "crust": forge.stone("crust", (0.016, 0.009, 0.010), (0.120, 0.060, 0.055), cracks=17.0, scale=0.55, bump=1.0),
        "wall": forge.stone("wall", (0.016, 0.010, 0.014), (0.105, 0.065, 0.078), cracks=9.0, scale=1.1, bump=0.9),
        "paving": [
            forge.stone(f"paving{k}", (0.040 * v, 0.030 * v, 0.042 * v), (0.235 * v, 0.165 * v, 0.200 * v), scale=2.6, bump=0.9, squash=0.36, rough=0.6)
            for k, v in enumerate((0.75, 1.0, 1.25))
        ],
        "lava": molten("lava", 1.25, 0.75, 0.5),
        "hot": forge.glow("hot", LAVA, 2.2),
        "rune": forge.glow("rune", (1.0, 0.44, 0.10), 4.0),
    }


def void_light(top=4.4, side=2.2, under=1.0):
    forge.sun((0.20, 0.60, -0.75), (0.80, 0.62, 1.0), top * 0.75)
    forge.sun((-0.85, 0.25, -0.20), (1.0, 0.36, 0.12), side * 1.5)
    forge.sun((0.80, 0.35, 0.05), VIOLET, side)
    forge.sun((0.0, 0.50, 0.90), (1.0, 0.30, 0.06), under * 3.4)
