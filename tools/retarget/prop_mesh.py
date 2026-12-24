GRIP = (0.03, 0.095, 0.0)
BOXES = [
    ((0.014, 0.018), (-0.14, 0.10), (0.16, 0.16, 0.18)),
    ((0.030, 0.045), (0.10, 0.125), (0.55, 0.50, 0.38)),
    ((0.006, 0.022), (0.125, 1.02), (0.78, 0.81, 0.86)),
]
FACES = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]


def box(half, span):
    corners = [(x, y, z) for x in (-half[0], half[0]) for y in (-half[1], half[1]) for z in span]
    return [tuple(c[k] + GRIP[k] for k in range(3)) for c in corners]


def attach_sword(writer, joint):
    doc = writer.doc
    primitives = []
    for half, span, color in BOXES:
        points = box(half, span)
        rows = [points[i] for a, b, c, d in FACES for i in (a, b, c, a, c, d)]
        doc['materials'].append({'pbrMetallicRoughness': {'baseColorFactor': [*color, 1.0]}})
        primitives.append({'attributes': {'POSITION': writer.accessor(rows, 'VEC3')}, 'material': len(doc['materials']) - 1})
    doc['meshes'].append({'name': 'TestSword', 'primitives': primitives})
    doc['nodes'].append({'name': 'TestSword', 'mesh': len(doc['meshes']) - 1})
    doc['nodes'][joint].setdefault('children', []).append(len(doc['nodes']) - 1)
