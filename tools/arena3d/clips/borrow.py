import json
import struct
import sys
from pathlib import Path

from gltf_math import load_glb, read_accessor, save_glb

FLOAT, SHORT = 5126, 5122
STILL = 1e-4


def body_accessors(doc):
    for mesh in doc['meshes']:
        for prim in mesh['primitives']:
            yield from ((prim['attributes'], key) for key in prim['attributes'])
            yield prim, 'indices'
    yield from ((skin, 'inverseBindMatrices') for skin in doc['skins'])


class Writer:
    def __init__(self, doc, binary):
        self.doc, self.out = {**doc, 'bufferViews': [], 'accessors': [], 'animations': []}, bytearray()
        self.source, self.binary, self.moved = doc, binary, {}

    def view(self, data, extra=()):
        self.out.extend(b'\0' * (-len(self.out) % 4))
        self.doc['bufferViews'].append({**dict(extra), 'buffer': 0, 'byteOffset': len(self.out), 'byteLength': len(data)})
        self.out.extend(data)
        return len(self.doc['bufferViews']) - 1

    def keep(self, index):
        if index not in self.moved:
            accessor = dict(self.source['accessors'][index])
            old = self.source['bufferViews'][accessor['bufferView']]
            start = old.get('byteOffset', 0)
            accessor['bufferView'] = self.view(self.binary[start:start + old['byteLength']], old)
            self.doc['accessors'].append(accessor)
            self.moved[index] = len(self.doc['accessors']) - 1
        return self.moved[index]

    def rows(self, rows, kind, name):
        short = kind == SHORT
        flat = [round(v * 32767) if short else v for row in rows for v in row]
        accessor = {'bufferView': self.view(struct.pack(f'<{len(flat)}{"h" if short else "f"}', *flat)), 'componentType': kind, 'count': len(rows), 'type': name}
        if short:
            accessor['normalized'] = True
        if name == 'SCALAR':
            accessor.update(min=list(min(rows)), max=list(max(rows)))
        self.doc['accessors'].append(accessor)
        return len(self.doc['accessors']) - 1


def still(rows):
    return all(abs(a - b) < STILL for row in rows for a, b in zip(row, rows[0]))


def borrow(writer, library, binary, wanted):
    nodes = {node['name']: i for i, node in enumerate(writer.doc['nodes']) if 'name' in node}
    for clip in library['animations']:
        if clip['name'] not in wanted:
            continue
        channels, samplers, times = [], [], {}
        for channel in clip['channels']:
            sampler, path = clip['samplers'][channel['sampler']], channel['target']['path']
            rows = read_accessor(library, binary, sampler['output'])
            clock = read_accessor(library, binary, sampler['input'])
            if still(rows):
                rows, clock = rows[:1], clock[:1]
            key = tuple(clock)
            if key not in times:
                times[key] = writer.rows(clock, FLOAT, 'SCALAR')
            spin = path == 'rotation'
            samplers.append({'input': times[key], 'output': writer.rows(rows, SHORT if spin else FLOAT, 'VEC4' if spin else 'VEC3')})
            channels.append({'sampler': len(samplers) - 1, 'target': {'node': nodes[library['nodes'][channel['target']['node']]['name']], 'path': path}})
        writer.doc['animations'].append({'name': clip['name'], 'channels': channels, 'samplers': samplers})


def clips_of(description):
    named = [*description['anims'].values(), description['fallback'], *description.get('states', [])]
    return {clip['clip'] for clip in named}


def main():
    body, library, description, target = map(Path, sys.argv[1:5])
    writer = Writer(*load_glb(body))
    for owner, key in body_accessors(writer.doc):
        owner[key] = writer.keep(owner[key])
    borrow(writer, *load_glb(library), clips_of(json.loads(description.read_text())))
    writer.doc['buffers'] = [{'byteLength': len(writer.out)}]
    save_glb(target, writer.doc, bytes(writer.out))
    print(target, target.stat().st_size // 1024, 'KB', len(writer.doc['animations']), 'clips')


if __name__ == '__main__':
    main()
