import math

import bpy
import numpy as np

import haussmann
import landmarks
import props
import quay
import dusk
from batch import kit, leafy
from kit import forge

EYE = dict(at=(0, 0, 1.5), look=(0, 40, 1.5), lens=36 * 1.1 * 941 / 1672, shift=0.08 * 941 / 1672)
LEAN_LEFT, LEAN_RIGHT = -math.atan(7.0 / 52.5), math.atan(8.8 / 52.5)
SHOPS = ((0.30, 0.030, 0.022), (0.022, 0.10, 0.085), (0.035, 0.055, 0.17), (0.20, 0.10, 0.035))


def row(m, start, heading, side, plan, seed):
    at, places = np.array(start, float), []
    for k, (bays, shop, cover) in enumerate(plan):
        items, place = haussmann.building(m, at, heading, side, bays, SHOPS[shop], cover, seed + k)
        places.append((items, place, bays * haussmann.BAY))
        at = at + np.array([math.sin(heading), math.cos(heading)]) * (bays * haussmann.BAY + 0.02)
    return places


def lights():
    forge.sun((-0.62, -0.62, -0.30), (1.0, 0.54, 0.20), 5.6, 0.03)
    forge.sun((0.30, 0.90, -0.42), (0.86, 0.56, 0.74), 1.35, 0.6)
    kit.panel((0, -6, 7), (0, 14, 1), (1.0, 0.72, 0.52), 700, 9)


def greenery():
    bark = forge.stone("bark", (0.10, 0.075, 0.060), (0.30, 0.24, 0.18), scale=3.0, bump=0.4)
    autumn, olive = leafy("autumn", (0.70, 0.34, 0.055)), leafy("olive", (0.25, 0.24, 0.065))
    first, second = props.tree(bark, autumn, 4), props.tree(bark, olive, 9)
    spots = ((first, 10.4, 13.4, 0.3, 1.0), (second, 11.4, 20.5, 1.4, 0.95), (first, 12.6, 28, 2.6, 0.95), (second, 13.8, 36, 4.0, 1.0), (first, 15.2, 45, 5.0, 1.0))
    for items, x, y, turn, scale in spots:
        props.plant(items, (x, y, 0), turn, scale)
    for items, x, y, turn, scale in ((second, -9.6, 40, 0.8, 0.62), (first, -10.6, 49, 2.2, 0.62)):
        props.plant(items, (x, y, 0), turn, scale)
    for item in first + second:
        item.hide_render = True
    landmarks.far_trees(leafy("far_leaf", (0.36, 0.25, 0.075)))
    bloom, leaf = leafy("bloom", (0.80, 0.055, 0.060)), leafy("box", (0.09, 0.17, 0.045))
    for k, (x, y) in enumerate(((-7.9, 10.4), (-9.0, 13.2), (6.9, 10.2), (9.7, 11.0))):
        props.planter((x, y, 0), leaf, bloom, 40 + k)


def furniture():
    iron = kit.plain("lamp_iron", (0.022, 0.040, 0.040), 0.35, 0.6)
    glow = forge.glow("lamp_glow", (1.0, 0.68, 0.30), 7.0)
    for k, y in enumerate((10.0, 17.5, 26.0, 36.0, 47.0)):
        props.lamppost((quay.bank(quay.LEFT, y) - 0.95, y, 0), iron, glow, power=170 if k < 3 else 0)
    for k, y in enumerate((14.2, 22.5, 32.0, 43.0)):
        props.lamppost((quay.bank(quay.RIGHT, y) + 0.95, y, 0), iron, glow, power=170 if k < 3 else 0)
    props.advertising_column((8.35, 11.6, 0))
    return props.barge((4.9, 23.0, quay.WATER))


def build(size, samples):
    made = kit.scene(size, EYE, (0.36, 0.26, 0.50), 0.48, samples)
    made.render.use_persistent_data = True
    kit.backdrop(dusk.paint(), 848, 1500, -225)
    river = quay.water()
    quay.ground()
    quay.walls()
    quay.shore()
    quay.moorings()
    landmarks.bridge()
    landmarks.skyline()
    landmarks.tower()
    m = haussmann.palette()
    left = row(m, (-14.0, 11.5), LEAN_LEFT, 1, ((5, 0, (0.56, 0.030, 0.026)), (5, 1, None), (5, 2, (0.035, 0.12, 0.10)), (4, 3, None)), 20)
    right = row(m, (18.5, 14.0), LEAN_RIGHT, -1, ((5, 2, None), (5, 0, (0.50, 0.04, 0.03)), (5, 1, None), (4, 3, None)), 60)
    for items, _, _ in right:
        for item in items:
            item.visible_shadow = False
    props.terrace(left[0][1], left[0][2] - 0.5, (0.50, 0.035, 0.030))
    props.sign("CAFÉ", left[0][1], 9.4, 0.72)
    props.sign("BOULANGERIE", left[1][1], 6.2, 0.70)
    wave = props.tricolour(tuple(left[1][1](np.array([(3.7, 0.9, 5.2)]))[0]))
    greenery()
    boat = furniture()
    lights()
    kit.haze((0.92, 0.50, 0.44), 45, 1100, 0.46, -2.0, 700.0)

    def advance(turn):
        quay.ripple(river, turn)
        wave(turn)
        for item in boat:
            item.delta_location.z = 0.035 * math.sin(turn * kit.TAU)

    return made, advance
