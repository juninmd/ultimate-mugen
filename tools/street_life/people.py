import math

import bpy

from rig import act, bounds, bring, colour, paint, shape, source, stand

SKIN = {"brown": (150, 96, 66), "tan": (206, 148, 108), "dark": (104, 66, 48), "light": (232, 184, 148)}
HEAD = 0.7


class Person:
    def __init__(self, model, clip, looks, skin="tan", tall=1.74, head=HEAD, grounded=True):
        self.things = bring(source(f"**/Blends/{model}.blend"))
        self.clip = act(self.things, clip)
        self.body = next(t for t in self.things if t.type == "ARMATURE")
        self.head = head
        for material in bpy.data.materials:
            name = material.name.split(".")[0]
            if name in ("Skin", "Face"):
                paint(material, SKIN[skin] if name == "Skin" else (40, 26, 30))
            elif name in looks:
                paint(material, looks[name])
        self.at(0)
        self.root = stand(self.things, tall=tall)
        self.root.location.z -= min(self.lowest(i / 6) for i in range(6)) if grounded else 0
        self.at(0)

    def lowest(self, share):
        self.at(share)
        return bounds(self.things)[0][2]

    def at(self, share):
        first, last = self.clip.frame_range
        bpy.context.scene.frame_set(int(round(first + (last - first) * share)))
        self.body.pose.bones["Head"].scale = (self.head,) * 3
        bpy.context.view_layer.update()

    def freeze(self):
        bones = self.body.pose.bones
        held = {bone.name: bone.matrix_basis.copy() for bone in bones}
        self.body.animation_data.action = None
        for name, basis in held.items():
            bones[name].matrix_basis = basis
        bpy.context.view_layer.update()

    def bone(self, name):
        return self.body.matrix_world @ self.body.pose.bones[name].tail


def wheel(y, radius, material, hub, x=0.0, wide=0.06):
    shape("rod", (x, y, radius), (radius * 2, radius * 2, wide), material, (0, 90, 0))
    shape("rod", (x - 0.02, y, radius), (radius * 1.3, radius * 1.3, wide), hub, (0, 90, 0))


def awning(front, back, height, wide, colours, stripes=6):
    step = (back - front) / stripes
    for i in range(stripes):
        paint_ = colours[i % 2]
        y = front + step * (i + 0.5)
        shape("box", (0, y, height), (wide, step, 0.05), paint_)
        shape("box", (-wide / 2, y, height - 0.09), (0.03, step, 0.16), paint_)
        shape("ball", (-wide / 2, y, height - 0.17), (0.03, step, 0.1), paint_)


def popcorn_cart():
    red, cream, gold = colour((206, 44, 48)), colour((250, 236, 206)), colour((240, 186, 60))
    glass, corn, dark = colour((150, 196, 214)), colour((255, 240, 170)), colour((46, 40, 54))
    shape("box", (0, -0.62, 0.62), (0.6, 0.95, 0.42), red)
    shape("box", (-0.31, -0.62, 0.62), (0.02, 0.7, 0.22), cream)
    shape("box", (0, -0.62, 0.86), (0.66, 1.02, 0.05), gold)
    shape("box", (0.1, -0.62, 1.15), (0.4, 0.86, 0.52), glass)
    for i in range(26):
        y, z = -0.98 + (i * 0.37 % 0.74), 0.94 + (i * 0.23 % 0.26)
        shape("ball", (-0.16, y, z), (0.13, 0.13, 0.12), corn)
    for y in (-1.06, -0.18):
        shape("rod", (-0.24, y, 1.15), (0.035, 0.035, 0.6), gold)
    awning(-1.2, -0.04, 1.5, 0.74, (red, cream))
    shape("ball", (0, -0.62, 1.6), (0.2, 0.2, 0.2), gold)
    wheel(-0.86, 0.26, dark, gold, -0.33)
    wheel(-0.36, 0.26, dark, gold, -0.33)
    shape("rod", (-0.2, 0.0, 0.84), (0.04, 0.04, 0.36), dark, (90, 0, 0))


def noodle_cart():
    wood, dark, cloth = colour((150, 92, 58)), colour((58, 40, 48)), colour((44, 66, 140))
    paper, steam, pot = colour((255, 120, 70), 1.4), colour((236, 240, 248)), colour((120, 124, 140))
    shape("box", (0, -0.62, 0.62), (0.6, 1.0, 0.46), wood)
    for y in (-1.0, -0.62, -0.24):
        shape("box", (-0.31, y, 0.62), (0.02, 0.05, 0.46), dark)
    shape("box", (0, -0.62, 0.87), (0.7, 1.08, 0.05), dark)
    for y in (-0.88, -0.44):
        shape("rod", (-0.05, y, 0.98), (0.34, 0.34, 0.2), pot)
        shape("ball", (-0.05, y, 1.08), (0.3, 0.3, 0.12), steam)
    for y in (-1.1, -0.14):
        shape("rod", (-0.2, y, 1.2), (0.04, 0.04, 0.68), dark)
    awning(-1.26, 0.02, 1.58, 0.78, (cloth, colour((232, 226, 214))))
    for y in (-1.16, -0.08):
        shape("ball", (-0.4, y, 1.28), (0.2, 0.2, 0.26), paper)
    wheel(-0.86, 0.26, dark, wood, -0.33)
    wheel(-0.36, 0.26, dark, wood, -0.33)
    shape("rod", (-0.2, 0.0, 0.84), (0.04, 0.04, 0.36), dark, (90, 0, 0))


def sack(person, look):
    ball = shape("ball", (0, 0, 0), (0.46, 0.56, 0.6), look)
    knot = shape("ball", (0, 0, 0), (0.16, 0.16, 0.2), look)
    badge = shape("ball", (0, 0, 0), (0.05, 0.2, 0.2), colour((250, 206, 70)))
    neck = person.body.pose.bones["Neck"]

    def follow():
        at = person.body.matrix_world @ neck.head
        ball.location = at.x - 0.04, at.y + 0.36, at.z - 0.08
        knot.location = at.x - 0.04, at.y + 0.1, at.z + 0.14
        badge.location = at.x - 0.27, at.y + 0.36, at.z - 0.08

    return follow


def crate(at, size, wood, dark):
    shape("box", at, size, wood)
    for step in (-0.3, 0, 0.3):
        shape("box", (at[0] - size[0] / 2, at[1], at[2] + step * size[2]), (0.02, size[1], size[2] * 0.06), dark)


def keepsakes(person):
    body, bones = person.body.matrix_world, person.body.pose.bones
    head, chest, hand = (body @ bones[name].head for name in ("Head", "Neck", "Fist.R"))
    white, wool, plaid = colour((214, 208, 200)), colour((52, 122, 112)), colour((196, 84, 62))
    shape("ball", (head.x, head.y - 0.13, head.z + 0.03), (0.24, 0.17, 0.25), white)
    shape("ball", (head.x, head.y + 0.01, head.z + 0.33), (0.43, 0.45, 0.28), wool)
    shape("rod", (head.x, head.y, head.z + 0.29), (0.46, 0.48, 0.09), colour((36, 92, 88)))
    shape("ball", (chest.x, chest.y + 0.05, chest.z - 0.24), (0.66, 0.46, 0.74), plaid)
    shape("ball", (chest.x, chest.y + 0.1, chest.z - 0.46), (0.68, 0.46, 0.44), colour((156, 58, 56)))
    shape("rod", (hand.x - 0.03, hand.y - 0.1, hand.z + 0.05), (0.1, 0.1, 0.13), colour((236, 240, 244)))
    puff = shape("ball", (0, 0, 0), (0.05, 0.05, 0.09), colour((240, 240, 250)))

    def breathe(share):
        puff.location = hand.x - 0.03, hand.y - 0.1 + 0.02 * swing(share), hand.z + 0.16 + 0.12 * share

    return breathe


def swing(share):
    return math.sin(share * math.tau)
