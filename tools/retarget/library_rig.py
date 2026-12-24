import json
import sys
from pathlib import Path

from clips import ClipSource, sample
from gltf_math import compact, load_glb, qinv, qmul, qnorm, qrot, save_glb
from prop_mesh import attach_sword
from retarget import Writer

STILL = 1e-4
REST_TOLERANCE = 1e-3
FINGERS = {'index': 'f_index', 'middle': 'f_middle', 'ring': 'f_ring', 'pinky': 'f_pinky', 'thumb': 'thumb'}


def finger_names():
    pairs = {}
    for side, suffix in (('l', 'L'), ('r', 'R')):
        for ual2, ual1 in FINGERS.items():
            for bone in (1, 2, 3):
                pairs[f'DEF-{ual1}.0{bone}.{suffix}'] = f'{ual2}_0{bone}_{side}'
    return pairs


def bone_map(rigs, family, base):
    if family == base:
        return None
    names = {rigs[family][k]: rigs[base][k] for k in rigs[family]}
    return {**names, **finger_names(), 'root': 'root'}


def matched_nodes(source, target, names):
    if names is None:
        names = {name: name for name in source.by_name}
    return {source.by_name[a]: target.by_name[b] for a, b in names.items() if a in source.by_name and b in target.by_name}


def rest_gap(source, target, nodes):
    a, b = source.skeleton.world(source.skeleton.rest), target.skeleton.world(target.skeleton.rest)
    return max(max(abs(x - y) for x, y in zip(a[i][0], b[j][0])) for i, j in nodes.items())


def moves(rows, rest):
    return any(abs(x - y) > STILL for row in rows for x, y in zip(row, rest))


def frame_change(source, target, pairs):
    a, b = source.skeleton, target.skeleton
    wa, wb = a.world(a.rest), b.world(b.rest)
    change = {}
    for i, j in pairs.items():
        pa, pb = a.parent[i], b.parent[j]
        left = qmul(qinv(wb[pb][1]), wa[pa][1]) if pa is not None and pb is not None else (0, 0, 0, 1)
        change[i] = (left, qmul(qinv(wa[i][1]), wb[j][1]))
    return change


def copy_clip(writer, name, source, target, pairs, clip):
    tracks, duration = source.tracks(clip)
    times = max((v[0] for (_, path), v in tracks.items() if path == 'rotation'), key=len)
    root = source.by_name['root']
    pelvis = next(i for i, j in pairs.items() if j == target.by_name['pelvis'])
    change = frame_change(source, target, pairs)
    rotations, advance, hips = {}, [], []
    for (node, path), (keys, values, interpolation) in tracks.items():
        if node not in pairs:
            continue
        rows = [sample(keys, values, t, path == 'rotation', interpolation == 'STEP') for t in times]
        if path == 'rotation' and node != root:
            left, right = change[node]
            fixed = [qnorm(qmul(qmul(left, r), right)) for r in rows]
            if moves(fixed, target.skeleton.rest[pairs[node]][1]):
                rotations[pairs[node]] = fixed
        elif path == 'translation' and node == root:
            origin = source.skeleton.parent[root]
            turn = source.skeleton.world(source.skeleton.rest)[origin][1] if origin is not None else (0, 0, 0, 1)
            advance = [qrot(turn, r)[2] for r in rows]
        elif path == 'translation' and node == pelvis:
            hips = rows
    hips = hips or [target.skeleton.rest[target.by_name['pelvis']][0]] * len(times)
    writer.clip(name, times, rotations, target.by_name['pelvis'], hips)
    travel = [round(v - advance[0], 3) for v in advance]
    return {'seconds': round(duration, 3), 'advance': travel if any(travel) else []}


def build(packs, config, rigs, armed):
    sources = {k: ClipSource(str(packs / v)) for k, v in config['sources'].items()}
    base = config['base']
    target = sources[base]
    doc, binary = load_glb(str(packs / config['sources'][base]))
    writer = Writer(doc, binary)
    report = {}
    for name, family, clip in config['clips']:
        source = sources[family]
        pairs = matched_nodes(source, target, bone_map(rigs, family, base))
        gap = rest_gap(source, target, pairs)
        if gap > REST_TOLERANCE:
            raise SystemExit(f'{family} and {base} do not share a skeleton: {gap:.4f} m apart')
        report[name] = copy_clip(writer, name, source, target, pairs, clip)
    if armed:
        attach_sword(writer, target.by_name[rigs[base][config['prop_joint']]])
    return compact(*writer.finish()), report


def main():
    packs, out = Path(sys.argv[1]), sys.argv[2]
    here = Path(__file__).parent
    config = json.loads((here / 'library.json').read_text())
    config['sources'] = json.loads((here / 'clips.json').read_text())['sources']
    rigs = json.loads((here / 'rigs.json').read_text())['sources']
    (doc, binary), report = build(packs, config, rigs, '--bare' not in sys.argv)
    save_glb(out, doc, binary)
    Path(out).with_suffix('.motion.json').write_text(json.dumps(report, indent=1))
    print(f'{out}: {len(report)} clips, {len(binary) // 1024} KB')


if __name__ == '__main__':
    main()
