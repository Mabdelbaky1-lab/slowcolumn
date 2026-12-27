"""Which colour rules are copies, and which names are dead: the page says "only 3 of them different" and "nothing that works today needs them".
   python3 -I copies.py ENGINE FOLDER"""
import json, os, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from xlsx import Book, Sheet, name
engine, folder = sys.argv[1:3]
os.makedirs(folder, exist_ok=True)
def rule(r, more='dxfId="0"', kind='expression', inside=None):
    return '<conditionalFormatting sqref="A%d:C%d"><cfRule type="%s" %s priority="%d">%s</cfRule></conditionalFormatting>' % (r, r, kind, more, r, '<formula>$A%d&gt;100</formula>' % r if inside is None else inside)
def ask(book):
    p = os.path.join(folder, 'copies.xlsx'); book.save(p)
    return {f['id']: f for f in json.loads(subprocess.run([engine, p, '--json'], capture_output=True).stdout)['findings']}
def sheet(rules):
    s = Sheet('Tasks').put('A', 1, 'x'); s.after = ''.join(rules); return Book(s)
bad = 0
bar = '<dataBar><cfvo type="min"/><cfvo type="max"/><color rgb="FF%06X"/></dataBar>'
for words, rules, want in (('all alike', [rule(r) for r in range(1, 2001)], (2000, 1)), ('two colours', [rule(r, 'dxfId="%d"' % (r % 2)) for r in range(1, 2001)], (2000, 2)), ('one that stops', [rule(r, 'dxfId="0" stopIfTrue="%d"' % (r == 7)) for r in range(1, 2001)], (2000, 2)),
                          ('every rule another colour', [rule(r, 'dxfId="%d"' % r) for r in range(1, 2001)], None), ('two operators', [rule(r, 'dxfId="0" operator="%s"' % ('lessThan' if r % 2 else 'greaterThan'), 'cellIs', '<formula>5</formula>') for r in range(1, 2001)], (2000, 2)),
                          ('bars, whose colours nobody has compared', [rule(r, '', 'dataBar', bar % r) for r in range(1, 2001)], None)):
    f = ask(sheet(rules)).get('copied_colour_rules'); have = f and (f['count'], f['different']); bad += have != want
    print('%-4s %-42s %s' % ('ok' if have == want else 'BAD', words, have))
for words, text, want in (('lost places', "'Old plan'!#REF!", 1200), ('a lost place in another file', '[3]Data!#REF!', 1200), ('a function that can still work', 'IFERROR(Data!#REF!,Tasks!$A$1)', None), ('two places, one of them lost', 'Tasks!$A$1,Tasks!#REF!', None), ('a good name', 'Tasks!$A$1', None)):
    f = ask(Book(Sheet('Tasks').put('A', 1, 'x'), names=''.join(name('N%d' % i, text) for i in range(1200)))).get('dead_names'); have = f and f['count']; bad += have != want
    print('%-4s %-42s %s' % ('ok' if have == want else 'BAD', words, have))
print(bad, 'wrong'); sys.exit(bad > 0)
