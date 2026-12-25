TUNABLE = ('projectile', 'blink')


def deep(base, own):
    if not (isinstance(base, dict) and isinstance(own, dict)):
        return own
    out = dict(base)
    for key, value in own.items():
        if value is None:
            out.pop(key, None)
        else:
            out[key] = deep(out.get(key), value)
    return out


def layer_move(base, own):
    out = dict(base)
    for key, value in own.items():
        if value is None:
            out.pop(key, None)
        else:
            out[key] = deep(out.get(key), value) if key in TUNABLE else value
    return out


def layer_moves(base, own):
    shared = {move['id']: move for move in base}
    out = [layer_move(shared.pop(move['id'], {}), move) for move in own]
    return out + list(shared.values())


def layer(base, kit):
    out = deep({**base, 'moves': None, 'anims': None}, {**kit, 'moves': None, 'anims': None})
    out['anims'] = {**base['anims'], **kit['anims']}
    out['moves'] = layer_moves(base['moves'], kit['moves'])
    return out


def with_element(value, element):
    if isinstance(value, dict):
        return {k: element if k == 'element' and v == 'own' else with_element(v, element) for k, v in value.items()}
    if isinstance(value, list):
        return [with_element(v, element) for v in value]
    return value


def scaled(box, height):
    return [round(edge * height / 100) for edge in box]


def with_hurt(frame, boxes, height):
    pose, ticks = frame.rsplit('*', 1) if isinstance(frame, str) else (frame.get('pose'), frame['ticks'])
    if pose not in boxes:
        return frame
    full = {'pose': pose, 'ticks': int(ticks)} if isinstance(frame, str) else frame
    return {**full, 'hurt': [scaled(boxes[pose], height)]}
