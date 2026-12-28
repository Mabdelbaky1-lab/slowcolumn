"""Is "what to write instead" really the same? Random workbooks with nasty values: the engine is asked for a better formula, and both formulas are calculated
here with a small model of the written rules of each function. The model is not the real program; the proof workbooks of the project ask that one.

    python3 -I better.py ENGINE FOLDER [workbooks] [first seed]"""
import json, math, os, random, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from xlsx import Book, F, Sheet

ERR = ('#N/A', '#DIV/0!', '#VALUE!')
isnum = lambda v: isinstance(v, (int, float)) and not isinstance(v, bool)
iserr = lambda v: isinstance(v, str) and v in ERR
NUMBER = re.compile(r'\s*[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?\s*%?\s*')


# What nobody has seen yet is asked in every possible way: a better formula has to give the same result in each of these worlds.
#   region   'gulf': the region format reads amounts in riyals, Arabic digits and signs, and Arabic marks of time as numbers
#   equal    '=' takes two spellings of an Arabic word (hamza, shadda) for the same word
#   search   a condition does
WORLDS = [dict(region='us', equal=False, search=False), dict(region='gulf', equal=False, search=False), dict(region='gulf', equal=True, search=False), dict(region='gulf', equal=False, search=True)]
WORLD = dict(WORLDS[0])
ARABIC = str.maketrans('٠١٢٣٤٥٦٧٨٩٪٫٬', '0123456789%.,')


def plain(s):
    return ''.join({'أ': 'ا', 'إ': 'ا', 'آ': 'ا', 'ة': 'ه', 'ى': 'ي'}.get(c, c) for c in s if c not in '\u064b\u064c\u064d\u064e\u064f\u0650\u0651\u0652')


def as_number(s):
    if WORLD['region'] == 'gulf':
        s = s.strip().translate(ARABIC)
        m = re.fullmatch(r'(\d{1,2}):(\d\d)\s*(ص|م)', s)
        if m:
            return (int(m[1]) % 12 + 12 * (m[3] == 'م') + int(m[2]) / 60) / 24
        s = re.sub(r'^(SAR|\u20c1|ر\.س\.?)\s*|\s*(SAR|\u20c1|ر\.س\.?)$', '', s).replace(',', '')
    return float(s.strip().rstrip('%')) / (100 if s.strip().endswith('%') else 1) if NUMBER.fullmatch(s) else {'march 5': 46086.0, 'TRUE': None}.get(s)


def equal(a, b):
    """a = b between two cells"""
    if iserr(a) or iserr(b):
        return a if iserr(a) else b
    if a is None and b is None:
        return True
    if a is None or b is None:
        x = b if a is None else a
        return x == '' if isinstance(x, str) else x == 0
    if isinstance(a, bool) != isinstance(b, bool) or isinstance(a, str) != isinstance(b, str):
        return False
    if isinstance(a, str) and WORLD['equal']:
        return plain(a.lower()) == plain(b.lower())
    return a.lower() == b.lower() if isinstance(a, str) else a == b if isinstance(a, bool) else digits(a) == digits(b)


def digits(x):
    """Two numbers are compared by 15 digits, by "=" and by a condition: seen in Excel 16.118 on 28 December 2026"""
    return float('%.15g' % x)


def larger(a, b):
    """a > b: numbers, then texts, then FALSE, then TRUE; an empty cell counts as 0 or as an empty text"""
    if iserr(a) or iserr(b):
        return a if iserr(a) else b
    if a is None:
        a = '' if isinstance(b, str) else 0
    if b is None:
        b = '' if isinstance(a, str) else 0
    rank = lambda v: (2, v) if isinstance(v, bool) else (1, v.lower()) if isinstance(v, str) else (0, v)
    return rank(a) > rank(b)


def compare(op, a, b):
    if op == '=':
        return equal(a, b)
    x = larger(a, b) if op in ('>', '<=') else larger(b, a)
    if isinstance(x, str):
        return x
    return x if op in ('>', '<') else not x


def times(a, b):
    out = 1.0
    for v in (a, b):
        if iserr(v):
            return v
        if v is None:
            v = 0
        if isinstance(v, str):
            v = as_number(v)
            if v is None:
                return '#VALUE!'
        out *= float(v)
    return out


def sumproduct(conditions, amounts, multiplied):
    """conditions: lists of TRUE and FALSE. amounts: None, or a list. multiplied: (A=x)*F, else --(A=x),F"""
    total = 0.0
    for i in range(len(conditions[0])):
        x = 1.0
        for c in conditions:
            x = times(x, c[i])
            if iserr(x):
                return x
        if amounts is not None:
            v = amounts[i]
            if multiplied:
                x = times(x, v)
            elif iserr(v):
                return v
            else:
                x = x * v if isnum(v) else 0.0
            if iserr(x):
                return x
        total += x
    return total


def criterion(op, c):
    """What SUMIFS makes of a condition: `c`, or "<"&c"""
    if iserr(c):
        return lambda v: v == c
    if op != '=':
        c = op + ('' if c is None else '%.15g' % c if isnum(c) else str(c).upper() if isinstance(c, bool) else c)
    x = 0.0 if c is None else c
    sign = '='
    if isinstance(c, str):
        sign, x = re.match(r'(<>|<=|>=|=|<|>)?(.*)\Z', c, re.S).groups()
        sign = sign or '='
        n = as_number(x)
        x = n if n is not None else {'TRUE': True, 'FALSE': False}.get(x.upper(), x)
    if isinstance(x, bool):
        return lambda v: isinstance(v, bool) and v == x
    if isnum(x):
        c0 = x

        def number(v):
            if isinstance(v, str) and sign == '=':
                v = as_number(v)
            if not isnum(v):
                return False
            v, x = digits(v), digits(c0)
            return {'=': v == x, '<': v < x, '>': v > x, '<=': v <= x, '>=': v >= x}.get(sign, v != x)
        return number
    if x == '' and sign in ('=', '<>'):
        return lambda v: (v is None or v == '') == (sign == '=')
    turn = plain if WORLD['search'] else lambda s: s
    x = turn(x)
    out, i = '', 0
    while i < len(x):
        if x[i] == '~' and x[i + 1:i + 2] in ('*', '?', '~'):
            out, i = out + re.escape(x[i + 1]), i + 2
            continue
        out, i = out + {'*': '.*', '?': '.'}.get(x[i], re.escape(x[i])), i + 1
    wild = re.compile(out + r'\Z', re.I | re.S)
    if sign in ('=', '<>'):
        return lambda v: (isinstance(v, str) and not iserr(v) and bool(wild.match(turn(v)))) == (sign == '=')
    return lambda v: isinstance(v, str) and not iserr(v) and {'<': v.lower() < x.lower(), '>': v.lower() > x.lower(), '<=': v.lower() <= x.lower(), '>=': v.lower() >= x.lower()}[sign]


def sumifs(conditions, amounts):
    n, total = len(conditions[0][0]), 0.0
    for i in range(n):
        if all(f(a[i]) for a, f in conditions):
            v = 1.0 if amounts is None else amounts[i]
            if iserr(v):
                return v
            total += v if isnum(v) else 0
    return total


def total(cells):
    t = 0.0
    for v in cells:
        if iserr(v):
            return v
        t += v if isnum(v) else 0
    return t


def same(a, b):
    return a == b if iserr(a) or iserr(b) else math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-9)


# ---- values, one special thing at a time ------------------------------------------------------------------------------------------------
KEYS = {
    'plain': lambda q: 'Shop %02d' % q.randrange(9), 'arabic': lambda q: 'متجر %02d' % q.randrange(9), 'letters': lambda q: q.choice(['shop %d x', 'SHOP %d X']) % q.randrange(6),
    'numbers': lambda q: q.randrange(1, 9), 'with zero': lambda q: q.randrange(0, 6), 'parts': lambda q: q.randrange(1, 9) / 7, 'long numbers': lambda q: 10 ** 15 * 8 + q.randrange(9),
    'empty': lambda q: None if q.random() < .2 else 'Shop %02d' % q.randrange(9), 'empty and numbers': lambda q: None if q.random() < .2 else q.randrange(0, 5),
    'numbers as text': lambda q: q.choice([q.randrange(1, 6), '%d' % q.randrange(1, 6), '%03d' % q.randrange(1, 6)]), 'patterns': lambda q: q.choice(['Shop*', 'Shop 01', 'Sh?p 01', 'Shop~', 'Shop 02']),
    'signs': lambda q: q.choice(['<5', '>5', '=5', 'Shop 01', '=Shop 01', '<>']), 'errors': lambda q: '#N/A' if q.random() < .04 else 'Shop %02d' % q.randrange(9),
    'money': lambda q: q.choice(['SAR 5', 5, '5 SAR', '\u20c1 5', 'Tea', 7]), 'gulf': lambda q: q.choice(['٥٪', .05, '٣٫٥', 3.5, '5:30 م', 17.5 / 24, 'شاي']),
    'codes and numbers': lambda q: q.choice(['B 7', '7B', 7, 'Tea']), 'spellings': lambda q: q.choice(['أحمد', 'احمد', 'محمّد', 'محمد', 'سارة']), 'one spelling': lambda q: q.choice(['أحمد', 'محمد', 'سارة']),
    'empty text': lambda q: q.choice(['', 'Tea', 'Rice', None]),
    'yes and no': lambda q: q.choice([True, False, 'x', None]), 'dates as text': lambda q: q.choice(['march 5', 46086, 'Shop 01']),
}
AMOUNTS = {
    'plain': lambda q: round(q.uniform(-900, 900), 2), 'empty': lambda q: None if q.random() < .2 else q.randrange(1, 99), 'text': lambda q: 'open' if q.random() < .05 else q.randrange(1, 99),
    'empty text': lambda q: '' if q.random() < .05 else q.randrange(1, 99), 'money': lambda q: 'SAR 5' if q.random() < .05 else q.randrange(1, 99),
    'numbers as text': lambda q: '17' if q.random() < .05 else q.randrange(1, 99), 'yes and no': lambda q: True if q.random() < .05 else q.randrange(1, 99), 'errors': lambda q: '#DIV/0!' if q.random() < .03 else q.randrange(1, 99),
}
DAYS = {'days': lambda q: 46000 + q.randrange(60), 'empty': lambda q: None if q.random() < .1 else 46000 + q.randrange(60), 'text': lambda q: 'late' if q.random() < .1 else 46000 + q.randrange(60), 'negative': lambda q: q.randrange(-20, 20)}


def main():
    engine, folder = sys.argv[1], sys.argv[2]
    n, first = int(sys.argv[3]) if len(sys.argv) > 3 else 400, int(sys.argv[4]) if len(sys.argv) > 4 else 1
    os.makedirs(folder, exist_ok=True)
    slow = os.path.join(folder, 'slow-computer.tsv')
    open(slow, 'w').write(''.join('machine\t1000000\t3000000\t' + '\t'.join(l.split('\t')[3:]) if l.startswith('machine\t') else l for l in open(os.path.join(HERE, 'narrow-prices.tsv'), encoding='utf-8')))
    patient = os.path.join(folder, 'nobody-feels-a-change.tsv')
    open(patient, 'w').write(''.join('noticed_typing\t1e30\t1e30\t' + '\t'.join(l.split('\t')[3:]) if l.startswith('noticed_typing\t') else l for l in open(slow)))
    asked = offered = compared = bad = needless = 0
    kinds, alone, saved = {}, {}, 0
    for seed in range(first, first + n):
        q = random.Random(seed)
        rows = q.randrange(8, 40)
        kind = [q.choice(list(KEYS)) if q.random() < .8 else 'plain' for _ in range(2)] + [q.choice(list(DAYS)), q.choice(list(AMOUNTS))]
        a = [KEYS[kind[0]](q) for _ in range(rows)]
        b = [KEYS[kind[1]](q) for _ in range(rows)]
        d = [DAYS[kind[2]](q) for _ in range(rows)]
        f = [AMOUNTS[kind[3]](q) for _ in range(rows)]
        head = q.choice(['Total', None, 2026, 'Total'])
        top = q.choice([2, 2, 3])
        s = Sheet('Data')
        for c, column in zip('ABCD', (a, b, d, f)):
            s.put(c, 1, 'Head ' + c)
            for i, v in enumerate(column):
                if v is not None:
                    s.put(c, i + top, F('IF(1=1,"","")', '') if v == '' and isinstance(v, str) else v)
        end = top + rows - 1
        r = Sheet('Report')
        cells = {'A': lambda: '$A$%d:$A$%d' % (top, end), 'W': lambda: '$A:$A'}
        whole = q.random() < .25
        area = lambda c: 'Data!$%s:$%s' % (c, c) if whole else 'Data!$%s$%d:$%s$%d' % (c, top, c, end)
        take = lambda column, c: ['Head ' + c] + [None] * (top - 2) + column if whole else column
        keys = [q.choice(a + [KEYS[kind[0]](q)]) for _ in range(6)]
        others = [q.choice(b + [KEYS[kind[1]](q)]) for _ in range(6)]
        limits = [DAYS[kind[2]](q) if q.random() < .5 else 46030 for _ in range(6)]
        op = q.choice(['<', '>', '<=', '>='])
        form, second = q.randrange(7), q.random() < .5
        text = q.choice(['Shop 03', 'Shop*', '17', 'x', '', 'march 5', '=5', 'متجر 03', 'احمد', 'محمّد', 'SAR 5', 'B 7'])
        for i in range(6):
            for c, v in zip('ABC', (keys[i], others[i], limits[i])):
                if v is not None:
                    r.put(c, i + 2, F('IF(1=1,"","")', '') if v == '' and isinstance(v, str) else v)
            k = i + 2
            conditions = ['(%s=$A%d)' % (area('A'), k)]
            if second:
                conditions.append('($B%d=%s)' % (k, area('B')) if form % 2 else '(%s%s$C%d)' % (area('C'), op, k))
            if form == 5:
                conditions[0] = '(%s="%s")' % (area('A'), text)
            if form == 6:
                conditions[0] = '(%s=%d)' % (area('A'), 0 if text == '' else 3)
            star = '*'.join(conditions)
            formula = {0: 'SUMPRODUCT(%s*%s)' % (star, area('D')), 1: 'SUMPRODUCT(%s*1,%s)' % (star, area('D')), 2: 'SUMPRODUCT(%s)' % (star + '*1'), 3: 'SUMPRODUCT(--%s,%s)' % (',--'.join(conditions), area('D'))}.get(form, 'SUMPRODUCT(%s*%s)' % (area('D'), star))
            r.put('E', k, F(formula, 0))
        for i in range(rows):
            s.put('F', i + top, F('SUM($D$%d:D%d)' % (top, i + top), 0))
        above = None if top == 3 and q.random() < .5 else head
        if above is not None:
            s.put('F', top - 1, above)
        path = os.path.join(folder, 'better-%d.xlsx' % seed)
        Book(r, s).save(path)
        x = json.loads(subprocess.run([engine, path, '--json', '--show', 'formulas', '--cores', '1', '--prices', slow if seed % 2 else patient], capture_output=True, timeout=30).stdout)
        wrong = []
        for c in x['columns']:
            if 'better' not in c:
                # (A=0) is refused on purpose: an empty cell is equal to 0 there, and never in a condition
                if c['verdict'] != 'fine' and '=0)' not in c['formula']['text'] and 'IF(1=1' not in c['formula']['text']:
                    wrong.append('no answer for %s: %s' % (c['id'], c['verdict']))
                continue
            asked += 1
            w = c['better']
            old, new = [], []
            for world in WORLDS[:1] if c['id'] == '2!F' else WORLDS:
              WORLD.update(world)
              if c['id'] == '2!F':
                for i in range(rows):
                    old.append(total(f[:i + 1]))
                    new.append(total([(above if i == 0 else new[-1]), f[i]]))
              else:
                for i in range(6):
                    la, lb, lc, ld = take(a, 'A'), take(b, 'B'), take(d, 'C'), take(f, 'D')
                    key = text if form == 5 else (0 if text == '' else 3) if form == 6 else keys[i]
                    con, crit = [[compare('=', v, key) for v in la]], [(la, criterion('=', key))]
                    if second and form % 2:
                        con.append([compare('=', others[i], v) for v in lb])
                        crit.append((lb, criterion('=', others[i])))
                    elif second:
                        con.append([compare(op, v, limits[i]) for v in lc])
                        crit.append((lc, criterion(op, limits[i])))
                    money = None if form == 2 else ld
                    old.append(sumproduct(con, money, form not in (1, 3)))
                    new.append(sumifs(crit, money))
            agree = all(same(p, q2) for p, q2 in zip(old, new))
            compared += len(old)
            offered += w['same_result']
            needless += agree and not w['same_result']
            if not agree and not w['same_result']:
                saved += 1
                holds = {x['id']: x['holds'] for x in c['checks']}
                broken = [x for x in w['needs'] if holds.get(x, True) is not True]
                if len(broken) == 1:
                    alone[broken[0]] = alone.get(broken[0], 0) + 1
            k = kinds.setdefault(w['kind'], [0, 0])
            k[0] += 1
            k[1] += w['same_result']
            if w['same_result'] != ('write' in w):
                wrong.append('a formula without its conditions')
            if w['same_result'] and not agree:
                i = next(i for i in range(len(old)) if not same(old[i], new[i]))
                world, i, x, y = WORLDS[i // 6] if c['id'] != '2!F' else '', i % 6 if c['id'] != '2!F' else i, old[i], new[i]
                wrong.append('%s: %s gives %r, %s gives %r (%s, row %d of %s, key %r, other %r, limit %r)' % (c['id'], c['formula']['text'], x, w['write'], y, world, i, kind, keys[i] if c['id'] != '2!F' else '', others[i] if c['id'] != '2!F' else '', limits[i] if c['id'] != '2!F' else ''))
        if wrong:
            bad += 1
            if bad < 9:
                print('seed %d: %s' % (seed, '; '.join(wrong)[:900]))
        else:
            os.remove(path)
    print('%d times asked for a better formula, %d times offered, %d results compared; %d times the engine said no although this data would have allowed it' % (asked, offered, compared, needless))
    print('; '.join('%s: %d of %d' % (k, v[1], v[0]) for k, v in sorted(kinds.items())))
    print('%d times the new formula would have given another result, and the engine did not offer it. Where one single condition stood in the way: %s' % (saved, ', '.join('%s %d' % (k, alone[k]) for k in sorted(alone, key=lambda k: int(k[1:])))))
    print('%d of %d workbooks with a wrong advice' % (bad, n))
    sys.exit(bad > 0 or offered == 0)


if __name__ == '__main__':
    main()
