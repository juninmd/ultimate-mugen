import animals
import people
import rides
import treats
from people import Person
from rig import bounds, colour, reset, sheet, shoot, stage


def walk(frames):
    return [i / frames for i in range(frames)]


def vendor(cart, model, looks, skin):
    def draw():
        reset()
        person = Person(model, "Walk_Carry", looks, skin, tall=1.7)
        person.root.location.y += 0.42
        cart()
        stage(260, 212, middle=-0.32)
        cells = []
        for share in walk(6):
            person.at(share)
            cells.append(shoot())
        return sheet(cells, 40)

    return draw


def thief():
    reset()
    looks = {"Main": (44, 44, 58), "Grey": (236, 232, 224), "Details": (96, 100, 122)}
    person = Person("Ninja_Male", "Run", looks, "tan", tall=1.6)
    follow = people.sack(person, colour((168, 128, 84)))
    stage(190, 214, middle=0.12)
    cells = []
    for share in walk(6):
        person.at(share)
        follow()
        cells.append(shoot())
    return sheet(cells, 28)


def neighbour():
    reset()
    looks = {"Shirt": (92, 104, 132), "Pants": (70, 66, 84), "Hair": (196, 190, 184), "Belt": (60, 50, 50)}
    person = Person("Casual_Bald", "SitDown", looks, "brown", tall=1.7, grounded=False)
    person.at(1)
    low, _ = bounds(person.things)
    person.root.location.z -= low[2]
    person.root.location.y += 0.5
    person.at(1)
    person.freeze()
    breathe = people.keepsakes(person)
    seat = person.bone("Hips")
    people.crate((0, seat.y + 0.05, 0.19), (0.5, 0.5, 0.38), colour((168, 116, 70)), colour((104, 66, 48)))
    clip = animals.Animal("Dog", "Idle", (120, 96, 88), long=0.95)
    clip.root.location.y -= 0.62
    clip.root.location.x -= 0.05
    stage(216, 176, yaw=-52, scale=0.8)
    cells = []
    for share in walk(4):
        clip.at(share)
        breathe(share)
        cells.append(shoot())
    return sheet(cells, 56)


POPCORN = {"Clothes": (244, 240, 230), "DarkClothes": (206, 44, 48), "Shirt": (250, 246, 238), "Pants": (66, 80, 120), "Band": (206, 44, 48), "Hair": (52, 34, 32)}
NOODLE = {"Vest": (44, 66, 140), "Shirt": (240, 234, 224), "Pants": (72, 60, 66), "Hat": (226, 200, 140)}

SCENES = {
    **animals.SCENES,
    **rides.SCENES,
    **treats.SCENES,
    "popcorn_cart": vendor(people.popcorn_cart, "Chef_Male", POPCORN, "brown"),
    "noodle_cart": vendor(people.noodle_cart, "Worker_Male", NOODLE, "light"),
    "thief": thief,
    "neighbour": neighbour,
}
