import math

import bpy

from people import Person
from rig import act, bring, colour, paint, reset, shape, sheet, shoot, source, stage, stand

ARMS = ("Shoulder.L", "UpperArm.L", "LowerArm.L", "Fist.L", "Shoulder.R", "UpperArm.R", "LowerArm.R", "Fist.R")


def seated(looks, skin, lean):
    rider = Person("Casual_Bald", "Walk_Carry", looks, skin, tall=1.7, grounded=False)
    bones = rider.body.pose.bones
    reach = {name: bones[name].matrix_basis.copy() for name in ARMS}
    act(rider.things, "SitDown")
    bpy.context.scene.frame_set(23)
    pose = {bone.name: bone.matrix_basis.copy() for bone in bones}
    rider.body.animation_data.action = None
    for name, basis in {**pose, **reach}.items():
        bones[name].matrix_basis = basis
    bones["Torso"].rotation_mode = "XYZ"
    bones["Torso"].rotation_euler.x += math.radians(lean)
    bones["Head"].scale = (0.56,) * 3
    bpy.context.view_layer.update()
    return rider


def helmet(rider, look, visor):
    head = rider.body.matrix_world @ rider.body.pose.bones["Head"].head
    return [
        shape("ball", (head.x, head.y - 0.01, head.z + 0.17), (0.47, 0.54, 0.5), look),
        shape("ball", (head.x, head.y - 0.13, head.z + 0.2), (0.42, 0.36, 0.2), visor),
    ]


def delivery_box(rider, look, trim):
    neck = rider.body.matrix_world @ rider.body.pose.bones["Neck"].head
    at = (neck.x, neck.y + 0.42, neck.z - 0.12)
    return [
        shape("box", at, (0.46, 0.42, 0.46), look),
        shape("box", (at[0] - 0.235, at[1], at[2]), (0.01, 0.24, 0.24), trim),
    ]


def biker(paintwork, looks, skin, cap, wheelie, box=None):
    def draw():
        reset()
        bike = bring(source("bike/bike.blend"))
        for material in bpy.data.materials:
            shade = {"neta": paintwork, "tire": (40, 36, 48), "wiz": (206, 210, 224)}
            if material.name in shade:
                paint(material, shade[material.name])
        frame = stand(bike, long=1.95, turn=90)
        rider = seated(looks, skin, 14)
        rider.root.location = (rider.root.location.x, 0.34, rider.root.location.z + 0.18)
        bpy.context.view_layer.update()
        gear = helmet(rider, colour(cap), colour((30, 34, 52)))
        if box:
            gear += delivery_box(rider, colour(box), colour((250, 240, 220)))
        lamp = shape("ball", (0, -0.86, 0.62), (0.16, 0.12, 0.16), colour((255, 246, 200), 1.6))
        flames = [shape("cone", (-0.16, 1.02 + 0.1 * i, 0.34), (0.16 - 0.05 * i, 0.16 - 0.05 * i, 0.3), colour(c, 1.6), (-90, 0, 0)) for i, c in enumerate([(255, 120, 40), (255, 226, 120)])]
        pivot = bpy.data.objects.new("pivot", None)
        bpy.context.scene.collection.objects.link(pivot)
        pivot.location = (0, 0.62, 0.3)
        bpy.context.view_layer.update()
        for thing in [frame, rider.root, lamp, *flames, *gear]:
            world = thing.matrix_world.copy()
            thing.parent = pivot
            thing.matrix_world = pivot.matrix_world.inverted() @ world
            thing.matrix_parent_inverse.identity()
            thing.matrix_basis = pivot.matrix_world.inverted() @ world
        stage(300, 268 if wheelie else 214, middle=0.12)
        cells = []
        for step, burst in enumerate((0.2, 1.0, 0.5, 1.3)):
            pivot.rotation_euler.x = math.radians(-(wheelie + (step % 2) * 2.5) if wheelie else 0)
            pivot.location.z = 0.3 + (step % 2) * 0.012
            for flame in flames:
                flame.scale.z = 0.3 * burst
            cells.append(shoot())
        return sheet(cells, 36)

    return draw


def patrol():
    reset()
    car = bring(source("**/Police Sedan/Police Sedan.fbx"))
    stand(car, long=3.5)
    lights = {m.name: m for m in bpy.data.materials}
    paint(lights["body black"], (52, 56, 84))
    paint(lights["windows"], (120, 168, 200))
    paint(lights["headlights"], (255, 244, 190), 1.4)
    wheels = [t for t in car if "wheel" in t.name]
    stage(420, 220, pitch=8, margin=18)
    cells = []
    for step in range(4):
        red = step < 2
        paint(lights["flashers siren red"], (255, 60, 60) if red else (110, 24, 40), 2.4 if red else 0)
        paint(lights["flashers siren blue"], (44, 60, 130) if red else (90, 150, 255), 0 if red else 2.4)
        for wheel in wheels:
            wheel.rotation_euler.rotate_axis("X", math.radians(18))
        cells.append(shoot())
    return sheet(cells, 40)


DENIM = {"Shirt": (56, 52, 70), "Pants": (62, 84, 130), "Hair": (40, 30, 30), "Belt": (40, 36, 40)}
VEST = {"Shirt": (228, 226, 232), "Pants": (56, 54, 66), "Hair": (40, 30, 30), "Belt": (40, 36, 40)}
SCENES = {
    "biker": biker((214, 44, 52), DENIM, "brown", (240, 184, 50), 0, (214, 44, 52)),
    "wheelie": biker((60, 170, 96), VEST, "tan", (52, 54, 72), 26),
    "patrol": patrol,
}
