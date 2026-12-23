import math

LAG = {'chest': 2, 'head': 4, 'armR': 1, 'wristR': 1, 'armL': 3, 'wristL': 3}
OMEGA = {'torso': 6.0, 'chest': 4.5, 'head': 3.5, 'armR': 9.0, 'wristR': 9.0, 'armL': 4.5, 'wristL': 4.5}
ZETA = 0.5
BREATH = {'chest': 1.4, 'head': -0.8, 'armL': 1.0}


def cyclic(keys):
    return len(keys) > 2 and keys[0]['pose'] == keys[-1]['pose']


def flat(value):
    if isinstance(value, list):
        return [x for v in value for x in flat(v)]
    return [float(value)]


def unflat(shape, values):
    if isinstance(shape, list):
        out = []
        for v in shape:
            part, values = unflat(v, values)
            out.append(part)
        return out, values
    return values[0], values[1:]


def lagged(sample, keys, poses, duration, fps, loop, f):
    def at(t):
        return sample(keys, poses, t % duration if loop and duration > 0 else min(max(t, 0.0), duration))
    spec = at(f / fps)
    for key, lag in LAG.items():
        spec[key] = at((f - lag) / fps)[key]
    if loop and duration > 0:
        phase = math.sin(2 * math.pi * (f / fps) / duration)
        spec['chest'] = [spec['chest'][0], spec['chest'][1] + BREATH['chest'] * phase, spec['chest'][2]]
        spec['head'] = [spec['head'][0], spec['head'][1] + BREATH['head'] * phase, spec['head'][2]]
        (ua, fa) = spec['armL']
        spec['armL'] = [[ua[0], ua[1] + BREATH['armL'] * phase], fa]
    return spec


def follow(specs, fps, loop):
    if not specs:
        return specs
    dt = 1.0 / fps
    runs = 2 if loop else 1
    state = {k: (flat(specs[0][k]), [0.0] * len(flat(specs[0][k]))) for k in OMEGA}
    out = []
    for r in range(runs):
        for spec in specs:
            spec = dict(spec)
            for key, hz in OMEGA.items():
                w = 2 * math.pi * hz
                x, v = state[key]
                target = flat(spec[key])
                v = [vi + (w * w * (ti - xi) - 2 * ZETA * w * vi) * dt for xi, vi, ti in zip(x, v, target)]
                x = [xi + vi * dt for xi, vi in zip(x, v)]
                state[key] = (x, v)
                spec[key], _ = unflat(spec[key], x)
            if r == runs - 1:
                out.append(spec)
    return out


def animate(sample, keys, poses, duration, fps, count):
    loop = cyclic(keys)
    frames = [lagged(sample, keys, poses, duration, fps, loop, f) for f in range(count)]
    if loop:
        frames = frames[:-1]
        settled = follow(frames, fps, True)
        return settled + [settled[0]]
    return follow(frames, fps, False)
