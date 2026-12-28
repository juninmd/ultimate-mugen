import field
import forge
import kit
import palette


def bell(path):
    forge.reset(460, 580, 11.4, 0.05, (0.0, 4.9), 64)
    palette.dusk_light(3.0, 2.8, 1.5)
    mats = palette.materials()
    forge.box((0, 0, 0.20), (7.2, 2.0, 0.5), mats["stone"][1], 0.12)
    for s in (-1, 1):
        forge.tube([(s * 3.0, 0, 0.2), (s * 2.55, 0, 7.6)], [0.34, 0.28], mats["wood"], 14)
        kit.lathe([(0.55, 0), (0.55, 0.4), (0.38, 0.6)], (s * 3.0, 0, 0.4), mats["gold"], 12)
    forge.box((0, 0, 6.7), (6.6, 0.44, 0.42), mats["wood"], 0.06)
    forge.box((0, 0, 7.7), (7.4, 0.6, 0.46), mats["wood"], 0.06)
    field.gable(mats, 0, 0.5, 7.9, 9.0, 1.4, 1.7)
    field.bell(mats, 0, 0, 1.9, 1.95)
    forge.tube([(0, 0, 5.9), (0, 0, 6.8)], [0.16, 0.16], mats["gold"], 8)
    forge.tube([(2.0, -1.2, 3.4), (4.4, -1.2, 3.6)], [0.27, 0.27], mats["wood"], 12)
    for x in (2.6, 3.9):
        forge.tube([(x, -1.1, 3.6), (x * 0.86, -0.2, 7.5)], [0.05, 0.05], mats["rope"], 6)
    forge.render(path)
