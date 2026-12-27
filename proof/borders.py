"""Every number that depends on a price is a pair: least and most. The two must never be the wrong way round."""


def crossed(x, at='$'):
    """The place of the first pair whose lower border is above the upper one, or None"""
    if isinstance(x, dict):
        if set(x) == {'least', 'most'}:
            if x['most'] is not None and x['least'] > x['most'] * (1 + 1e-6) + 1e-9:
                return '%s: %r above %r' % (at, x['least'], x['most'])
            return None
        x = x.items()
    elif isinstance(x, list):
        x = enumerate(x)
    else:
        return None
    for k, v in x:
        e = crossed(v, '%s.%s' % (at, k))
        if e:
            return e
