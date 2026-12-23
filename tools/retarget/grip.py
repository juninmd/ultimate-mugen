import json
import math
import sys
from pathlib import Path

from gltf_math import Skeleton, load_glb, qmul, qnorm, qrot, read_accessor, save_glb
from blade_solve import blade_axis

STEPS = 111


def axis_angle(axis, degrees):
    h = math.radians(degrees) / 2
    return qnorm((axis[0] * math.sin(h), axis[1] * math.sin(h), axis[2] * math.sin(h), math.cos(h)))


def add(a, b):
    return tuple(a[k] + b[k] for k in range(3))


def sub(a, b):
    return tuple(a[k] - b[k] for k in range(3))


def line_distance(p, origin, axis):
    d = sub(p, origin)
    along = sum(d[k] * axis[k] for k in range(3))
    return math.sqrt(max(sum(v * v for v in d) - along * along, 0.0))


def handle(doc, binary, sword):
    axis = blade_axis(doc, binary, sword)
    skin = doc['skins'][0]
    slot = skin['joints'].index(sword)
    ibm = read_accessor(doc, binary, skin['inverseBindMatrices'])[slot]
    radii = []
    for mesh in doc['meshes']:
        for prim in mesh['primitives']:
            attrs = prim['attributes']
            if 'JOINTS_0' not in attrs:
                continue
            rows = zip(*(read_accessor(doc, binary, attrs[k]) for k in ('POSITION', 'JOINTS_0', 'WEIGHTS_0')))
            for p, j, w in rows:
                if j[max(range(4), key=lambda k: w[k])] != slot:
                    continue
                local = tuple(ibm[r] * p[0] + ibm[4 + r] * p[1] + ibm[8 + r] * p[2] + ibm[12 + r] for r in range(3))
                along = sum(local[k] * axis[k] for k in range(3))
                if along < 0:
                    radii.append(line_distance(local, (0, 0, 0), axis))
    radii.sort()
    return axis, radii[len(radii) // 2] if radii else 0.0


def chain_points(offsets, axis, degrees):
    turn = axis_angle(axis, degrees)
    rot, pos, out = (0.0, 0.0, 0.0, 1.0), offsets[0], []
    for step in offsets[1:]:
        rot = qnorm(qmul(rot, turn))
        pos = add(pos, qrot(rot, step))
        out.append(pos)
    return out


def curl(offsets, center, axis, radius):
    best = (float('inf'), 0.0)
    for sign in (1, -1):
        for n in range(STEPS):
            degrees = sign * n
            points = chain_points(offsets, axis, degrees)
            cost = sum((line_distance(p, center, axis) - radius) ** 2 for p in points)
            best = min(best, (cost, degrees))
    return best[1]


def offsets(skeleton, chain):
    return [skeleton.rest[i][0] for i in chain]


def solve(doc, binary, grip):
    by_name = {n.get('name'): i for i, n in enumerate(doc['nodes'])}
    skeleton = Skeleton(doc)
    sword = by_name[grip['handle']]
    axis, radius = handle(doc, binary, sword)
    center = skeleton.rest[sword][0]
    rotations = {}
    for right, left in zip(grip['right'], grip['left']):
        degrees = curl(offsets(skeleton, right), center, axis, radius + grip['pad'])
        held = axis_angle(axis, degrees)
        relaxed = axis_angle((-axis[0], axis[1], axis[2]), -degrees * grip['relax'])
        for joint in right[:-1]:
            rotations[joint] = held
        for joint in left[:-1]:
            rotations[joint] = relaxed
    return rotations


def apply(doc, rotations):
    for node, q in rotations.items():
        doc['nodes'][node].pop('matrix', None)
        doc['nodes'][node]['rotation'] = [round(v, 6) for v in q]


def main():
    src, dst, rig_name = sys.argv[1:4]
    rigs = json.loads((Path(__file__).parent / 'rigs.json').read_text())
    grip = rigs[rig_name].get('grip')
    doc, binary = load_glb(src)
    if grip:
        apply(doc, solve(doc, binary, grip))
    save_glb(dst, doc, binary)
    print(f'{dst}: grip {"on" if grip else "not set"} for {rig_name}')


if __name__ == '__main__':
    main()
