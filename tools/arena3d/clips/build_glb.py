import json, struct, sys
import numpy as np

CT = {5120: 'i1', 5121: 'u1', 5122: 'i2', 5123: 'u2', 5125: 'u4', 5126: 'f4'}
NC = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}
UAL2 = ['Sword_Block', 'Sword_Dash_RM', 'Sword_Regular_A', 'Sword_Regular_A_Rec', 'Sword_Regular_B', 'Sword_Regular_B_Rec',
        'Sword_Regular_C', 'Sword_Regular_Combo', 'Hit_Knockback', 'LayToIdle', 'NinjaJump_Start', 'NinjaJump_Idle_Loop',
        'NinjaJump_Land', 'Slide_Start', 'Slide_Loop', 'Slide_Exit', 'Melee_Hook', 'Idle_Shield_Break', 'Idle_FoldArms_Loop', 'OverhandThrow']
UAL1 = ['Idle_Loop', 'Sword_Idle', 'Jog_Fwd_Loop', 'Sprint_Loop', 'Walk_Loop', 'Roll', 'Sword_Attack', 'Hit_Chest', 'Hit_Head',
        'Death01', 'Spell_Simple_Shoot', 'Jump_Loop']
FPS = 30


def load(path):
    b = open(path, 'rb').read()
    n = struct.unpack('<I', b[12:16])[0]
    return json.loads(b[20:20 + n]), b[28 + n:]


def read(doc, blob, i):
    a = doc['accessors'][i]
    v = doc['bufferViews'][a['bufferView']]
    dt = np.dtype('<' + CT[a['componentType']])
    nc = NC[a['type']]
    off = v.get('byteOffset', 0) + a.get('byteOffset', 0)
    stride = v.get('byteStride', dt.itemsize * nc)
    if stride == dt.itemsize * nc:
        return np.frombuffer(blob, dt, a['count'] * nc, off).reshape(-1, nc).copy()
    rows = [np.frombuffer(blob, dt, nc, off + k * stride) for k in range(a['count'])]
    return np.array(rows)


class Out:
    def __init__(self):
        self.blob = bytearray()
        self.views, self.acc, self.seen = [], [], {}

    def add(self, arr, kind, norm=False, bounds=False, target=None):
        raw = arr.tobytes()
        key = (raw, kind, arr.dtype.str, norm)
        if key in self.seen:
            return self.seen[key]
        while len(self.blob) % 4:
            self.blob.append(0)
        view = {'buffer': 0, 'byteOffset': len(self.blob), 'byteLength': len(raw)}
        if target:
            view['target'] = target
        self.blob += raw
        self.views.append(view)
        code = {v: k for k, v in CT.items()}[arr.dtype.str.replace('<', '').replace('|', '')]
        a = {'bufferView': len(self.views) - 1, 'componentType': code, 'count': len(arr), 'type': kind}
        if norm:
            a['normalized'] = True
        if bounds:
            a['min'], a['max'] = arr.reshape(len(arr), -1).min(0).tolist(), arr.reshape(len(arr), -1).max(0).tolist()
        self.acc.append(a)
        self.seen[key] = len(self.acc) - 1
        return self.seen[key]


def sample(times, vals, ts, rot):
    idx = np.clip(np.searchsorted(times, ts, 'right') - 1, 0, max(len(times) - 2, 0))
    if len(times) == 1:
        return np.repeat(vals[:1], len(ts), 0)
    t0, t1 = times[idx], times[idx + 1]
    k = np.clip((ts - t0) / np.maximum(t1 - t0, 1e-9), 0, 1)[:, None]
    a, b = vals[idx], vals[idx + 1]
    if rot:
        b = np.where((a * b).sum(1, keepdims=True) < 0, -b, b)
    r = a + (b - a) * k
    return r / np.linalg.norm(r, axis=1, keepdims=True) if rot else r


def bone_map(src, dst):
    s = {n['name']: i for i, n in enumerate(src['nodes'])}
    fingers = {'f_index': 'index', 'f_middle': 'middle', 'f_ring': 'ring', 'f_pinky': 'pinky', 'thumb': 'thumb'}
    m = {'DEF-hips': 'pelvis', 'root': 'root', 'DEF-neck': 'neck_01', 'DEF-head': 'Head', 'DEF-spine.001': 'spine_01',
         'DEF-spine.002': 'spine_02', 'DEF-spine.003': 'spine_03'}
    for S, d in (('L', 'l'), ('R', 'r')):
        m |= {f'DEF-shoulder.{S}': f'clavicle_{d}', f'DEF-upper_arm.{S}': f'upperarm_{d}', f'DEF-forearm.{S}': f'lowerarm_{d}',
              f'DEF-hand.{S}': f'hand_{d}', f'DEF-thigh.{S}': f'thigh_{d}', f'DEF-shin.{S}': f'calf_{d}',
              f'DEF-foot.{S}': f'foot_{d}', f'DEF-toe.{S}': f'ball_{d}'}
        for f, g in fingers.items():
            for k in '123':
                m[f'DEF-{f}.0{k}.{S}'] = f'{g}_0{k}_{d}'
    names = {n['name'] for n in dst['nodes']}
    for a, b in m.items():
        assert a in s and b in names, (a, b)
        ra, rb = src['nodes'][s[a]].get('rotation'), next(n for n in dst['nodes'] if n['name'] == b).get('rotation')
        if ra and rb and abs(np.dot(ra, rb)) < 0.9995:
            print('rest differs', a, b, abs(np.dot(ra, rb)))
    return m


def convert(doc, blob, out, names, rename, index, motion):
    anims = []
    by = {a['name']: a for a in doc['animations']}
    for name in names:
        a = by[name]
        dur = max(doc['accessors'][s['input']]['max'][0] for s in a['samplers'])
        ts = np.linspace(0, dur, max(2, round(dur * FPS) + 1)).astype('f4')
        chans, samps = [], []
        for c in a['channels']:
            node = doc['nodes'][c['target']['node']]
            nm, path = rename(node['name']), c['target']['path']
            if nm not in index or 'leaf' in nm:
                continue
            s = a['samplers'][c['sampler']]
            v = sample(read(doc, blob, s['input'])[:, 0], read(doc, blob, s['output']).astype('f8'), ts, path == 'rotation')
            if nm == 'root' and path == 'translation':
                motion[name] = [round(float(x), 3) for x in v[:, 2]]
                continue
            if path == 'scale' or nm == 'root' or (path == 'translation' and nm != 'pelvis'):
                continue
            t = ts
            if np.ptp(v, axis=0).max() < 1e-4:
                v, t = v[:1], ts[:1]
            arr = np.round(np.clip(v, -1, 1) * 32767).astype('<i2') if path == 'rotation' else v.astype('<f4')
            samps.append({'input': out.add(t.astype('<f4').reshape(-1, 1), 'SCALAR', bounds=True),
                          'output': out.add(arr, 'VEC4' if path == 'rotation' else 'VEC3', norm=path == 'rotation')})
            chans.append({'sampler': len(samps) - 1, 'target': {'node': index[nm], 'path': path}})
        anims.append({'name': name, 'channels': chans, 'samplers': samps})
    return anims


def pack_mesh(doc, blob, out):
    for m in doc['meshes']:
        for p in m['primitives']:
            at = {}
            for k, i in p['attributes'].items():
                if k not in ('POSITION', 'NORMAL', 'JOINTS_0', 'WEIGHTS_0'):
                    continue
                v = read(doc, blob, i)
                if k == 'JOINTS_0':
                    at[k] = out.add(v.astype('u1'), 'VEC4', target=34962)
                elif k == 'WEIGHTS_0':
                    f = v.astype('f8') / (np.iinfo(v.dtype).max if v.dtype.kind == 'u' else 1)
                    w = np.floor(f / f.sum(1, keepdims=True) * 255).astype(int)
                    w[np.arange(len(w)), w.argmax(1)] += 255 - w.sum(1)
                    at[k] = out.add(w.astype('u1'), 'VEC4', norm=True, target=34962)
                else:
                    at[k] = out.add(v.astype('<f4'), 'VEC3', bounds=k == 'POSITION', target=34962)
            p['attributes'] = at
            idx = read(doc, blob, p['indices'])
            p['indices'] = out.add(idx.astype('<u2') if idx.max() < 65535 else idx.astype('<u4'), 'SCALAR', target=34963)
    for s in doc['skins']:
        s['inverseBindMatrices'] = out.add(read(doc, blob, s['inverseBindMatrices']).astype('<f4'), 'MAT4')


def save(path, doc, out):
    while len(out.blob) % 4:
        out.blob.append(0)
    doc['accessors'], doc['bufferViews'], doc['buffers'] = out.acc, out.views, [{'byteLength': len(out.blob)}]
    js = json.dumps(doc, separators=(',', ':')).encode()
    js += b' ' * (-len(js) % 4)
    with open(path, 'wb') as f:
        f.write(struct.pack('<III', 0x46546C67, 2, 28 + len(js) + len(out.blob)))
        f.write(struct.pack('<II', len(js), 0x4E4F534A) + js + struct.pack('<II', len(out.blob), 0x004E4942) + bytes(out.blob))
    print(path, 28 + len(js) + len(out.blob))


src, dst = sys.argv[1], sys.argv[2]
d2, b2 = load(f'{src}/a2.glb')
d1, b1 = load(f'{src}/a1.glb')
names = bone_map(d1, d2)
index = {n['name']: i for i, n in enumerate(d2['nodes'])}
out, motion = Out(), {}
anims = convert(d2, b2, out, UAL2, lambda n: n, index, motion) + convert(d1, b1, out, UAL1, lambda n: names.get(n, n), index, motion)
pack_mesh(d2, b2, out)
d2['animations'] = anims
save(f'{dst}/fighter-a.glb', d2, out)
df, bf = load(f'{src}/f.glb')
of = Out()
pack_mesh(df, bf, of)
df.pop('animations', None)
save(f'{dst}/fighter-b.glb', df, of)
json.dump({k: v for k, v in motion.items() if max(map(abs, v)) > 0.05}, open(f'{dst}/root-motion.json', 'w'))
print({k: v[-1] for k, v in motion.items() if max(map(abs, v)) > 0.05})
