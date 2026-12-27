"""The slow second counter. It reads a workbook with the standard library, writes down every single cell that every single formula touches,
and follows the dependencies cell by cell. No formula of the fast engine is used here: only sets and loops.

    python3 -I slow.py ENGINE FOLDER [number of workbooks] [first seed]

Random workbooks are made, both counters are asked, and every number that differs is shown."""
import json, os, random, re, subprocess, sys, zipfile
import xml.etree.ElementTree as ET
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from borders import crossed
from xlsx import Book, F, Sheet, letters, name

NS = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'
LAST_ROW, LAST_COL = 1048576, 16384
READS = {'SUM', 'MAX', 'MIN', 'AVERAGE', 'COUNT', 'COUNTA', 'SUBTOTAL', 'PRODUCT'}
VOLATILE = {'TODAY', 'NOW', 'RAND', 'RANDBETWEEN'}


def col(s):
    n = 0
    for c in s:
        n = n * 26 + ord(c) - 64
    return n


# ---- the file ---------------------------------------------------------------------------------------------------------------------
class Slow:
    def __init__(self, path):
        z = zipfile.ZipFile(path)
        texts = [''.join(t.text or '' for t in si.iter(NS + 't')) for si in ET.fromstring(z.read('xl/sharedStrings.xml'))] if 'xl/sharedStrings.xml' in z.namelist() else []
        wb = ET.fromstring(z.read('xl/workbook.xml'))
        self.sheets = [s.get('name') for s in wb.find(NS + 'sheets')]
        self.names = {}
        for d in wb.iter(NS + 'definedName'):
            self.names[(d.get('name').lower(), int(d.get('localSheetId')) if d.get('localSheetId') else None)] = d.text
        self.value, self.formula, self.empty = {}, {}, set()
        for i in range(len(self.sheets)):
            shared = {}
            for c in ET.fromstring(z.read('xl/worksheets/sheet%d.xml' % (i + 1))).iter(NS + 'c'):
                a, r = re.match(r'([A-Z]+)(\d+)$', c.get('r')).groups()
                key = (i, col(a), int(r))
                f, v = c.find(NS + 'f'), c.find(NS + 'v')
                if f is not None:
                    text = f.text
                    if f.get('t') == 'shared':
                        if text:
                            shared[f.get('si')] = (key, text)
                        (at, text) = shared[f.get('si')]
                        text = shift(text, key[1] - at[1], key[2] - at[2])
                    self.formula[key] = text
                if v is not None:
                    self.value[key] = texts[int(v.text)] if c.get('t') == 's' else float(v.text) if c.get('t') in (None, 'n') else v.text
                elif f is None:
                    self.empty.add(key)
        self.used = {}
        self.filled = set(self.value) | set(self.formula)
        for (s, c, r) in self.filled | self.empty:
            a, b = self.used.get(s, (0, 0))
            self.used[s] = (max(a, c), max(b, r))
        self.trees = {k: Parser(t).whole() for k, t in self.formula.items()}

    # ---- what a formula touches ---------------------------------------------------------------------------------------------------
    def cells(self, area, here):
        """All places of an area inside the used range, as a list, and the size of the whole area"""
        sheets, (c0, fc0, r0, fr0), (c1, fc1, r1, fr1) = area
        where = [here[0]] if sheets is None else [self.sheets.index(sheets)]
        out = []
        c0, c1, r0, r1 = min(c0, c1), max(c0, c1), min(r0, r1), max(r0, r1)
        for s in where:
            uc, ur = self.used.get(s, (0, 0))
            out += [(s, c, r) for r in range(r0, min(r1, ur) + 1) for c in range(c0, min(c1, uc) + 1)]
        return out, (c1 - c0 + 1) * (r1 - r0 + 1) * len(where)

    def resolve(self, n, here):
        """A name becomes what it stands for. Its own references are as seen from cell A1."""
        if n[0] == 'name':
            text = self.names.get((n[1].lower(), here[0]), self.names.get((n[1].lower(), None)))
            return Parser(shift(text, here[1] - 1, here[2] - 1)).whole()
        return n

    def count(self, n, here, out):
        """out: [least, most, true]. `true` is what a program without an index reads, with the values in the file."""
        n = self.resolve(n, here)
        kind = n[0]

        def add(lo, hi, true):
            out[0] += lo
            out[1] += hi
            out[2] += true

        def one(x):
            """a single value: the same rule as for a big area. At least the cells that hold something, at most all cells inside the used range"""
            x = self.resolve(x, here)
            if x[0] == 'area':
                cells, filled, _ = area(x)
                add(len(filled[:1]), len(cells[:1]), len(filled[:1]))
            else:
                self.count(x, here, out)

        def area(x):
            x = self.resolve(x, here)
            cells, size = self.cells(x[1], here)
            return cells, [c for c in cells if c in self.filled], size

        if kind == 'two':
            one(n[2])
            one(n[3])
        elif kind == 'area':
            one(n)
        elif kind == 'call':
            f, args = n[1], n[2]
            if f in READS:
                for i, a in enumerate(args):
                    a = self.resolve(a, here)
                    if a[0] == 'area' and not (f == 'SUBTOTAL' and i == 0):
                        cells, filled, size = area(a)
                        add(len(filled), len(cells), len(filled))
                    else:
                        one(a)
            elif f in ('COUNTIF', 'COUNTIFS', 'SUMIFS', 'AVERAGEIFS', 'SUMIF'):
                pairs = {'COUNTIF': [(0, 1)], 'COUNTIFS': [(i, i + 1) for i in range(0, len(args), 2)], 'SUMIF': [(0, 1)]}.get(f, [(i, i + 1) for i in range(1, len(args), 2)])
                values = {'SUMIFS': 0, 'AVERAGEIFS': 0, 'SUMIF': 2}.get(f)
                fits = None
                for a, k in pairs:
                    cells, filled, _ = area(args[a])
                    one(args[k])
                    add(len(filled), len(cells), len(filled))
                    want = self.known(args[k], here)
                    ok = [i for i, c in enumerate(cells) if self.value.get(c) == want]
                    fits = set(ok) if fits is None else fits & set(ok)
                if values is not None:
                    cells, filled, _ = area(args[values])
                    add(0, len(cells), len([i for i in fits if i < len(cells)]))
            elif f in ('VLOOKUP', 'MATCH'):
                one(args[0])
                cells, filled, _ = area(args[1])
                if f == 'VLOOKUP':
                    first = min(c for _, c, _ in cells) if cells else 0
                    cells = [c for c in cells if c[1] == first]
                want = self.known(args[0], here)
                until = next((i + 1 for i, c in enumerate(cells) if self.value.get(c) == want), len(cells))
                full = [c for c in cells if c in self.filled]
                add(min(1, len(full)), len(cells), until)
                if f == 'VLOOKUP':
                    add(0, 1, 1)
            elif f == 'SUMPRODUCT':
                self.array(args[0], here, add)
            elif f == 'IF':
                one(args[0])
                yes = self.true(args[0], here)
                for i, a in enumerate(args[1:]):
                    part = [0, 0, 0]
                    self.count(self.resolve(a, here), here, part)
                    add(0, part[1], part[2] if (i == 0) == yes else 0)
            else:
                for a in args:
                    one(a)

    def array(self, n, here, add):
        n = self.resolve(n, here)
        if n[0] == 'two':
            self.array(n[2], here, add)
            self.array(n[3], here, add)
        elif n[0] == 'area':
            cells, size = self.cells(n[1], here)
            filled = len([c for c in cells if c in self.filled])
            add(filled, len(cells), filled)

    def known(self, n, here):
        n = self.resolve(n, here)
        if n[0] == 'area':
            return self.value.get(self.cells(n[1], here)[0][0] if self.cells(n[1], here)[0] else None, '')
        return n[1]

    def true(self, n, here):
        return n[0] == 'two' and n[1] == '>' and isinstance(self.known(n[2], here), float) and self.known(n[2], here) > self.known(n[3], here)

    # ---- who waits for whom ------------------------------------------------------------------------------------------------------
    def touches(self, n, here, sure=False):
        """Areas that a formula hangs on. sure: without the branches of IF, because nobody knows from the file which one is taken"""
        n = self.resolve(n, here)
        if n[0] == 'area':
            yield n[1]
        elif n[0] == 'two':
            yield from self.touches(n[2], here, sure)
            yield from self.touches(n[3], here, sure)
        elif n[0] == 'call':
            for a in n[2][:1] if sure and n[1] == 'IF' else n[2]:
                yield from self.touches(a, here, sure)

    def graph(self):
        self.before, self.surely = {}, {}
        for k, t in self.trees.items():
            for sure, to in ((False, self.before), (True, self.surely)):
                to[k] = set()
                for area in self.touches(t, k, sure):
                    to[k] |= {c for c in self.cells(area, k)[0] if c in self.formula}
        self.after = {k: set() for k in self.formula}
        for k, b in self.before.items():
            for x in b:
                self.after[x].add(k)

    def spread(self, start):
        seen, todo = set(start), list(start)
        while todo:
            for x in self.after[todo.pop()]:
                if x not in seen:
                    seen.add(x)
                    todo.append(x)
        return seen

    def volatile(self, n, here):
        n = self.resolve(n, here)
        return (n[0] == 'call' and (n[1] in VOLATILE or any(self.volatile(a, here) for a in n[2]))) or (n[0] == 'two' and (self.volatile(n[2], here) or self.volatile(n[3], here)))

    def always(self):
        return self.spread([k for k, t in self.trees.items() if self.volatile(t, k)])

    def typed(self, cell):
        """Which formulas are calculated after typing into this cell?"""
        first = [k for k, t in self.trees.items() if any(cell in self.cells(a, k)[0] for a in self.touches(t, k))]
        return self.spread(first) | self.always()

    def chain(self, before):
        """The longest chain of formulas, or None when there is a circle"""
        length, busy = {}, set()
        for start in self.formula:
            todo = [(start, False)]
            while todo:
                k, done = todo.pop()
                if done:
                    length[k] = 1 + max([length[x] for x in before[k]], default=0)
                    busy.discard(k)
                elif k not in length:
                    if k in busy:
                        return None
                    busy.add(k)
                    todo.append((k, True))
                    for x in before[k]:
                        if x in busy and x not in length:
                            return None
                        todo.append((x, False))
        return max(length.values(), default=0)


# ---- formulas ---------------------------------------------------------------------------------------------------------------------
REF = r"(\$?)([A-Z]{1,3})(\$?)(\d+)"
TOKEN = re.compile(r"""\s*(?:(?P<text>"(?:[^"]|"")*")|(?P<sheet>(?:'(?:[^']|'')+'|[A-Za-z_][\w.]*)!)|(?P<cols>\$?[A-Z]{1,3}:\$?[A-Z]{1,3}(?![\w(]))|(?P<rows>\$?\d+:\$?\d+)|(?P<ref>\$?[A-Z]{1,3}\$?\d+(?![\w(.]))|"""
                   r"""(?P<func>[A-Z][A-Z0-9.]*)\(|(?P<num>\d+(?:\.\d+)?)|(?P<name>[A-Za-z_][\w.]*)|(?P<op><=|>=|<>|[-+*/&=<>(),:]))""")


def shift(text, dc, dr):
    """Moves the relative parts of all references, outside of texts"""
    out = []
    for part in re.split(r'("(?:[^"]|"")*"|\'(?:[^\']|\'\')+\'!)', text):
        if part[:1] in ('"', "'"):
            out.append(part)
            continue
        part = re.sub(r"(?<![\w.$])" + REF + r"(?![\w(.])", lambda m: '%s%s%s%d' % (m[1], m[2] if m[1] else letters((col(m[2]) + dc - 1) % LAST_COL + 1), m[3], int(m[4]) if m[3] else (int(m[4]) + dr - 1) % LAST_ROW + 1), part)
        part = re.sub(r"(?<![\w.$])(\$?)([A-Z]{1,3}):(\$?)([A-Z]{1,3})(?![\w(.])", lambda m: '%s%s:%s%s' % (m[1], m[2] if m[1] else letters(col(m[2]) + dc), m[3], m[4] if m[3] else letters(col(m[4]) + dc)), part)
        part = re.sub(r"(?<![\w.$:])(\$?)(\d+):(\$?)(\d+)(?![\w(.])", lambda m: '%s%d:%s%d' % (m[1], int(m[2]) + (0 if m[1] else dr), m[3], int(m[4]) + (0 if m[3] else dr)), part)
        out.append(part)
    return ''.join(out)


class Parser:
    ORDER = [('=', '<', '>', '<=', '>=', '<>'), ('&',), ('+', '-'), ('*', '/')]

    def __init__(self, text):
        self.t, i = [], 0
        while i < len(text):
            m = TOKEN.match(text, i)
            assert m, 'cannot read %r at %d' % (text, i)
            self.t.append((m.lastgroup, m.group(m.lastgroup)))
            i = m.end()
        self.i = 0

    def peek(self):
        return self.t[self.i] if self.i < len(self.t) else (None, None)

    def whole(self):
        n = self.level(0)
        assert self.i == len(self.t), self.t
        return n

    def level(self, k):
        if k == len(self.ORDER):
            return self.atom()
        n = self.level(k + 1)
        while self.peek()[0] == 'op' and self.peek()[1] in self.ORDER[k]:
            o = self.peek()[1]
            self.i += 1
            n = ('two', o, n, self.level(k + 1))
        return n

    def ref(self, sheet):
        kind, s = self.peek()
        self.i += 1
        if kind == 'cols':
            a, b = s.split(':')
            return ('area', (sheet, (col(a.strip('$')), a[0] == '$', 1, True), (col(b.strip('$')), b[0] == '$', LAST_ROW, True)))
        if kind == 'rows':
            a, b = s.split(':')
            return ('area', (sheet, (1, True, int(a.strip('$')), a[0] == '$'), (LAST_COL, True, int(b.strip('$')), b[0] == '$')))
        end = lambda s: (lambda m: (col(m[2]), bool(m[1]), int(m[4]), bool(m[3])))(re.fullmatch(REF, s))
        a = b = end(s)
        if self.peek() == ('op', ':'):
            self.i += 1
            b = end(self.peek()[1])
            self.i += 1
        return ('area', (sheet, a, b))

    def atom(self):
        kind, s = self.peek()
        if kind == 'sheet':
            self.i += 1
            s = s[:-1]
            return self.ref(s[1:-1].replace("''", "'") if s[0] == "'" else s)
        if kind in ('ref', 'cols', 'rows'):
            return self.ref(None)
        self.i += 1
        if kind == 'num':
            return ('num', float(s))
        if kind == 'text':
            return ('text', s[1:-1].replace('""', '"'))
        if kind == 'name':
            return ('num', float(s == 'TRUE')) if s in ('TRUE', 'FALSE') else ('name', s)
        if kind == 'func':
            args = []
            while self.peek() != ('op', ')'):
                args.append(self.level(0))
                if self.peek() == ('op', ','):
                    self.i += 1
            self.i += 1
            return ('call', s, args)
        if s == '(':
            n = self.level(0)
            self.i += 1
            return n
        if s in '+-':
            return ('two', '-', ('num', 0.0), self.atom())
        raise AssertionError((kind, s))


# ---- random workbooks ---------------------------------------------------------------------------------------------------------------
def make(seed):
    q = random.Random(seed)
    old = q.random() < 0.6
    titles = q.sample(['Data', 'Orders 2026', "Ali's list", 'التقرير', 'P1', 'Sum'], q.randint(1, 4))
    names, book, defined = '', [], {}
    size = [(q.randint(3, 6), q.randint(5, 40)) for _ in titles]
    for i, t in enumerate(titles):
        s = Sheet(t)
        cols, rows = size[i]
        for c in range(1, cols + 1):
            text = q.random() < 0.4
            for r in range(1, rows + 1):
                if q.random() < 0.88:
                    s.put(c, r, 'K-%02d x' % q.randint(1, 25) if text else q.randint(1, 60))
                elif q.random() < 0.5:
                    s.put(c, r, None, 1)
        if q.random() < 0.2:
            for r in range(rows + 1, rows + q.randint(2, 8)):
                s.put(1, r, None, 1)
        book.append(s)

    def quoted(i):
        t = titles[i]
        return ("'%s'!" % t.replace("'", "''")) if not re.fullmatch(r'[A-Za-z]+', t) or q.random() < 0.3 else t + '!'

    def area(here, row, one=False, tall=False):
        """An area, written for the first row of a column of formulas"""
        i = q.randrange(len(titles))
        pre = '' if i == here and q.random() < 0.9 else quoted(i)
        cols, rows = size[i]
        c0, c1 = sorted((q.randint(1, cols), q.randint(1, cols)))
        d = lambda: q.choice(['', '$'])
        if one:
            return '%s%s%s%s%d' % (pre, d(), letters(c0), d(), max(1, min(rows, row + q.randint(-2, 2))))
        c1 = c0 if tall else c1
        k = q.random()
        if k < 0.2:
            return '%s%s%s:%s%s' % (pre, d(), letters(c0), d(), letters(c1))
        if k < 0.28 and not tall and i != here:
            r0 = q.randint(1, rows)
            return '%s%s%d:%s%d' % (pre, d(), r0, d(), r0 + q.randint(0, 3))
        r0, r1 = sorted((q.randint(1, rows), q.randint(1, rows + 5)))
        if q.random() < 0.6:
            return '%s$%s$%d:$%s$%d' % (pre, letters(c0), r0, letters(c1), r1)
        return '%s%s%s%s%d:%s%s%s%d' % (pre, d(), letters(c0), d(), r0, d(), letters(c1), d(), r1)

    def value(here, row, deep=0):
        k = q.random()
        if k < 0.45:
            return area(here, row, one=True)
        if k < 0.6:
            return str(q.randint(1, 60))
        if k < 0.68:
            return q.choice(['TODAY()', 'NOW()', 'RAND()']) if q.random() < 0.5 else '"K-%02d x"' % q.randint(1, 25)
        if defined and k < 0.75:
            return 'SUM(%s)' % q.choice(list(defined))
        return term(here, row, deep + 1) if deep < 2 else '7'

    def term(here, row, deep=0):
        k = q.randrange(9)
        if k == 0:
            return '%s(%s)' % (q.choice(['SUM', 'MAX', 'MIN', 'AVERAGE', 'COUNT', 'COUNTA']), area(here, row))
        if k == 1:
            return '%s%s%s' % (value(here, row, deep), q.choice('+-*'), value(here, row, deep))
        if k == 2:
            return 'COUNTIF(%s,%s)' % (area(here, row, tall=True), area(here, row, one=True))
        if k == 3:
            i = q.randrange(len(titles))
            cols, rows = size[i]
            r0, r1 = sorted((q.randint(1, rows), q.randint(1, rows)))
            a = lambda: '%s$%s$%d:$%s$%d' % (quoted(i), *(lambda c: (letters(c), r0, letters(c), r1))(q.randint(1, cols)))
            return 'SUMIFS(%s,%s,%s%s)' % (a(), a(), area(here, row, one=True), ',%s,%s' % (a(), area(here, row, one=True)) if q.random() < 0.4 else '')
        if k == 4:
            return 'VLOOKUP(%s,%s,1,FALSE)' % (area(here, row, one=True), area(here, row))
        if k == 5:
            return 'MATCH(%s,%s,0)' % (area(here, row, one=True), area(here, row, tall=True))
        if k == 6:
            return 'IF(%s>%d,%s,%s)' % (area(here, row, one=True), q.randint(5, 50), value(here, row, 2), value(here, row, deep))
        if k == 7:
            i = q.randrange(len(titles))
            cols, rows = size[i]
            r0, r1 = sorted((q.randint(1, rows), q.randint(1, rows)))
            r1 += r0 == r1
            a = lambda: '%s$%s$%d:$%s$%d' % (quoted(i), *(lambda c: (letters(c), r0, letters(c), r1))(q.randint(1, cols)))
            return 'SUMPRODUCT((%s=%s)*%s)' % (a(), area(here, row, one=True), a())
        return 'SUM(%s,%s)' % (area(here, row), area(here, row, one=True))

    if q.random() < 0.5:
        i = q.randrange(len(titles))
        defined['Amounts'] = '%s$A$1:$B$%d' % (quoted(i), size[i][1])
        names += name('Amounts', defined['Amounts'])
    for i, s in enumerate(book):
        cols, rows = size[i]
        c = cols + 1
        for _ in range(q.randint(1, 3)):
            r0 = q.randint(1, 5)
            r1 = r0 + q.randint(0, rows)
            text = term(i, r0)
            if q.random() < 0.5:
                s.shared(c, r0, r1, text, c) if isinstance(c, str) else shared(s, c, r0, r1, text)
            else:
                for r in range(r0, r1 + 1):
                    s.put(c, r, F(shift(text, 0, r - r0), 0))
            if q.random() < 0.2:
                other = term(i, r0)
                for r in range(r0, r1 + 1, 3):
                    if not (isinstance(s.rows.get(r, {}).get(c, (0,))[0], F) and s.rows[r][c][0].text is None) and 'ref=' not in getattr(s.rows[r][c][0], 'attrs', ''):
                        s.put(c, r, F(shift(other, 0, r - r0), 0))
            size[i] = (c, max(rows, r1))
            c += 1
        if q.random() < 0.5:
            # a column in which every cell waits for the one above it, or for all of them
            r0 = q.randint(2, 4)
            r1 = r0 + q.randint(3, rows)
            up = '%s%d' % (letters(c), r0 - 1)
            text = q.choice(['%s+%s' % (up, value(i, r0, 2)), 'SUM(%s$%d:%s)' % (letters(c), r0 - 1, up), 'IF(%s%d>30,%s,%s)' % (letters(1), r0, up, value(i, r0, 2)), 'MAX(%s,%s)' % (area(i, r0), up)])
            s.put(c, r0 - 1, q.randint(1, 9))
            for r in range(r0, r1 + 1):
                s.put(c, r, F(shift(text, 0, r - r0), 0))
            size[i] = (c, max(size[i][1], r1))
            c += 1
        if q.random() < 0.08:
            # a formula that asks for itself: surely, or only in a branch
            r0 = q.randint(2, 6)
            me = letters(c)
            text = q.choice(['SUM({0}1:{0}9)', 'IF(A{1}>30,{0}{1},7)', 'IF(A{1}>30,5,SUM({0}1:{0}9))', 'VLOOKUP(A{1},$A$1:{0}9,1,FALSE)', 'IF({0}{1}>3,1,2)', 'COUNTIF($A:{0},A{1})', 'MAX(3:9)']).format(me, r0)
            s.put(c, r0, F(text, 0))
            size[i] = (c, max(size[i][1], r0))
    build = '<fileVersion appName="xl" lastEdited="%s" lowestEdited="4" rupBuild="%s"/>' % (('5', '9303') if old else ('7', '29029'))
    return Book(*book, names=names, build=build), old


def shared(s, c, r0, r1, text):
    s.shared(letters(c), r0, r1, text, c)


def main():
    engine, folder = sys.argv[1], sys.argv[2]
    n, first = int(sys.argv[3]) if len(sys.argv) > 3 else 100, int(sys.argv[4]) if len(sys.argv) > 4 else 1
    os.makedirs(folder, exist_ok=True)
    bad = compared = formulas = circles = longest = moving = typed = untils = 0
    for seed in range(first, first + n):
        book, old = make(seed)
        path = os.path.join(folder, 'random-%d.xlsx' % seed)
        book.save(path)
        slow = Slow(path)
        slow.graph()
        formulas += len(slow.formula)
        # every second one with narrow prices: then a mistake in the prices cannot hide between far borders
        more = ['--prices', os.path.join(HERE, 'narrow-prices.tsv')] if seed % 2 else []
        p = subprocess.run([engine, path, '--json', '--show', 'formulas', *more], capture_output=True, timeout=30)
        r = json.loads(p.stdout)
        wrong = []
        if 'columns' not in r:
            wrong.append(str(r))
        else:
            mine = {}
            for k, t in slow.trees.items():
                out = [0, 0, 0]
                slow.count(t, k, out)
                m = mine.setdefault((k[0] + 1, k[1]), [0, 0, 0, 0])
                for i in range(3):
                    m[i] += out[i]
                m[3] += 1
            seen = 0
            for c in r['columns']:
                a, b = col(c['column']), col(c['to_column'])
                want = [sum(x) for x in zip(*[mine[(c['sheet'], x)] for x in range(a, b + 1)])]
                lo, hi = c['cells_read']['least'], c['cells_read']['most']
                seen += c['formulas']
                compared += 4
                if c['formulas'] != want[3]:
                    wrong.append('%s formulas %s, slow %s' % (c['id'], c['formulas'], want[3]))
                if round(hi) != want[1]:
                    wrong.append('%s most %s, slow %s  %s' % (c['id'], hi, want[1], c['formula']['text']))
                untils += 'cells_until_found' in c
                # The searches and the indexes make "least" smaller; the number that is really read must lie in between.
                if not lo - 0.5 <= want[2] <= hi + 0.5:
                    wrong.append('%s true %s is not between %s and %s  %s' % (c['id'], want[2], lo, hi, c['formula']['text']))
                if old and 'cells_until_found' not in c and round(lo) != want[0] :
                    wrong.append('%s least %s, slow %s  %s' % (c['id'], lo, want[0], c['formula']['text']))
            compared += 1
            if crossed(r):
                wrong.append('borders ' + crossed(r))
            compared += 3
            if seen != len(slow.formula) or r['file']['formulas'] != len(slow.formula):
                wrong.append('formulas %s, slow %s' % (r['file']['formulas'], len(slow.formula)))
            reads = {}
            for k, t in slow.trees.items():
                for on in {slow.sheets.index(x[0]) for x in slow.touches(t, k) if x[0] is not None} - {k[0]}:
                    reads[(on + 1, k[0] + 1)] = reads.get((on + 1, k[0] + 1), 0) + 1
            compared += 1
            if reads != {(x['sheet'], y['sheet']): y['formulas'] for x in r['sheets'] for y in x['read_by']}:
                wrong.append('sheets that read each other %s, slow %s' % ([x['read_by'] for x in r['sheets']], reads))
            chain = slow.chain(slow.before)
            if chain is None:
                circles += 1
                # A circle through a branch of IF is only possible, not sure: the engine must not accuse anybody of it.
                sure = slow.chain(slow.surely) is None
                if bool(r['order_of_calculation']['circles']) != sure:
                    wrong.append('circles %s, slow %s' % (r['order_of_calculation']['circles'], sure))
            else:
                if r['order_of_calculation']['longest_chain'] != chain or r['order_of_calculation']['circles']:
                    wrong.append('chain %s, slow %s' % (r['order_of_calculation'], chain))
                again = len(slow.always())
                longest, moving = max(longest, chain), moving + (again > 0)
                if r['answer']['after_every_change']['formulas'] != again:
                    wrong.append('again %s, slow %s' % (r['answer']['after_every_change']['formulas'], again))
                # who starts it, and who hangs on whom
                blocks = {c['id']: c for c in r['columns']}
                place = {}
                for i, c in blocks.items():
                    for x in range(col(c['column']), col(c['to_column']) + 1):
                        place[(c['sheet'] - 1, x)] = i
                from_ = {}
                for k, t in slow.trees.items():
                    if slow.volatile(t, k):
                        from_.setdefault(place[k[:2]], []).append(k)
                hangs = {}
                for i, ks in from_.items():
                    reach = slow.spread(ks)
                    for k in reach:
                        hangs.setdefault(place[k[:2]], set()).add(i)
                    x = [x for x in r['answer']['after_every_change']['starts'] if x['column'] == i]
                    compared += 1
                    if not x or blocks[i]['column'] == blocks[i]['to_column'] and x[0]['formulas'] != len(reach):
                        wrong.append('%s starts %s, slow %d' % (i, x, len(reach)))
                for i, c in blocks.items():
                    compared += 1
                    if set(c['after_every_change']['hangs_on']) != hangs.get(i, set()):
                        wrong.append('%s hangs on %s, slow %s' % (i, c['after_every_change']['hangs_on'], hangs.get(i)))
                for t in r['typing']:
                    s, c = t['into'].split('!')
                    for place in t['places']:
                        compared += 1
                        typed += 1
                        k = len(slow.typed((int(s) - 1, col(c), place['row'])))
                        if place['formulas'] != k:
                            wrong.append('typing into %s%d: %s, slow %s' % (t['into'], place['row'], place['formulas'], k))
        if wrong:
            bad += 1
            if bad <= 12:
                print('seed %d (%s): %s' % (seed, 'old' if old else 'new', '\n    '.join(wrong[:5])))
        else:
            os.remove(path)
    print('%d random workbooks with %d formulas: %d with a circle, %d with formulas that are always calculated, longest chain %d, %d places to type' % (n, formulas, circles, moving, longest, typed))
    print('%d numbers compared, %d workbooks do not agree' % (compared, bad))
    sys.exit(bad > 0)


if __name__ == '__main__':
    main()
