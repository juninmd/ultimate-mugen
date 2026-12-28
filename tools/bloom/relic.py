import forge
import grove
import palette


def view():
    forge.reset(520, 600, 13.0, 0.04, (0.0, 5.9), 64)
    palette.night_light(3.2, 2.6, 1.5)
    return palette.materials()


def tree(path):
    mats = view()
    grove.cherry(mats, (0, 0, 0.2), 10.6, 4.4, 21, 5, 0.52, glow=0.7)
    grove.rope(mats, 0.15, -0.62, 2.9, 0.62, 0.11)
    forge.render(path)


def tree_bare(path):
    mats = view()
    grove.cherry(mats, (0, 0, 0.2), 10.6, 4.4, 21, 5, 0.52, bare=True)
    grove.rope(mats, 0.15, -0.62, 2.9, 0.62, 0.11)
    forge.render(path)
