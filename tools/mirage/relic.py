import math

import forge
import garden
import kit
import palette


def view():
    forge.reset(400, 600, 10.6, 0.06, (0.0, 4.6), 64)
    palette.dawn_light(3.2, 2.6, 1.6)
    return palette.materials()


def body(mats, shade):
    kit.lathe([(1.5, 0), (1.5, 0.4), (1.0, 0.7), (0.52, 1.0), (0.44, 3.4), (0.95, 3.9), (1.45, 4.2), (1.45, 4.5), (0.2, 4.55)], (0, 0, 0), mats["stone"][1], 8)
    kit.lathe([(1.02, 4.5), (1.02, 6.0), (0.1, 6.05)], (0, 0.2, 0), mats[shade], 8)
    for k in range(8):
        a = (k + 0.5) / 8 * math.tau
        forge.tube([(1.12 * math.cos(a), 1.12 * math.sin(a), 4.5), (1.12 * math.cos(a), 1.12 * math.sin(a), 6.1)], [0.11, 0.11], mats["lacquer"], 6)
    kit.lathe([(2.25, 5.9), (2.05, 6.25), (0.95, 7.0), (0.36, 7.3), (0.34, 7.6), (0.02, 7.7)], (0, 0, 0), mats["stone"][2], 8)
    for k in range(8):
        a = (k + 0.5) / 8 * math.tau
        kit.lathe([(0.02, 0), (0.20, 0.10), (0.26, 0.36), (0.02, 0.66)], (2.18 * math.cos(a), 2.18 * math.sin(a), 5.86), mats["gold"], 8)
    kit.lathe([(0.02, 0), (0.44, 0.26), (0.40, 0.66), (0.02, 1.3)], (0, 0, 7.6), mats["gold"], 12)


def lantern(path):
    mats = view()
    body(mats, "paper")
    for k in range(6):
        garden.petal(mats["glass"][k % 2], (0, -0.2, 0.0), 1.7, 0.55, 1.05, (k - 2.5) * 0.5, 0.2)
    forge.render(path)


def lantern_out(path):
    mats = view()
    body(mats, "ash")
    forge.render(path)
