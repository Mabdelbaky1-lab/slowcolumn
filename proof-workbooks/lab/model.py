#!/usr/bin/python3 -I
"""Compares slow formulas with their faster form on random columns.
This is a small MODEL of the rules that Microsoft writes down for each function. It is not the real program:
every line of the result still has to be confirmed in the real one. Standard library only."""
import math, random, re, sys
from collections import defaultdict

class E:                                             # an error value such as #N/A
    def __init__(s, c): s.c = c
    def __repr__(s): return s.c
    def __eq__(s, o): return isinstance(o, E) and s.c == o.c
    def __hash__(s): return hash(s.c)
NA, VAL, REF, DIV = E('#N/A'), E('#VALUE!'), E('#REF!'), E('#DIV/0!')
isnum = lambda v: isinstance(v, (int, float)) and not isinstance(v, bool)
iserr = lambda v: isinstance(v, E)

def as_number(s):                                    # text that looks like a number
    try: return float(s.strip()) if re.fullmatch(r'\s*[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?\s*', s) else None
    except ValueError: return None
def shown(x): return ('%.15g' % x)                   # a number joined to text keeps 15 digits
same15 = lambda x: float(shown(x))                   # and two numbers are compared by 15 digits, by "=" and by a condition: seen in Excel 16.118 on 2026-12-28, lines 43, 63 and 67
def plus(a, b):
    for v in (a, b):
        if iserr(v): return v
    out = 0.0
    for v in (a, b):
        if v is None: v = 0
        if isinstance(v, bool): v = int(v)
        if isinstance(v, str):
            v = as_number(v)
            if v is None: return VAL
        out += v
    return out
def SUM(r):                                          # over cells: only numbers count, an error stays an error
    t = 0.0
    for v in r:
        if iserr(v): return v
        if isnum(v): t += v
    return t
def MAX(r, f=max):
    n = []
    for v in r:
        if iserr(v): return v
        if isnum(v): n.append(v)
    return f(n) if n else 0
def eq(a, b):                                        # the = sign between two values
    if iserr(a): return a
    if iserr(b): return b
    if a is None and b is None: return True
    if a is None: a = '' if isinstance(b, str) else (False if isinstance(b, bool) else 0)
    if b is None: b = '' if isinstance(a, str) else (False if isinstance(a, bool) else 0)
    if isinstance(a, bool) != isinstance(b, bool): return False
    if isinstance(a, str) != isinstance(b, str): return False
    return a.lower() == b.lower() if isinstance(a, str) else a == b if isinstance(a, bool) else same15(a) == same15(b)
def wild(p):
    out, i = '', 0
    while i < len(p):
        c = p[i]
        if c == '~' and i + 1 < len(p) and p[i + 1] in '*?~': out += re.escape(p[i + 1]); i += 2; continue
        out += '.*' if c == '*' else '.' if c == '?' else re.escape(c); i += 1
    return re.compile(out + r'\Z', re.I | re.S)
def crit(c):                                         # what SUMIFS and COUNTIF make of a criterion
    op, x = '=', c
    if c is None: x = 0.0                            # an empty cell as criterion counts as 0
    if isinstance(c, str):
        m = re.match(r'(<>|<=|>=|=|<|>)(.*)\Z', c, re.S)
        if m: op, x = m.group(1), m.group(2)
        n = as_number(x)
        if n is not None: x = n
    if iserr(x): return lambda v: v == x
    if isinstance(x, bool): return lambda v: isinstance(v, bool) and v == x
    if isnum(x):
        x = same15(x)
        def f(v):
            if isinstance(v, str): v = as_number(v) if op in ('=', '<>') else None     # "007" counts as 7
            if not isnum(v): return op == '<>'
            v = same15(v)
            return {'=': v == x, '<>': v != x, '<': v < x, '>': v > x, '<=': v <= x, '>=': v >= x}[op]
        return f
    if x == '' and op == '=': return lambda v: v is None or v == '' if c != '' else v is None or v == ''
    w = wild(x)
    if op == '=': return lambda v: isinstance(v, str) and bool(w.match(v))
    if op == '<>': return lambda v: not (isinstance(v, str) and w.match(v))
    lo = x.lower()
    return lambda v: isinstance(v, str) and {'<': v.lower() < lo, '>': v.lower() > lo, '<=': v.lower() <= lo, '>=': v.lower() >= lo}[op]
def SUMIFS(s, a, c):
    f = crit(c); return SUM([x for x, y in zip(s, a) if f(y)])
def COUNTIF(a, c): f = crit(c); return sum(1 for y in a if f(y))
def EXIF(s, a, c, g):
    f = crit(c); return MAX([x for x, y in zip(s, a) if f(y)], g)
def ARRIF(s, a, x):                                  # IF(a=x,s) inside an array formula
    out = []
    for v, y in zip(s, a):
        t = eq(y, x)
        out.append(t if iserr(t) else (0 if v is None else v) if t else False)
    return out
def SUMPRODUCT_STAR(s, a, x):
    t = 0.0
    for v, y in zip(s, a):
        k = eq(y, x)
        if iserr(k): return k
        v = plus(v, 0)
        if iserr(v): return v
        t += v if k else 0
    return t
def SUMPRODUCT_COMMA(s, a, x):
    t = 0.0
    for v, y in zip(s, a):
        k = eq(y, x)
        if iserr(k): return k
        if iserr(v): return v
        t += v if k and isnum(v) else 0
    return t
def MATCH0(x, a):                                    # exact, first hit, wildcards for text
    if iserr(x): return x
    if x is None: x = 0.0
    w = wild(x) if isinstance(x, str) else None
    for i, v in enumerate(a):
        if w: 
            if isinstance(v, str) and w.match(v): return i
        elif v is not None and not iserr(v) and isinstance(v, bool) == isinstance(x, bool) and not isinstance(v, str) and v == x: return i
    return NA
def XMATCH0(x, a):                                   # exact, first hit, no wildcards
    if iserr(x): return x
    for i, v in enumerate(a):
        if x is None:
            if v is None: return i
        elif v is not None and not iserr(v) and type(v) is type(x) and eq(v, x) is True: return i
    return NA
rank = lambda v: (0, v) if isnum(v) else (1, v.lower()) if isinstance(v, str) else (2, v)
def MATCH1(x, a):                                    # nearest, halves the list again and again
    if iserr(x): return x
    if x is None: x = 0.0
    lo, hi, k = 0, len(a) - 1, rank(x)                # the middle is the last-but-one half, as line 49 shows: of eight rows it asks the fourth first
    while lo <= hi:
        m = (lo + hi) // 2; v = a[m]
        if v is None or iserr(v) or rank(v) > k: hi = m - 1
        else: lo = m + 1
    return lo - 1 if lo and rank(a[lo - 1])[0] == k[0] else NA
def pick(r, i): return i if iserr(i) else (0 if r[i] is None else r[i])
def IFERROR(v, z): return z if iserr(v) else v
def IFNA(v, z): return z if v == NA else v
same = lambda a, b: (iserr(a) and iserr(b) and a == b) or (not iserr(a) and not iserr(b) and type(a) in (int, float) and type(b) in (int, float) and a == b) or (type(a) is type(b) and a == b)
near = lambda a, b: same(a, b) or (isnum(a) and isnum(b) and math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-9))

# ---------------------------------------------------------------- random columns, one special thing at a time
R = random.Random(7)
def money(): return round(R.uniform(-900, 900), 2)
KINDS = {
  'plain':            lambda v: v,
  'empty cells':      lambda v: None if R.random() < .12 else v,
  'text':             lambda v: 'n/a' if R.random() < .06 else v,
  'numbers as text':  lambda v: str(v) if R.random() < .12 else v,
  'TRUE/FALSE':       lambda v: R.random() < .5 if R.random() < .08 else v,
  'errors':           lambda v: R.choice([NA, DIV]) if R.random() < .02 else v,
}
KEYS = {
  'plain':            lambda: 'Shop %02d' % R.randrange(12),
  'upper/lower case': lambda: R.choice(['Shop %02d', 'SHOP %02d']) % R.randrange(12),
  'empty keys':       lambda: None if R.random() < .1 else 'Shop %02d' % R.randrange(12),
  'numbers as text':  lambda: R.choice([lambda n: float(n), lambda n: str(n), lambda n: '%03d' % n])(R.randrange(1, 12)),
  'with * or ?':      lambda: R.choice(['Shop*', 'Shop 01', 'Shop 02', 'Shop ?1', 'Shopping']),
  'with < > =':       lambda: R.choice(['<5', '>5', '=5', '5-9', 'Shop 01']),
  'errors in keys':   lambda: NA if R.random() < .03 else 'Shop %02d' % R.randrange(12),
}
def column(kind, n): return [KINDS[kind](money()) for _ in range(n)]
def keys(kind, n): return [KEYS[kind]() for _ in range(n)]

def chain_plus(F):
    out = [F[0] if F[0] is not None else 0]
    for v in F[1:]: out.append(plus(out[-1], v))
    return out
def chain_sum(F):
    out = [SUM([F[0]])]
    for v in F[1:]: out.append(SUM([out[-1], v]))
    return out
def chain_n(F):                                      # SCAN with a+N(v)
    out, a = [], 0.0
    for v in F:
        a = a if iserr(a) else v if iserr(v) else a + (float(v) if isnum(v) or isinstance(v, bool) else 0.0); out.append(a)
    return out
def full(F, f=SUM): return [f(F[:i + 1]) for i in range(len(F))]

def report(title, rows, test=near):
    print('\n' + title)
    for kind, pairs in rows:
        n = bad = 0; ex = ''
        for a, b, note in pairs:
            n += 1
            if not test(a, b):
                bad += 1; ex = ex or '%r -> %r  %s' % (a, b, note)
        print('   %-18s %6d compared  %s' % (kind, n, 'all the same' if not bad else '%5d differ, e.g. %s' % (bad, ex)))

def many(kinds, make, rounds=12):
    for k in kinds: yield k, [p for _ in range(rounds) for p in make(k)]

N = 160
if __name__ == '__main__':
    report('1a RUNNING TOTAL  =SUM($F$2:F2)  against  =G2+F3', many(KINDS, lambda k: (lambda F: zip(full(F), chain_plus(F), F))(column(k, N))))
    report('1b RUNNING TOTAL  =SUM($F$2:F2)  against  =SUM(G2,F3)', many(KINDS, lambda k: (lambda F: zip(full(F), chain_sum(F), F))(column(k, N))))
    report('1c the same, every bit compared', many(['plain', 'empty cells', 'text'], lambda k: (lambda F: zip(full(F), chain_sum(F), F))(column(k, N))), same)
    report('1d RUNNING TOTAL  =SUM($F$2:F2)  against  =SCAN(0,F,LAMBDA(a,v,a+N(v)))', many(KINDS, lambda k: (lambda F: zip(full(F), chain_n(F), F))(column(k, N))))
    def runmax(k):
        F = column(k, 12); F = [(-abs(v) if isnum(v) else v) for v in F]
        a = full(F, MAX); b = [MAX([F[0]])]
        for v in F[1:]: b.append(MAX([b[-1], v]))
        return zip(a, b, F)
    report('2  RUNNING MAXIMUM of negative numbers  =MAX($F$2:F2)  against  =MAX(G2,F3)', many(KINDS, runmax, 200))
    def sums(k, slow, kinds='key'):
        K = keys(k if kinds == 'key' else 'plain', N); S = column('plain' if kinds == 'key' else k, N)
        for x in {(type(q).__name__, q if not iserr(q) else q.c): q for q in K}.values(): yield slow(S, K, x), SUMIFS(S, K, x), 'key %r' % (x,)
    for name, f in (('=SUM(IF(A=x,F)) as array formula', lambda S, K, x: SUM(ARRIF(S, K, x))), ('=SUMPRODUCT((A=x)*F)', SUMPRODUCT_STAR), ('=SUMPRODUCT(--(A=x),F)', SUMPRODUCT_COMMA)):
        report('3  %s  against  =SUMIFS(F,A,x), other KEYS' % name, many(KEYS, lambda k: sums(k, f)))
        report('   %s  against  =SUMIFS(F,A,x), other AMOUNTS' % name, many([k for k in KINDS if k != 'plain'], lambda k: sums(k, f, 'amount')))
    for name, g in (('MAX', max), ('MIN', min)):
        def ext(k):
            K, S = keys('plain', 40), column(k, 40)
            for x in ['Shop %02d' % i for i in range(13)]: yield MAX(ARRIF(S, K, x), g), EXIF(S, K, x, g), x
        report('4  =%s(IF(A=x,F)) as array formula  against  =%sIFS(F,A,x)' % (name, name), many(KINDS, ext))
    def first(k):
        K = keys(k, N)
        for i, x in enumerate(K): yield COUNTIF(K[:i + 1], x) == 1, MATCH0(x, K) == i, 'row %d key %r' % (i + 2, x)
    report('5a FIRST TIME?  =COUNTIF($A$2:A2,A2)=1  against  =MATCH(A2,$A$2:$A$n,0)=ROW()-1', many(KEYS, first), lambda a, b: a == b)
    def nth(k, order):
        K = keys(k, N)
        if order: K = sorted(K, key=lambda v: (v is None, iserr(v), rank(v) if v is not None and not iserr(v) else (9, 0)))
        c = 0
        for i, x in enumerate(K):
            c = c + 1 if i and eq(x, K[i - 1]) is True else 1
            yield COUNTIF(K[:i + 1], x), c, 'row %d key %r' % (i + 2, x)
    report('5b WHICH TIME?  =COUNTIF($A$2:A2,A2)  against  =IF(A3=A2,B2+1,1), rows NOT sorted', many(['plain'], lambda k: nth(k, False)))
    report('5c the same, rows sorted by the key', many(KEYS, lambda k: nth(k, True)))
    def ranks(k):
        S = column(k, N) if k in KINDS else [0.1 * R.randrange(1, 9) + 0.2 for _ in range(N)]
        for x in S:
            num = [v for v in S if isnum(v)]
            a = x if iserr(x) else VAL if isinstance(x, str) or isinstance(x, bool) else NA if x is None and 0 not in num else 1 + sum(1 for v in num if v > (x or 0))
            if any(iserr(v) for v in S) and not iserr(a): a = next(v for v in S if iserr(v))
            yield a, (x if iserr(x) else 1 + COUNTIF(S, '>' + (shown(x) if isnum(x) else '' if x is None else str(x)))), 'value %r' % (x,)
    report('6  RANK  =RANK.EQ(F2,$F$2:$F$n)  against  =COUNTIF($F$2:$F$n,">"&F2)+1', many(list(KINDS) + ['results like 0.1+0.2'], ranks))
    def look(k, fast):
        T = keys(k, 60); V = ['v%d' % i for i in range(60)]; Q = keys(k, 60)
        if fast == 'near':
            o = sorted(range(60), key=lambda i: (T[i] is None, iserr(T[i]), rank(T[i]) if T[i] is not None and not iserr(T[i]) else (9, 0))); T = [T[i] for i in o]; V = [V[i] for i in o]
        for x in Q + ['Aaa', 'Zzz']:
            a = pick(V, MATCH0(x, T))
            if fast == 'x': b = pick(V, XMATCH0(x, T))
            else:
                i = MATCH1(x, T); t = i if iserr(i) else eq(pick(T, i), x)
                b = t if iserr(t) else pick(V, i) if t else NA
            yield a, b, 'looked for %r' % (x,)
    report('7a LOOKUP  =VLOOKUP(x,T,2,FALSE)  against  =XLOOKUP(x,keys,values)', many(KEYS, lambda k: look(k, 'x')))
    report('7b LOOKUP  =VLOOKUP(x,T,2,FALSE)  against two nearest lookups on a SORTED list', many(KEYS, lambda k: look(k, 'near')))
    def distinct(k):
        K = keys(k, 30); a = [COUNTIF(K, x) for x in K]
        slow = next((x for x in K if iserr(x)), None) and NA or (DIV if 0 in a else round(sum(1 / c for c in a), 6))
        seen = []; [seen.append(x) for x in K if not any(type(x) is type(y) and (x is None or (x.lower() == y.lower() if isinstance(x, str) else x == y)) for y in seen)]
        return [(slow, float(len(seen)), 'keys')]
    report('8  HOW MANY DIFFERENT?  =SUMPRODUCT(1/COUNTIF(A,A))  against  =ROWS(UNIQUE(A))', many(KEYS, distinct, 60))
    def off(_):
        for n in (0, 1, 5):
            A = column('plain', n) + [None] * 5; c = sum(v is not None for v in A)
            yield (REF if c == 0 else SUM(A[:c])), SUM(A if c == 0 else A[:c]), '%d rows filled' % n
    report('9  =SUM(OFFSET($A$2,0,0,COUNTA(A),1))  against  =SUM($A$2:INDEX(A,COUNTA(A)))', many(['list may be empty'], off, 1))
    print('\n10 IFERROR against IFNA around a lookup: a #DIV/0! in the table becomes', IFERROR(DIV, 0), 'with IFERROR and stays', IFNA(DIV, 0), 'with IFNA; #N/A becomes', IFERROR(NA, 0), 'and', IFNA(NA, 0))
    def uniq(k):                                     # every key only once, sorted
        T, seen = [], []
        for x in ['Shop %03d' % i for i in range(60)] if k != 'numbers' else [float(i) for i in range(60)]: T.append(x)
        T = sorted(T, key=rank); V = ['v%d' % i for i in range(len(T))]
        if k == 'sorted wrongly': T[7], T[40] = T[40], T[7]
        for x in T + ['Aaa', 'Zzz', 'Shop 0305'] if k != 'numbers' else T + [-3.0, 7.5, 900.0]:
            a = pick(V, MATCH0(x, T)); i = MATCH1(x, T); t = i if iserr(i) else eq(pick(T, i), x); b = t if iserr(t) else pick(V, i) if t else NA
            yield a, b, 'looked for %r' % (x,)
    report('7c LOOKUP  exact  against two nearest lookups, every key only once', many(['sorted', 'numbers', 'sorted wrongly'], uniq, 1))
