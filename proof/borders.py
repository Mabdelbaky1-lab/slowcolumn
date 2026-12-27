"""Every number that depends on a price is a pair: least and most. The two must never be the wrong way round, and "about" has to lie between them, as long as the
computer of the measurement is one of the computers that people may have (not with the invented slow computers of some proofs: `about=False`)."""


def crossed(x, at='$', about=False):
    """The place of the first pair whose lower border is above the upper one, or None"""
    if isinstance(x, dict):
        if {'least', 'most'} <= set(x) <= {'least', 'about', 'most'}:
            row = [v for v in (x['least'], x.get('about') if about else None, x['most']) if v is not None]
            # The numbers have four digits.
            return next(('%s: %r above %r' % (at, a, b) for a, b in zip(row, row[1:]) if a > b * 1.001 + 1e-9), None)
        x = x.items()
    elif isinstance(x, list):
        x = enumerate(x)
    else:
        return None
    for k, v in x:
        e = crossed(v, '%s.%s' % (at, k), about)
        if e:
            return e
