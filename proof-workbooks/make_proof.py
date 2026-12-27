#!/usr/bin/python3 -I
"""Writes two workbooks that test our promise "the result stays the same" in the real program.
Every test holds a slow formula and the faster one side by side, on eight invented rows, with the numbers that our model expects.
Sheet Answers: one line for each test. Cell B1 counts the lines in which the real program does not agree with us.
  same-result.xlsx             everything that cannot disturb
  same-result-own-column.xlsx  the running total that points to its own column: here a warning about a circle would be an answer too
No result is stored: the program calculates everything when it opens the file. Standard library only.   use: make_proof.py FOLDER"""
import importlib.util, os, sys, zipfile
from xml.sax.saxutils import escape
HERE = os.path.dirname(os.path.abspath(__file__))
sp = importlib.util.spec_from_file_location('model', os.path.join(HERE, 'lab', 'model.py')); M = importlib.util.module_from_spec(sp); sp.loader.exec_module(M)
NA, VAL, REF, DIV, SUM, MAX, SUMIFS, COUNTIF, eq, iserr, isnum = M.NA, M.VAL, M.REF, M.DIV, M.SUM, M.MAX, M.SUMIFS, M.COUNTIF, M.eq, M.iserr, M.isnum
N = 8

# ------------------------------------------------------------------ the tests
TESTS, OWN = [], []
def test(check, words, slow, fast, a=None, b=None, c=None, x=None, y=None, each=False, model=None, array='', helper=None, head='new', group=None):
    """a, b, c: the three columns. x, y: the search cells (a text that begins with '=' and a space is a formula).
    model: two lists of expected values, or None = our model does not know. array: which of the two is an array formula; 'spill' = fills all rows."""
    pad = lambda v: (list(v) + [None] * N)[:N] if v else [None] * N
    (TESTS if group is None else group).append(dict(check=check, words=words, slow=slow, fast=fast, a=pad(a), b=pad(b), c=pad(c), x=x, y=y, each=each, model=model, array=array, helper=helper, head=head))

K = ['Tea', 'Rice', 'Tea', 'Oil', 'Rice', 'Tea', 'Oil', 'Salt']; P = [12.5, 7, 3.25, 20, 1, 6, 9.75, 4]
put = lambda l, i, v: l[:i] + [v] + l[i + 1:]

# running totals
SLOW = 'SUM($C${s}:C{r})'
amounts = [('numbers', P), ('empty cells, text, a number stored as text, TRUE', [10, None, 'open', '5', True, 3, None, 4]), ('an error in the middle', [10, 2, NA, 4, 1, 1, 1, 1]), ('prices such as 0.1, 0.2, 0.7', [0.1, 0.2, 0.3, 0.7, 0.1, 1.1, 2.2, 0.3])]
for w, c in amounts: test('K10', 'Running total: ' + w, SLOW, 'SUM(E{u},C{r})', c=c, each=True, model=(M.full(c), M.chain_sum(c)))
test('K1', 'Running total with a plus sign: one text in the list', SLOW, 'E{u}+C{r}', c=put(P, 3, 'open'), each=True, head=0, model=(M.full(put(P, 3, 'open')), M.chain_plus(put(P, 3, 'open'))))
year = [2026 + v for v in M.full(P)]
test('K11', 'Running total: a year as number stands above the first row', SLOW, 'SUM(E{u},C{r})', c=P, each=True, head=2026, model=(M.full(P), year))
SCAN = '_xlfn.SCAN(0,{C},_xlfn.LAMBDA(_xlpm.a,_xlpm.v,_xlpm.a+N(_xlpm.v)))'
c = [10, None, 'open', '5', 3, 2, None, 4]; test('A1', 'Running total as one formula with SCAN', SLOW, SCAN, c=c, each=True, array='spill', model=(M.full(c), M.chain_n(c)))
c = put(c, 4, True); test('K7', 'The same with TRUE among the amounts', SLOW, SCAN, c=c, each=True, array='spill', model=(M.full(c), M.chain_n(c)))
def runmax(c):
    out = []
    for v in c: out.append(MAX(([out[-1]] if out else ['new']) + [v]))
    return M.full(c, MAX), out
for w, c in (('positive numbers', P), ('an empty cell first, then negative numbers', [None] + [-v for v in P[1:]])): test('A1', 'Running maximum: ' + w, 'MAX($C${s}:C{r})', 'MAX(E{u},C{r})', c=c, each=True, model=runmax(c))

# SUMPRODUCT and array formulas against SUMIFS
COMMA, STAR, IFS = 'SUMPRODUCT(--({A}={x}),{C})', 'SUMPRODUCT(({A}={x})*{C})', 'SUMIFS({C},{A},{x})'
def sums(check, words, a, x, c=P, star=False, model=True):
    m = None if model is None else model if model is not True else ([(M.SUMPRODUCT_STAR if star else M.SUMPRODUCT_COMMA)(c, a, x)], [SUMIFS(c, a, x)])
    test(check, 'SUMPRODUCT to SUMIFS: ' + words, STAR if star else COMMA, IFS, a=a, c=c, x=x, model=m)
sums('A8', 'plain words', K, 'Tea'); sums('A8', 'plain words, form with a star', K, 'Tea', star=True); sums('A8', 'capital and small letters', put(K, 2, 'TEA'), 'tea')
num = ['007', '7', 7, 'Tea', 'Oil', '07', 70, 'Salt']
sums('K2', 'search word 007 stored as text', num, '007'); sums('K2', 'search for the number 7, some keys are stored as text', num, 7)
sums('K2', 'search word is a date stored as text', ['1/2/2026', 46024, 46054, 'Tea', 'Oil', '1/2/2026', 5, 'Salt'], '1/2/2026', model=None)
sums('K2', 'search word TRUE stored as text', ['TRUE', True, 'Tea', 'Oil', 'true', True, 5, 'Salt'], 'TRUE', model=None)
sums('K3', 'a star in the search word', ['Tea*', 'Tea', 'Teapot', 'Oil', 'Tea*', 'Rice', 'Oil', 'Salt'], 'Tea*'); sums('K3', 'a question mark in the search word', ['Size ?', 'Size 1', 'Size 2', 'Oil', 'Tea', 'Rice', 'Oil', 'Salt'], 'Size ?')
sums('K3', 'the sign ~ in the search word', ['a~b', 'ab', 'Tea', 'Oil', 'a~~b', 'Rice', 'Oil', 'Salt'], 'a~b', model=None)
sums('K4', 'the search word begins with >', ['>5', 6, 9, 4, 'Tea', 'Oil', '>5', 'Salt'], '>5'); sums('K4', 'the search word begins with =', ['=Tea', 'Tea', 'Oil', '=Tea', 'Rice', 'Tea', 'Oil', 'Salt'], '=Tea')
sums('K5', 'the search cell is empty', ['Tea', None, 0, 'Oil', None, 'Tea', 'Oil', 'Salt'], None)
sums('K6', 'an error among the amounts, in another row', K, 'Tea', put(P, 3, NA)); sums('K6', 'an error among the keys', put(K, 3, NA), 'Tea')
sums('K1', 'a text among the amounts, form with a comma', K, 'Tea', put(P, 0, 'open')); sums('K1', 'a text among the amounts, form with a star', K, 'Tea', put(P, 0, 'open'), star=True)
sums('K7', 'TRUE among the amounts, form with a comma', K, 'Tea', put(P, 0, True)); sums('K7', 'TRUE among the amounts, form with a star', K, 'Tea', put(P, 0, True), star=True)
long_ = 'long ' * 60; sums('K14', 'a search text of 300 characters', put(K, 0, long_), long_, model=([12.5], [VAL]))
sums('K16', 'Arabic word with and without the long line (tatweel)', ['\u0645\u062d\u0645\u062f', '\u0645\u062d\u0645\u0640\u062f'] + K[2:], '\u0645\u062d\u0645\u062f', model=None)
sums('K21', 'Arabic word with and without hamza', ['\u0623\u062d\u0645\u062f', '\u0627\u062d\u0645\u062f'] + K[2:], '\u0627\u062d\u0645\u062f', model=None)
sums('K21', 'Arabic word with and without shadda', ['\u0645\u062d\u0645\u0651\u062f', '\u0645\u062d\u0645\u062f'] + K[2:], '\u0645\u062d\u0645\u062f', model=None)
sums('K16', 'an invisible direction mark behind one key', ['Tea\u200f', 'Tea'] + ['Oil'] * 6, 'Tea', model=None)
MO = [1, 1, 2, 2, 3, 1, 2, 3]; test('A8', 'SUMPRODUCT to SUMIFS: two conditions, a word and a month', 'SUMPRODUCT(({A}={x})*({B}={y}),{C})', 'SUMIFS({C},{A},{x},{B},{y})', a=K, b=MO, c=P, x='Tea', y=1,
     model=([sum(p for k, m, p in zip(K, MO, P) if (k, m) == ('Tea', 1))],) * 2)
def order(v): return (0, v) if isnum(v) else (1, v.lower()) if isinstance(v, str) else (2, v)
def limit(op, words, b, y, shown=None):
    val = shown if shown is not None else y; keep = []
    for d, p in zip(b, P):
        d = 0 if d is None else d; keep.append(p if (order(d) > order(val) if op == '>' else order(d) < order(val)) else 0)
    test('K17', 'SUMPRODUCT to SUMIFS, condition %s: %s' % (op, words), 'SUMPRODUCT(--({B}%s{y}),{C})' % op, 'SUMIFS({C},{B},"%s"&{y})' % op, b=b, c=P, y=y, model=([sum(keep)], [SUMIFS(P, b, op + M.shown(val))]))
DAYS = [46050 + 10 * i for i in range(N)]
limit('<', 'real dates', DAYS, 46085); limit('<', 'dates with a time of day', [d + 0.5 for d in DAYS], 46080); limit('<', 'one date is missing', put(DAYS, 5, None), 46085); limit('<', 'a text instead of a date', put(DAYS, 0, 'open'), 46085)
limit('>', 'one date is missing', put(DAYS, 5, None), 46085); limit('>', 'a text instead of a date', put(DAYS, 0, 'open'), 46085); limit('>', 'TRUE instead of a date', put(DAYS, 0, True), 46085)
limit('>', 'the limit is 0.1+0.2', [0.3, 0.1, 0.5, 0.2, 0.3, 0.7, 0.1 + 0.2, 0.6], '= 0.1+0.2', 0.1 + 0.2)
def best(words, c):
    test('A8', 'MAX(IF()) to MAXIFS: ' + words, 'MAX(IF({A}={x},{C}))', '_xlfn.MAXIFS({C},{A},{x})', a=K, c=c, x='Tea', array='slow', model=([MAX(M.ARRIF(c, K, 'Tea'))], [M.EXIF(c, K, 'Tea', max)]))
best('plain numbers', [-v for v in P]); best('negative numbers and an empty amount', put([-v for v in P], 2, None))

# lookups
def look(check, words, slow, fast, a, b, c, model, **k): test(check, words, slow, fast, a=a, b=b, c=c, each=True, model=([model[0](x) for x in b], [model[1](x) for x in b]), **k)
V0, IM = 'VLOOKUP(B{r},$A${s}:$C${e},3,FALSE)', 'INDEX({C},MATCH(B{r},{A},0))'
A = ['Tea', 'Rice', 'Tea', 'Oil', 'Salt', 7, 'Teapot', None]; S = ['Tea', 'tea', 'R*', 'Gold', None, 7, '7', 'Oil']; C = put(P, 3, None)
exact = lambda a, c: (lambda x: M.pick(c, M.MATCH0(x, a)))
look('A3', 'VLOOKUP to INDEX with MATCH: twice the same key, wildcard, missing key, empty result', V0, IM, A, S, C, (exact(A, C),) * 2)
look('K3', 'VLOOKUP to XLOOKUP: wildcard and empty search cell', V0, '_xlfn.XLOOKUP(B{r},{A},{C})', A, S, C, (exact(A, C), lambda x: M.pick(C, M.XMATCH0(x, A))))
TWO = 'IF(VLOOKUP(B{r},$A${s}:$C${e},1,TRUE)=B{r},VLOOKUP(B{r},$A${s}:$C${e},3,TRUE),NA())'
def near(a, c):
    def f(x):
        i = M.MATCH1(x, a); return i if iserr(i) else M.pick(c, i) if eq(a[i], x) is True else NA
    return f
SO = ['Cake', 'Milk', 'Oil', 'Rice', 'Salt', 'Soap', 'Tea', 'Wool']; mixed = ['Cake', 'Milk', 'Rice', 'Oil', 'Salt', 'Soap', 'Tea', 'Wool']; twice = ['Cake', 'Cake', 'Milk', 'Rice', 'Rice', 'Rice', 'Tea', 'Wool']
look('K9', 'Exact search to two nearest searches: sorted, each key once', V0, TWO, SO, ['Rice', 'rice', 'Gold', 'Tea', 'Cake', 'Wool', 'Aaa', 'Zzz'], P, (exact(SO, P), near(SO, P)))
look('K9', 'The same: one pair is out of order', V0, TWO, mixed, SO, P, (exact(mixed, P), near(mixed, P))); look('K8', 'The same: some keys are there twice', V0, TWO, twice, SO, P, (exact(twice, P), near(twice, P)))
def pair(words, a, b, x, y):
    i = next(i for i in range(N) if eq(a[i], x) is True and b[i] == y); show = lambda v: M.shown(v) if isnum(v) else v
    test('A8', 'Search with two conditions to a helper column: ' + words, 'INDEX({C},MATCH(1,({A}={x})*({B}={y}),0))', 'INDEX({C},MATCH({x}&"|"&{y},$F${s}:$F${e},0))', a=a, b=b, c=P, x=x, y=y, array='slow', helper='A{r}&"|"&B{r}',
         model=([P[i]], [P[M.MATCH0(show(x) + '|' + y, [show(p) + '|' + q for p, q in zip(a, b)])]]))
size = ['small', 'large'] * 4; pair('plain words', K, size, 'Rice', 'small'); pair('numbers and numbers stored as text', ['7', 'Tea', 7, 'Oil', 'Tea', 'Rice', 7, 'Salt'], size, 7, 'small')

# the rest
OFF, IND = 'SUM(OFFSET($C${s},0,0,COUNTA({C})))', 'SUM($C${s}:INDEX({C},COUNTA({C})))'
test('A9', 'OFFSET to INDEX: a list that grows', OFF, IND, c=P[:5], model=([sum(P[:5])],) * 2); test('A9', 'OFFSET to INDEX: the list is empty', OFF, IND, model=([REF], [0]))
e = [NA, 5, DIV, 'open', True, 7, NA, 0]; no = [0 if v == NA else v for v in e]
test('A15', 'IF(ISNA()) to IFERROR: another error is there too', 'IF(ISNA(A{r}),0,A{r})', 'IFERROR(A{r},0)', a=e, each=True, model=(no, [0 if iserr(v) else v for v in e])); test('A15', 'IF(ISNA()) to IFNA', 'IF(ISNA(A{r}),0,A{r})', '_xlfn.IFNA(A{r},0)', a=e, each=True, model=(no, no))
test('A15', 'IF(ISERROR()) to IFERROR: the cell is empty', 'IF(ISERROR(A{r}),"none",A{r})', 'IFERROR(A{r},"none")', a=[None], model=None)
kinds = lambda a: DIV if None in a else sum(1 / COUNTIF(a, v) for v in a)
for w, a in (('plain words', K), ('one cell is empty', put(K, 3, None))): test('A8', 'Count different values, SUMPRODUCT(1/COUNTIF()) to UNIQUE: ' + w, 'SUMPRODUCT(1/COUNTIF({A},{A}))', 'ROWS(_xlfn.UNIQUE({A}))', a=a, array='fast', model=([kinds(a)], [len({str(v).lower() for v in a})]))
for ch, w, a in (('A1', 'plain words', K), ('K2', '007 as text and 7 as number', ['007', 7, '7', 'Tea', 'tea', 'Oil', 'Oil', 'Tea'])):
    test(ch, 'Is it the first time? COUNTIF to MATCH: ' + w, 'COUNTIF($A${s}:A{r},A{r})=1', 'MATCH(A{r},{A},0)=ROW()-{t}', a=a, each=True, model=([COUNTIF(a[:i + 1], v) == 1 for i, v in enumerate(a)], [M.MATCH0(v, a) == i for i, v in enumerate(a)]))
for w, c in (('plain numbers', put(P, 3, 12.5)), ('0.3 and 0.1+0.2', [0.3, 0.1 + 0.2, 0.5, 0.1, 0.3, 0.7, 0.2, 0.6])):
    test('A6', 'Rank, COUNTIF to RANK.EQ: ' + w, 'COUNTIF({C},">"&C{r})+1', '_xlfn.RANK.EQ(C{r},{C})', c=c, each=True, model=([COUNTIF(c, '>' + M.shown(v)) + 1 for v in c], [sum(u > v for u in c) + 1 for v in c]))

# added on 27 December 2026: conditions and forms of the engine that no line asked about. New lines only at the end, the numbers stand in core/offers.tsv
sums('K19', 'the search value is 0, and some keys are empty', [0, None, 5, 0, None, 7, 0, 2], 0); sums('K19', 'the search value is FALSE, and some keys are empty', [False, None, True, 5, None, 'Tea', False, 0], False)
sums('K18', 'a number stored as text among the amounts, form with a star', K, 'Tea', put(P, 0, '12.5'), star=True)
sums('K15', 'the search value is 1/3, some keys have only 15 digits of it', [1 / 3, 0.333333333333333, 0.5, 1 / 3, 0.25, 0.333333333333333, 2, 3], 1 / 3, model=None)
DUE = [100, 90000, 200, 300, 90000, 400, 90000, 500]
test('A9', 'SUMPRODUCT to SUMIFS: a word, and a day before TODAY()-30', 'SUMPRODUCT(({A}={x})*({B}<TODAY()-30),{C})', 'SUMIFS({C},{A},{x},{B},"<"&TODAY()-30)', a=K, b=DUE, c=P, x='Tea', model=([sum(p for k, d, p in zip(K, DUE, P) if k == 'Tea' and d < 1000)],) * 2)
count = lambda f: [float(sum(1 for i in range(N) if f(i)))]
test('A8', 'SUMPRODUCT to COUNTIFS: one condition', 'SUMPRODUCT(--({A}={x}))', 'COUNTIFS({A},{x})', a=K, x='Tea', model=(count(lambda i: K[i] == 'Tea'),) * 2)
test('A8', 'SUMPRODUCT to COUNTIFS: two conditions', 'SUMPRODUCT(({A}={x})*({B}={y}))', 'COUNTIFS({A},{x},{B},{y})', a=K, b=MO, x='Tea', y=1, model=(count(lambda i: K[i] == 'Tea' and MO[i] == 1),) * 2)
test('K17', 'SUMPRODUCT to COUNTIFS: later than a day', 'SUMPRODUCT(--({B}>{y}))', 'COUNTIFS({B},">"&{y})', b=DAYS, y=46085, model=(count(lambda i: DAYS[i] > 46085),) * 2)
for name, new in (('ISNA', '_xlfn.IFNA'), ('ISERROR', 'IFERROR')):
    test('A15', 'IF(%s()) to %s around a VLOOKUP: a hit, a missing key, and a hit whose cell is empty' % (name, new.replace('_xlfn.', '')), 'IF(%s(%s),"none",%s)' % (name, V0, V0), '%s(%s,"none")' % (new, V0), a=A, b=S, c=C, each=True, model=None)

# added in the evening of 27 December 2026
def star_with(c): return ([M.SUMPRODUCT_STAR(c, K, 'Tea')], [SUMIFS(c, K, 'Tea')])
sums('K1', 'a text without a letter, ="", among the amounts, form with a star', K, 'Tea', put(P, 0, '= ""'), star=True, model=star_with(put(P, 0, '')))
sums('K5', 'the search cell holds a text without a letter, =""', put(put(K, 1, None), 3, '= ""'), '= ""', model=None)
# What a region format reads as a number: most interesting on a computer with the format Arabic (Saudi Arabia) or English (Saudi Arabia)
for w, k, v in (('an amount with SAR', 'SAR 5', 5), ('an amount with the sign of the riyal', '\u20c1 5', 5), ('an amount with the word riyal in Arabic', '5 \u0631\u064a\u0627\u0644', 5), ('a time with the Arabic mark for the afternoon', '5:30 \u0645', 17.5 / 24),
                ('a percent in Arabic signs', '\u0665\u066a', 0.05), ('a number in Arabic digits', '\u0665', 5)):
    sums('K2', 'the search word is ' + w + ', and one key is that number', [k, v, 'Tea', 'Oil', k, 'Rice', v, 'Salt'], k, model=None)
for w, p, q in (('teh marbuta or heh at the end', '\u0645\u062f\u0631\u0633\u0629', '\u0645\u062f\u0631\u0633\u0647'), ('alef maksura or yeh at the end', '\u0639\u0644\u0649', '\u0639\u0644\u064a'), ('wide letters', '\uff34ea', 'Tea'), ('Caf\u00e9 or Cafe', 'Caf\u00e9', 'Cafe'), ('\u00df or ss', 'Stra\u00dfe', 'Strasse')):
    sums('K21', 'two spellings: ' + w, [p, q, 'Oil', 'Oil', p, 'Rice', 'Oil', 'Salt'], q, model=None)
for name, new in (('ISNA', '_xlfn.IFNA'), ('ISERROR', 'IFERROR')):
    test('A15', 'IF(%s()) to %s: the second value is an empty cell' % (name, new.replace('_xlfn.', '')), 'IF(%s(%s),{x},%s)' % (name, V0, V0), '%s(%s,{x})' % (new, V0), a=A, b=S, c=C, each=True, model=None)

# the running total that points to its own column, in a workbook of its own
for w, c in amounts: test('A1', 'Running total with OFFSET: ' + w, SLOW, 'SUM(OFFSET(E{r},-1,0),C{r})', c=c, each=True, model=(M.full(c), M.chain_sum(c)), group=OWN)
test('K11', 'Running total with OFFSET: a year as number stands above the first row', SLOW, 'SUM(OFFSET(E{r},-1,0),C{r})', c=P, each=True, head=2026, model=(M.full(P), year), group=OWN)
test('A1', 'Running total with INDEX over its own whole column', SLOW, 'SUM(INDEX(E:E,ROW()-1),C{r})', c=P, each=True, model=(M.full(P), M.chain_sum(P)), group=OWN)

# ------------------------------------------------------------------ the file
MAIN = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'; REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'; PKG = 'http://schemas.openxmlformats.org/package/2006/'; HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
class F:
    def __init__(s, text, ref=None): s.text, s.ref = text, ref
def cell(at, v, style=0):
    st = ' s="%d"' % style if style else ''
    if v is None: return ''
    if isinstance(v, F): return '<c r="%s"%s><f%s>%s</f></c>' % (at, st, ' t="array" ref="%s"' % v.ref if v.ref else '', escape(v.text))
    if isinstance(v, M.E): return '<c r="%s"%s t="e"><v>%s</v></c>' % (at, st, v.c)
    if isinstance(v, bool): return '<c r="%s"%s t="b"><v>%d</v></c>' % (at, st, v)
    if isinstance(v, str): return '<c r="%s"%s t="inlineStr"><is><t xml:space="preserve">%s</t></is></c>' % (at, st, escape(v))
    return '<c r="%s"%s><v>%r</v></c>' % (at, st, v)
def sheet(rows, widths, freeze):
    body = ''.join('<row r="%d">%s</row>' % (r, ''.join(cell(c + str(r), v, s) for c, (v, s) in sorted(rows[r].items(), key=lambda k: (len(k[0]), k[0])))) for r in sorted(rows))
    return HEAD + '<worksheet xmlns="%s"><sheetViews><sheetView workbookViewId="0"><pane ySplit="%d" topLeftCell="A%d" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><sheetFormatPr defaultRowHeight="15"/><cols>%s</cols><sheetData>%s</sheetData></worksheet>' % (
        MAIN, freeze, freeze + 1, ''.join('<col min="%d" max="%d" width="%s" customWidth="1"/>' % (i, i, w) for i, w in enumerate(widths, 1)), body)
alike = lambda p, q: 'IF(ISERROR({0}),IF(ISERROR({1}),ERROR.TYPE({0})=ERROR.TYPE({1}),FALSE),IF(ISERROR({1}),FALSE,IF(TYPE({0})=TYPE({1}),{0}={1},FALSE)))'.format(p, q)
def write(path, tests):
    cells, ans = {}, {}
    def put_(rows, r, c, v, s=0):
        if v is not None: rows.setdefault(r, {})[c] = (v, s)
    ans_first = 5; last = ans_first + len(tests) - 1
    for c, v in zip('ABC', ('Lines in which this program does not agree with our model:', F('COUNTIF(I%d:I%d,"LOOK HERE")' % (ans_first, last)), F('"version "&INFO("release")&", "&INFO("system")'))): put_(ans, 1, c, v, 1)
    put_(ans, 2, 'A', 'Lines that our model cannot answer: read column F there.'); put_(ans, 2, 'B', F('COUNTIF(H%d:H%d,"~?")' % (ans_first, last)))
    for c, v in zip('ABCDEFGHI', ('Test', 'Rule', 'Situation', 'Slow formula', 'Faster formula', 'Same result here?', 'Same to the last digit?', 'Our model says', 'Verdict')): put_(ans, 4, c, v, 1)
    r = 1
    for i, t in enumerate(tests):
        s = r + 2; e = s + N - 1; put_(cells, r, 'A', 'Test %d: %s' % (i + 1, t['words']), 1)
        for c, v in zip('ABCDEFGHIJKLMN', ('key', 'second', 'amount', 'old', t['head'], 'helper', 'same', 'to the last digit', 'model: old', 'model: new', 'x', 'y', 'model right: old', 'model right: new')): put_(cells, r + 1, c, v, 1)
        fill = lambda f, n: f.format(r=n, s=s, e=e, u=n - 1, t=s - 1, A='$A$%d:$A$%d' % (s, e), B='$B$%d:$B$%d' % (s, e), C='$C$%d:$C$%d' % (s, e), x='$K$%d' % s, y='$L$%d' % s)
        for k, v in (('K', t['x']), ('L', t['y'])): put_(cells, s, k, F(v[2:]) if isinstance(v, str) and v.startswith('= ') else v)
        for j in range(N):
            n = s + j
            for c in 'abc': put_(cells, n, c.upper(), F(t[c][j][2:]) if isinstance(t[c][j], str) and t[c][j].startswith('= ') else t[c][j])
            if t['helper']: put_(cells, n, 'F', F(fill(t['helper'], n)))
            if j and not t['each']: continue
            put_(cells, n, 'D', F(fill(t['slow'], n), 'D%d' % n if t['array'] == 'slow' else None))
            if t['array'] != 'spill': put_(cells, n, 'E', F(fill(t['fast'], n), 'E%d' % n if t['array'] == 'fast' else None))
            elif j == 0: put_(cells, n, 'E', F(fill(t['fast'], n), 'E%d:E%d' % (s, e)))
            put_(cells, n, 'G', F(alike('D%d' % n, 'E%d' % n))); put_(cells, n, 'H', F('IF(AND(ISNUMBER(D{0}),ISNUMBER(E{0})),1*(D{0}-E{0})=0,G{0})'.format(n)))
            if t['model']:
                for c, d, l in (('I', 'D', t['model'][0]), ('J', 'E', t['model'][1])): put_(cells, n, c, 0 if l[j] is None else l[j]); put_(cells, n, 'M' if c == 'I' else 'N', F(alike('%s%d' % (d, n), '%s%d' % (c, n))))
        area = lambda c: 'Cells!%s%d:%s%d' % (c, s, c, e if t['each'] else s); q = ans_first + i
        says = None if not t['model'] else all(M.near(0 if a is None else a, 0 if b is None else b) for a, b in zip(*t['model'])); t['says'] = says
        plain = lambda f: fill(f, s).replace('_xlfn.', '').replace('_xlpm.', '')
        for c, v in zip('ABCDEFGHI', (i + 1, t['check'], t['words'], '=' + plain(t['slow']), '=' + plain(t['fast']), F('AND(%s)' % area('G')), F('AND(%s)' % area('H')), '?' if says is None else says,
              F('IF(IF(ISERROR({2}),ERROR.TYPE({2})=5,FALSE),"function not known here",IF(H{0}="?","new: read column F",IF(F{0}=H{0},{1},"LOOK HERE")))'.format(q, 'IF(AND(%s,%s),"as we think","same answer, other numbers")' % (area('M'), area('N')) if t['model'] else '""', 'Cells!E%d' % s)))): put_(ans, q, c, v)
        r = e + 2
    types = {'xl/workbook.xml': 'sheet.main', 'xl/worksheets/sheet1.xml': 'worksheet', 'xl/worksheets/sheet2.xml': 'worksheet', 'xl/styles.xml': 'styles'}
    rels = lambda x: HEAD + '<Relationships xmlns="%srelationships">%s</Relationships>' % (PKG, ''.join('<Relationship Id="rId%d" Type="%s/%s" Target="%s"/>' % (i, REL, k, t) for i, (k, t) in enumerate(x, 1)))
    files = {'[Content_Types].xml': HEAD + '<Types xmlns="%scontent-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>%s</Types>' % (PKG, ''.join('<Override PartName="/%s" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.%s+xml"/>' % k for k in types.items())),
      '_rels/.rels': rels([('officeDocument', 'xl/workbook.xml')]), 'xl/_rels/workbook.xml.rels': rels([('worksheet', 'worksheets/sheet1.xml'), ('worksheet', 'worksheets/sheet2.xml'), ('styles', 'styles.xml')]),
      'xl/workbook.xml': HEAD + '<workbook xmlns="%s" xmlns:r="%s"><bookViews><workbookView xWindow="0" yWindow="0" windowWidth="24000" windowHeight="12000"/></bookViews><sheets><sheet name="Answers" sheetId="1" r:id="rId1"/><sheet name="Cells" sheetId="2" r:id="rId2"/></sheets><calcPr calcId="191029" fullCalcOnLoad="1"/></workbook>' % (MAIN, REL),
      'xl/styles.xml': HEAD + '<styleSheet xmlns="%s"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>' % MAIN,
      'xl/worksheets/sheet1.xml': sheet(ans, (58, 8, 78, 44, 52, 18, 22, 16, 26), 4), 'xl/worksheets/sheet2.xml': sheet(cells, (16, 12, 12, 14, 14, 14, 9, 16, 14, 14, 12, 12, 16, 16), 1)}
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for n in files: i = zipfile.ZipInfo(n, (2026, 1, 1, 0, 0, 0)); i.compress_type = zipfile.ZIP_DEFLATED; i.external_attr = 0o644 << 16; z.writestr(i, files[n])
    return len(tests), sum(t['says'] is True for t in tests), sum(t['says'] is False for t in tests), sum(t['says'] is None for t in tests)

if __name__ == '__main__':
    os.makedirs(sys.argv[1], exist_ok=True)
    for name, tests in (('same-result', TESTS), ('same-result-own-column', OWN)):
        p = os.path.join(sys.argv[1], name + '.xlsx'); n = write(p, tests); print('%-28s %6d bytes, %2d tests: our model says %d the same, %d different, %d not known' % ((name, os.path.getsize(p)) + n))
        if '--list' in sys.argv:
            for i, t in enumerate(tests, 1): print('%3d  %-4s %-9s %s' % (i, t['check'], {True: 'same', False: 'DIFFERENT', None: '?'}[t['says']], t['words']), '' if not t['model'] or t['says'] else '   %s' % next(('%r -> %r' % p for p in zip(*t['model']) if not M.near(*p)), ''))
