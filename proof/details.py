"""Three small parts of the answer, with values that were worked out by hand: when the file was saved (`file.saved`), the number of a formula that stays the same when
the formula is copied (`formula.key`), and the different colour rules of each sheet (`colour_rules`).

    python3 -I details.py ENGINE FOLDER"""
import json, os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from schema import SCHEMA, fits
from xlsx import Book, F, MAIN, PKG, Sheet, esc
engine, folder = sys.argv[1:3]
os.makedirs(folder, exist_ok=True)
bad = n = 0


def ask(book, show='formulas'):
    p = os.path.join(folder, 'details.xlsx')
    book.save(p)
    r = json.loads(subprocess.run([engine, p, '--json', '--show', show], capture_output=True).stdout)
    e = fits(r, SCHEMA)
    if e:
        check('has the form of the schema', e, None)
    return r


def check(words, have, want):
    global bad, n
    n += 1
    bad += have != want
    print('%-4s %-62s %s' % ('ok' if have == want else 'BAD', words, have if have == want else '%r instead of %r' % (have, want)))


# ---- when it was saved -----------------------------------------------------------------------------------------------------------------
def core(inside):
    return ('<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/"><dc:creator>Somebody</dc:creator>'
            '<dcterms:created xsi:type="dcterms:W3CDTF">2001-02-03T04:05:06Z</dcterms:created>%s</cp:coreProperties>' % inside)


modified = lambda t: core('<dcterms:modified xsi:type="dcterms:W3CDTF">%s</dcterms:modified>' % t)
plain = lambda **more: Book(Sheet('One').put('A', 1, 'x'), **more)
for words, text, want in (('no such part', None, None), ('a time', modified('2026-12-27T10:00:00Z'), '2026-12-27T10:00:00Z'), ('the last day of a long year', modified('2024-02-29T23:59:59Z'), '2024-02-29T23:59:59Z'),
                          ('only when it was made', core(''), None), ('empty', modified(''), None), ('a word of a person', modified('Zqauthorqz'), None), ('a word behind the time', modified('2026-12-27T10:00:00Z Zq'), None),
                          ('a month that does not exist', modified('2026-13-27T10:00:00Z'), None), ('a day that does not exist', modified('2026-02-30T10:00:00Z'), None), ('hour 24', modified('2026-12-27T24:00:00Z'), None),
                          ('without the time of day', modified('2026-12-27'), None), ('another time zone', modified('2026-12-27T10:00:00+03:00'), None), ('written twice', modified('2026-12-27T10:00:00Z</dcterms:modified><dcterms:modified>2026-12-27T10:00:00Z'), None),
                          ('letters of another alphabet', modified('٢٠٢٦-12-27T10'), None), ('a part that breaks off', '<cp:coreProperties><dcterms:modified>2026-12-27T10:00:00Z</dcterms:modified', None)):
    for show in ('bare', 'formulas') if want else ('bare',):
        check('saved, %s: %s' % (show, words), ask(plain(parts={'docProps/core.xml': text} if text else {}), show)['file'].get('saved', 'is missing'), want)

# ---- the number of a formula -----------------------------------------------------------------------------------------------------------
key = lambda r, i=0: sorted(r['columns'], key=lambda c: c['id'])[i]['formula'].get('key')
def total(first=2, text='SUM($A$%d:A%d)', sheet='One', attrs=False, before=()):
    s = Sheet(sheet).put('B', first - 1, 'Total').fill('A', first, first + 50, lambda r: r)
    return Book(*before, s.fill('B', first, first + 50, lambda r: F(text % (2, r), 1, 't="array" ref="B%d"' % r if attrs else '')))
base = ask(total())
check('key: 16 signs', bool(re.fullmatch('[0-9a-f]{16}', key(base) or '')), True)
check('key: the same formula on another sheet with another name', key(ask(total(sheet='Two', before=[Sheet('First').put('A', 1, 1)]))) == key(base), True)
check('key: the column begins three rows lower', key(ask(total(first=5))) == key(base), True)
check('key: another fixed cell', key(ask(total(text='SUM($A$1%d:A%d)'))) == key(base), False)
check('key: another function', key(ask(total(text='MAX($A$%d:A%d)'))) == key(base), False)
check('key: as an array formula', key(ask(total(attrs=True))) == key(base), False)
for show in ('bare', 'names'):
    check('key: nothing with --show %s' % show, '"key"' in json.dumps([c for c in ask(total(), show)['columns']]), False)

# ---- the different colour rules --------------------------------------------------------------------------------------------------------
place = [0]
def rule(area, formula, kind='expression', more='dxfId="0"', inside=None):
    place[0] += 1
    f = ''.join('<formula>%s</formula>' % esc(x) for x in ([formula] if isinstance(formula, str) else formula))
    return '<conditionalFormatting sqref="%s"><cfRule type="%s" %s priority="%d">%s</cfRule></conditionalFormatting>' % (area, kind, more, place[0], f if inside is None else inside)
X14 = 'http://schemas.microsoft.com/office/spreadsheetml/2009/9/main'
def newer(rules):
    """The part of the file that newer versions write, for rules that look at another sheet. The area stands behind the rule."""
    return '<extLst><ext xmlns:x14="%s" uri="{78C0D931-6437-407d-A8EE-F0AAD7539E65}"><x14:conditionalFormattings>%s</x14:conditionalFormattings></ext></extLst>' % (X14, ''.join(
        '<x14:conditionalFormatting xmlns:xm="http://schemas.microsoft.com/office/excel/2006/main"><x14:cfRule type="expression" priority="%d" id="{0000-%d}"><xm:f>%s</xm:f><x14:dxf><fill><patternFill><bgColor rgb="%s"/></patternFill></fill></x14:dxf></x14:cfRule><xm:sqref>%s</xm:sqref></x14:conditionalFormatting>' % (i, i, esc(f), c, a)
        for i, (a, f, c) in enumerate(rules, 1)))
def rules(parts, show='formulas'):
    s = Sheet('Tasks').put('A', 1, 'x').put('E', 2001, 1)
    s.after = ''.join(parts) if isinstance(parts, list) else parts
    r = ask(Book(Sheet('First').put('A', 1, 1), s), show)
    r['copies'] = next((f['different'] for f in r['findings'] if f['id'] == 'copied_colour_rules'), None)
    return r
def short(r):
    return [(x['sheet'], x['count'], x['different_rules'], [(d['kind'], d['count'], d['formula'], d['area']) for d in x['different']]) for x in r.get('colour_rules', [])]
E = 'expression'
words = ('late', 'open', 'done')
copied = [rule('A%d:E%d' % (r, r), '$D%d="%s"' % (r, w), more='dxfId="%d"' % k) for r in range(2, 2002) for k, w in enumerate(words)]
check('rules: 6,000, three of them different', short(rules(copied)), [(2, 6000, 3, [(E, 2000, '=$D2="%s"' % w, 'A2:E2001') for w in words])])
check('rules: the repaired copy says the same', short(rules([rule('A2:E2001', '$D2="%s"' % w) for w in words])), [(2, 3, 3, [(E, 1, '=$D2="%s"' % w, 'A2:E2001') for w in words])])
check('rules: none', short(rules([])), [])
check('rules: nothing without formulas', ['colour_rules' in rules(copied[:9], s) for s in ('bare', 'names')], [False, False])
check('rules: the first copy stands in the middle', short(rules([rule('A%d:B%d' % (r, r), 'C%d>$C$1' % r) for r in [*range(50, 90), *range(2, 50)]])), [(2, 88, 1, [(E, 88, '=C2>$C$1', 'A2:B89')])])
check('rules: a hole between the copies', short(rules([rule('A%d:C%d' % (r, r), '$D%d>1' % r) for r in [*range(2, 11), *range(20, 31)]])), [(2, 20, 1, [(E, 20, '=$D2>1', 'A2:C10 A20:C30')])])
check('rules: scattered over too many places', short(rules([rule('A%d:C%d' % (r, r), '$D%d>1' % r) for r in range(2, 90, 2)])), [(2, 44, 1, [(E, 44, '=$D2>1', None)])])
check('rules: beside each other', short(rules([rule('A1:A5 B1:B5', 'A1>1'), rule('C1:C5', 'C1>1')])), [(2, 2, 1, [(E, 2, '=A1>1', 'A1:C5')])])
check('rules: they overlap', short(rules([rule('A1:C5', 'A1>1'), rule('A3:C9', 'A3>1')])), [(2, 2, 1, [(E, 2, '=A1>1', 'A1:C9')])])
check('rules: one cell', short(rules([rule('B7', 'B7>1')])), [(2, 1, 1, [(E, 1, '=B7>1', 'B7')])])
check('rules: whole columns', short(rules([rule('A1:C1048576', 'A1>1')])), [(2, 1, 1, [(E, 1, '=A1>1', 'A1:C1048576')])])
# From which cell such a formula counts, no page of Microsoft says: from the first one of the list or from the corner of all.
check('rules: the first area is not the corner', short(rules([rule('A9:A9 A2:A2', 'B9>1')])), [(2, 1, 1, [(E, 1, None, 'A2 A9')])])
check('rules: the same, but nothing in it moves', short(rules([rule('A9:A9 A2:A2', '$B$9>1')])), [(2, 1, 1, [(E, 1, '=$B$9>1', 'A2 A9')])])
check('rules: such ones are never called copies', short(rules([rule('A9:A9 A2:A2', 'B9>1'), rule('A5:A5', 'B5>1')]))[0][2], 2)
two = rules([rule('A1:A9', '5', 'cellIs', 'dxfId="0" operator="lessThan"'), rule('A1:A9', ('1', '$B$1'), 'cellIs', 'dxfId="0" operator="between"'), rule('B1:B9', 'NOT(ISERROR(SEARCH("x",B1)))', 'containsText', 'dxfId="1" operator="containsText" text="x"')])
check('rules: larger, smaller, between', [(d['kind'], d.get('operator'), d['formula'], d.get('formula_to')) for d in two['colour_rules'][0]['different']],
      [('cellIs', 'lessThan', '=5', None), ('cellIs', 'between', '=1', '=$B$1'), ('containsText', None, '=NOT(ISERROR(SEARCH("x",B1)))', None)])
check('rules: a bar has no formula', short(rules([rule('A1:A9', '', 'dataBar', '', '<dataBar><cfvo type="min"/><cfvo type="max"/><color rgb="FF00FF00"/></dataBar>')])), [(2, 1, 1, [('dataBar', 1, None, 'A1:A9')])])
many = rules([rule('A%d:C%d' % (r, r), '$D%d=%d' % (r, r % 25)) for r in range(2, 502)])
check('rules: at most 20 are listed, all are counted', [many['colour_rules'][0]['different_rules'], len(many['colour_rules'][0]['different']), many['copies']], [25, 20, 25])
late = rule('A1:A9', 'A1=1'), rule('A1:A9', 'A1=2')
check('rules: in the order in which they work', [d[2] for d in short(rules([late[1], late[0]]))[0][3]], ['=A1=1', '=A1=2'])
check('rules: two colours of the newer kind', [rules(newer([('A%d:C%d' % (r, r), 'First!$A$1>$D%d' % r, 'FF00000%d' % (r % 2)) for r in range(2, 402)]))[k] for k in ('copies',)], [2])
check('rules: the newer kind, copied', short(rules(newer([('A%d:C%d' % (r, r), 'First!$A$1>$D%d' % r, 'FF000001') for r in range(2, 402)]))), [(2, 400, 1, [(E, 400, '=First!$A$1>$D2', 'A2:C401')])])
check('rules: the newer kind, the same text in every row is not a copy', rules(newer([('A%d:C%d' % (r, r), 'First!$A$1>$D2', 'FF000001') for r in range(2, 402)]))['copies'], None)
print('%d comparisons, %d wrong' % (n, bad))
sys.exit(bad > 0)
