import json
import sys
from pathlib import Path

from layer import layer, with_element, with_hurt

TICK = 60.0
ACTIVE = 4


def span(a, b):
    return max(1, round((b - a) * TICK))


def frame(pose, ticks, box=None):
    if box is None:
        return f'{pose}*{ticks}'
    return {'pose': pose, 'ticks': ticks, 'hit': {'part': 'handF', 'box': box}}


def strike_frames(s):
    ready, swing = s['pose']
    box = s.get('box')
    out, cuts = [], [s['start']]

    def add(pose, until, hit=None):
        out.append(frame(pose, span(cuts[-1], until), hit))
        cuts.append(cuts[-1] + span(cuts[-1], until) / TICK)

    add(ready, s['strike'] - 1 / TICK)
    add(swing, cuts[-1] + ACTIVE / TICK, box)
    if 'second' in s:
        add(ready, s['second'] - 1 / TICK)
        add(swing, cuts[-1] + ACTIVE / TICK, box)
    add(swing, cuts[-1] + (s['end'] - cuts[-1]) * 0.45)
    add(ready, s['end'])
    if s.get('air'):
        out.append('jumpTop*-1')
    return out, cuts


def travel(curve, seconds, t):
    if not curve:
        return 0.0
    at = min(max(t / seconds, 0.0), 1.0) * (len(curve) - 1)
    low = int(at)
    high = min(low + 1, len(curve) - 1)
    return curve[low] + (curve[high] - curve[low]) * (at - low)


def velocities(s, cuts, motion, metre, pace):
    clip, reach = motion[s['clip']], s.get('reach', 1.0)
    rows = []
    for i, (a, b) in enumerate(zip(cuts, cuts[1:]), 1):
        gone = travel(clip['advance'], clip['seconds'], b) - travel(clip['advance'], clip['seconds'], a)
        ticks = max(1, round((b - a) * TICK / pace))
        rows.append({'at': i, 'vel': [round(gone * metre * reach / ticks, 2), 0]})
    return rows


def lands(anim):
    return any(isinstance(f, dict) and 'hit' in f for f in anim['frames'])


def build(kit, base, timing, motion):
    kit = with_element(layer(base, kit), kit['element'])
    hurt = kit.pop('hurt')
    anims, clips = kit['anims'], {}
    for name, (clip, speed) in timing['loops'].items():
        clips[name] = {'clip': clip, 'loop': True, 'speed': speed}
    steps, pace = {}, kit.get('speed', 1.0)
    for name, (clip, speed, start) in timing['once'].items():
        speed = round(speed * pace, 3) if name in anims and lands(anims[name]) else speed
        clips[name] = {'clip': clip, 'loop': False, 'speed': speed, 'start': start}
    for name, s in timing['strikes'].items():
        frames, cuts = strike_frames(s)
        anims[name] = {'frames': frames}
        clips[name] = {'clip': s['clip'], 'loop': False, 'speed': pace, 'start': s['start']}
        if not s.get('still'):
            steps[name] = velocities(s, cuts, motion, timing['metre'], pace)
    for move in kit['moves']:
        walk = move.pop('walk', None)
        if walk:
            move['moves'] = steps[walk]
    for anim in anims.values():
        anim['frames'] = [with_hurt(f, hurt, kit['stats']['height']) for f in anim['frames']]
    chains = [[f'Mantle{side}{i}' for i in range(1, 5)] for side in ('BackL', 'BackC', 'BackR', 'FrontL', 'FrontR')]
    height = kit.pop('height', timing['height'])
    model = {
        'height': height, 'awakenedHeight': kit.pop('awakenedHeight', timing['awakenedHeight']),
        'fallback': {'clip': 'Idle', 'loop': True}, 'anims': clips,
        'springs': {**timing['springs'], 'chains': chains},
    }
    if 'blade' in kit:
        model['blade'] = kit.pop('blade')
    if 'look' in kit:
        model['look'] = kit.pop('look')
        model.pop('springs')
    return kit, model


def main():
    source, motion, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    model_dir = Path(sys.argv[4]) if len(sys.argv) > 4 else out
    here = Path(__file__).parent
    read = lambda path: json.loads(path.read_text())
    kit, model = build(read(source), read(here / 'base.json'), read(here / 'timing.json'), read(motion))
    (out / f"{kit['id']}.json").write_text(json.dumps(kit, ensure_ascii=False, indent=2) + '\n')
    (model_dir / 'model.json').write_text(json.dumps(model) + '\n')


if __name__ == '__main__':
    main()
