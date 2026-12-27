import math
import random

from story_objects_art import CABIN_DARK, CHROME, INK, IRON, WOOD, WOOD_DARK, Canvas, barrel_frame, write

STEEL = [(178, 220, 240), (104, 148, 196), (62, 88, 150), (42, 54, 108), (28, 32, 72)]
NEON = [(255, 220, 255), (255, 110, 220), (190, 50, 190)]
CYAN = [(230, 255, 255), (90, 240, 255), (30, 160, 220)]
BAMBOO = [(214, 236, 130), (150, 196, 84), (96, 146, 66), (58, 100, 58), (36, 66, 48)]
ROCK = [(150, 116, 112), (108, 78, 84), (78, 54, 66), (50, 34, 48), (32, 22, 36)]
LAVA = [(255, 250, 190), (255, 206, 70), (255, 130, 30), (214, 56, 28)]
PAPER = [(255, 250, 214), (255, 222, 140), (244, 160, 76), (206, 92, 60)]
RED = [(255, 170, 140), (236, 84, 70), (186, 44, 54), (128, 28, 50), (78, 20, 44)]
BLACK = [(150, 150, 172), (88, 86, 110), (54, 52, 74), (34, 30, 50), (20, 18, 34)]
MUZZLE = (255, 246, 190, 255)


def ball(u, v):
    return 0.05 + math.hypot(u - 0.32, v - 0.28) * 1.15


def rgba(color):
    return color + (255,)


def truck():
    c = Canvas(416, 176)
    body = [(10, 60), (22, 48), (266, 48), (274, 60), (274, 138), (10, 138)]
    cab = [(280, 62), (340, 62), (392, 100), (404, 112), (404, 138), (280, 138)]
    c.shape(STEEL, lambda d: d.polygon(body, fill=255), lambda u, v: 0.05 + v * 0.8)
    c.shape(STEEL, lambda d: d.polygon(cab, fill=255), lambda u, v: v * 0.7)
    c.shape(CYAN, lambda d: d.polygon([(318, 72), (338, 72), (378, 102), (318, 102)], fill=255), lambda u, v: v)
    c.shape(BLACK, lambda d: d.polygon([(20, 138), (400, 138), (388, 150), (32, 150)], fill=255))
    for x in (56, 118, 180, 242):
        c.shape(BLACK[1:], lambda d: d.line([(x, 54), (x, 132)], fill=255, width=3))
    c.shape(NEON, lambda d: d.rectangle([18, 92, 268, 99], fill=255), lambda u, v: abs(v - 0.5) * 2)
    c.shape(CYAN, lambda d: d.rectangle([18, 106, 268, 109], fill=255), lambda u, v: 0.3)
    for x in (56, 206, 338):
        c.shape(CYAN, lambda d: d.ellipse([x - 32, 150, x + 32, 166], fill=255), lambda u, v: v)
        c.shape(CYAN[:1], lambda d: d.ellipse([x - 16, 151, x + 16, 157], fill=255))
    d = c.draw()
    d.rectangle([396, 114, 406, 126], fill=MUZZLE)
    d.rectangle([8, 112, 14, 126], fill=rgba(RED[1]))
    d.line([(24, 50), (264, 50)], fill=rgba(STEEL[0]), width=2)
    for x in range(28, 262, 26):
        d.point((x, 130), fill=rgba(CHROME[0]))
    c.outline()
    return c.image


def log():
    c = Canvas(112, 112)
    c.shape(BAMBOO, lambda d: d.ellipse([4, 4, 107, 107], fill=255), ball)
    c.shape(BAMBOO[3:], lambda d: d.ellipse([18, 18, 93, 93], fill=255), ball)
    c.shape(BAMBOO, lambda d: d.ellipse([22, 22, 89, 89], fill=255), lambda u, v: 0.25 + ball(u, v) * 0.7)
    d = c.draw()
    for k in range(7):
        a = k * math.tau / 7
        x, y = 56 + math.cos(a) * 26, 56 + math.sin(a) * 26
        c.shape(BAMBOO, lambda m: m.ellipse([x - 11, y - 11, x + 11, y + 11], fill=255), ball)
        c.shape(BAMBOO[3:], lambda m: m.ellipse([x - 6, y - 6, x + 6, y + 6], fill=255))
    c.shape(BAMBOO, lambda m: m.ellipse([45, 45, 67, 67], fill=255), ball)
    c.shape(BAMBOO[3:], lambda m: m.ellipse([50, 50, 62, 62], fill=255))
    d.arc([10, 10, 101, 101], 0, 359, fill=rgba(WOOD_DARK[2]), width=4)
    c.outline()
    return c.image


def boulder():
    c = Canvas(120, 120)
    rng = random.Random(5)
    rim = [(60 + math.cos(k * math.tau / 14) * r, 60 + math.sin(k * math.tau / 14) * r) for k in range(14) for r in [rng.randint(48, 57)]]
    c.shape(ROCK, lambda d: d.polygon(rim, fill=255), ball)
    for start in (0.4, 2.2, 3.9, 5.3):
        path, a, r = [(60, 60)], start, 0
        while r < 46:
            r += rng.randint(9, 14)
            a += rng.uniform(-0.35, 0.35)
            path.append((60 + math.cos(a) * r, 60 + math.sin(a) * r))
        c.shape(LAVA[1:], lambda d: d.line(path, fill=255, width=7), lambda u, v: 0.9)
        c.shape(LAVA, lambda d: d.line(path, fill=255, width=3), lambda u, v: 0.2)
    c.shape(LAVA, lambda d: d.ellipse([48, 48, 72, 72], fill=255), lambda u, v: math.hypot(u - 0.5, v - 0.5) * 1.6)
    d = c.draw()
    for _ in range(26):
        a, r = rng.uniform(0, math.tau), rng.uniform(18, 44)
        d.point((60 + math.cos(a) * r, 60 + math.sin(a) * r), fill=rgba(ROCK[rng.randint(0, 1)]))
    c.outline()
    return c.image


def cart_wheel():
    c = Canvas(112, 112)
    c.shape(WOOD_DARK, lambda d: d.ellipse([3, 3, 108, 108], fill=255), ball)
    c.shape(IRON, lambda d: d.arc([3, 3, 108, 108], 0, 359, fill=255, width=6), ball)
    c.shape(CABIN_DARK, lambda d: d.ellipse([20, 20, 91, 91], fill=255))
    for k in range(4):
        a = k * math.pi / 4 + 0.2
        dx, dy = math.cos(a) * 40, math.sin(a) * 40
        c.shape(WOOD, lambda d: d.line([(56 - dx, 56 - dy), (56 + dx, 56 + dy)], fill=255, width=9), lambda u, v: 0.2 + v * 0.6)
    c.shape(RED, lambda d: d.ellipse([40, 40, 72, 72], fill=255), ball)
    c.shape(IRON, lambda d: d.ellipse([49, 49, 63, 63], fill=255), ball)
    c.outline()
    return c.image


def rocket():
    c = Canvas(48, 104)
    c.shape(WOOD, lambda d: d.rectangle([22, 2, 26, 60], fill=255))
    c.shape(RED, lambda d: d.rectangle([12, 34, 36, 82], fill=255), lambda u, v: abs(u - 0.3) * 1.2)
    c.shape(PAPER, lambda d: d.rectangle([12, 44, 36, 50], fill=255))
    c.shape(PAPER, lambda d: d.rectangle([12, 66, 36, 72], fill=255))
    c.shape(STEEL, lambda d: d.polygon([(8, 82), (40, 82), (24, 101)], fill=255), lambda u, v: u)
    c.shape(LAVA, lambda d: d.polygon([(14, 34), (34, 34), (28, 12), (24, 22), (19, 8)], fill=255), lambda u, v: 1 - v)
    c.outline()
    return c.image


def sign():
    c = Canvas(96, 88)
    c.shape(BLACK, lambda d: d.rounded_rectangle([6, 14, 89, 72], 8, fill=255), lambda u, v: 0.2 + v * 0.7)
    c.shape(NEON, lambda d: d.rounded_rectangle([12, 20, 83, 66], 6, outline=255, width=4), lambda u, v: abs(v - 0.5))
    c.shape(CYAN, lambda d: d.polygon([(52, 24), (34, 46), (46, 46), (40, 62), (62, 38), (49, 38)], fill=255), lambda u, v: v * 0.7)
    c.shape(IRON, lambda d: d.line([(20, 14), (12, 2)], fill=255, width=4))
    c.shape(IRON, lambda d: d.line([(74, 14), (86, 4)], fill=255, width=4))
    d = c.draw()
    for x, y in ((8, 80), (30, 84), (66, 82), (88, 78)):
        d.line([(x, y), (x + 4, y - 7)], fill=rgba(CYAN[1]), width=2)
    c.outline()
    return c.image


def spear():
    c = Canvas(40, 160)
    c.shape(BAMBOO, lambda d: d.polygon([(12, 4), (28, 4), (28, 128), (20, 157), (12, 128)], fill=255), lambda u, v: abs(u - 0.3) * 1.3)
    c.shape(PAPER, lambda d: d.polygon([(16, 122), (24, 122), (20, 155)], fill=255), lambda u, v: v * 0.5)
    d = c.draw()
    for y in (32, 64, 96, 122):
        d.rectangle([10, y, 30, y + 3], fill=rgba(BAMBOO[3]))
        d.line([(11, y - 1), (29, y - 1)], fill=rgba(BAMBOO[0]))
    c.shape(RED, lambda m: m.polygon([(28, 10), (38, 18), (28, 24)], fill=255))
    c.outline()
    return c.image


def ember():
    c = Canvas(88, 128)
    c.shape(LAVA[1:], lambda d: d.polygon([(10, 88), (18, 40), (28, 58), (40, 6), (52, 48), (64, 26), (78, 88)], fill=255), lambda u, v: 1 - v)
    c.shape(LAVA, lambda d: d.polygon([(24, 84), (32, 54), (42, 34), (54, 62), (62, 84)], fill=255), lambda u, v: 0.6 - v * 0.6)
    c.shape(ROCK, lambda d: d.ellipse([10, 58, 77, 124], fill=255), ball)
    for path in ([(24, 82), (40, 92), (36, 112)], [(40, 92), (60, 84), (68, 96)], [(44, 66), (52, 76), (60, 84)]):
        c.shape(LAVA, lambda d: d.line(path, fill=255, width=4), lambda u, v: 0.3)
    c.outline()
    return c.image


def lantern():
    c = Canvas(80, 112)
    c.shape(LAVA, lambda d: d.polygon([(16, 34), (24, 12), (32, 24), (42, 2), (50, 24), (60, 10), (64, 36)], fill=255), lambda u, v: 1 - v)
    c.shape(PAPER, lambda d: d.ellipse([8, 28, 71, 100], fill=255), lambda u, v: math.hypot(u - 0.5, v - 0.5) * 1.5)
    c.shape(WOOD_DARK, lambda d: d.rectangle([24, 24, 56, 32], fill=255))
    c.shape(WOOD_DARK, lambda d: d.rectangle([24, 96, 56, 104], fill=255))
    d = c.draw()
    for y in (44, 56, 68, 80):
        d.arc([8, y - 8, 71, y + 8], 10, 170, fill=rgba(PAPER[3]))
    d.line([(40, 104), (40, 111)], fill=rgba(RED[1]), width=3)
    c.outline()
    return c.image


def cage(stage):
    c = Canvas(128, 176)
    if stage == 2:
        c.shape(WOOD_DARK, lambda d: d.rectangle([10, 156, 118, 172], fill=255))
        for x0, y0, x1, y1 in ((14, 150, 60, 132), (40, 154, 96, 146), (84, 150, 116, 120), (20, 156, 30, 118)):
            c.shape(IRON, lambda d: d.line([(x0, y0), (x1, y1)], fill=255, width=6), lambda u, v: u)
        c.outline()
        return c.image
    c.shape(CABIN_DARK, lambda d: d.rectangle([14, 26, 114, 158], fill=255), lambda u, v: v)
    c.shape(BLACK[2:], lambda d: d.ellipse([46, 58, 82, 98], fill=255))
    c.shape(BLACK[2:], lambda d: d.polygon([(34, 156), (40, 104), (56, 94), (72, 94), (88, 104), (94, 156)], fill=255))
    d = c.draw()
    for x in (56, 68):
        d.rectangle([x, 76, x + 5, 79], fill=MUZZLE)
    for k in range(6):
        x = 14 + k * 18
        bend = (8 if k == 2 else -6 if k == 3 else 0) * stage
        c.shape(IRON, lambda m: m.line([(x + 4, 24), (x + 4 + bend, 92), (x + 4, 160)], fill=255, width=6), lambda u, v: u)
    for y in (16, 154):
        c.shape(WOOD, lambda m: m.rectangle([6, y, 121, y + 16], fill=255), lambda u, v: 0.2 + v * 0.7)
    c.shape(PAPER, lambda m: m.rounded_rectangle([50, 108, 78, 132], 4, fill=255), lambda u, v: 0.3 + v * 0.6)
    d = c.draw()
    d.arc([54, 96, 74, 118], 180, 360, fill=rgba(CHROME[2]), width=4)
    d.rectangle([62, 116, 66, 126], fill=INK)
    c.outline()
    return c.image


def bomb(stage):
    c = Canvas(96, 112)
    if stage == 2:
        for x0, x1 in ((12, 36), (40, 60), (62, 86)):
            c.shape(BLACK, lambda d: d.polygon([(x0, 108), (x0 + 4, 92), (x1 - 4, 88), (x1, 108)], fill=255))
        c.shape(CHROME, lambda d: d.line([(30, 92), (44, 80), (60, 94)], fill=255, width=3))
        c.outline()
        return c.image
    c.shape(BLACK, lambda d: d.ellipse([8, 28, 87, 107], fill=255), ball)
    c.shape(IRON, lambda d: d.rectangle([38, 18, 58, 32], fill=255), lambda u, v: u)
    c.shape(WOOD, lambda d: d.line([(48, 18), (54, 8), (66, 6)], fill=255, width=5))
    c.shape(LAVA, lambda d: d.polygon([(62, 6), (72, 0), (70, 8), (80, 10), (70, 14), (68, 22), (62, 14)], fill=255), lambda u, v: u * 0.8)
    c.shape(RED, lambda d: d.rounded_rectangle([24, 54, 72, 80], 5, fill=255), lambda u, v: 0.4 + v * 0.4)
    d = c.draw()
    for x in (30, 42, 54):
        d.rectangle([x, 60, x + 8, 74], fill=rgba(LAVA[1] if stage == 0 else LAVA[3]))
        d.rectangle([x + 3, 63, x + 5, 71], fill=rgba(RED[3]))
    if stage == 1:
        d.line([(20, 46), (34, 52), (30, 62)], fill=rgba(CHROME[1]), width=2)
        d.line([(76, 84), (64, 92)], fill=rgba(CHROME[1]), width=2)
    c.outline()
    return c.image


def powder(stage):
    frame = barrel_frame(stage)
    px = frame.load()
    for y in range(frame.size[1]):
        for x in range(frame.size[0]):
            r, g, b, a = px[x, y]
            if a and b > r + 24:
                level = min(4, int((255 - max(g, b)) / 36))
                px[x, y] = rgba(RED[level])
    return frame


def main():
    for name, make in (("truck", truck), ("log", log), ("boulder", boulder), ("wheel", cart_wheel), ("rocket", rocket), ("sign", sign), ("spear", spear), ("ember", ember), ("lantern", lantern)):
        write(name, [make()])
    for name, make in (("cage", cage), ("bomb", bomb), ("powder", powder)):
        write(name, [make(stage) for stage in range(3)])


if __name__ == "__main__":
    main()
