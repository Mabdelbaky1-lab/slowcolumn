"""Twelve workbooks of somebody who has not built this tool: whole columns, a table, another sheet, TODAY high up in a chain, a million empty rows, an error in every cell and so on.
The honest answer was written down before the engine was asked. The answers to six of them were not honest then. Each fault has its line here.

    python3 -I stranger.py ENGINE FOLDER

The prices are the ones that are built in. `about` is the time on the computer of the measurement: there Excel read every cell for SUMIFS and COUNTIF, whatever Microsoft says about Windows."""
import json, os, random, re, subprocess, sys
from collections import Counter
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from schema import SCHEMA, fits
from xlsx import Book, F, MAIN, REL, Sheet, letters
engine, folder = sys.argv[1:3]
os.makedirs(folder, exist_ok=True)
MADE = []


def book(name, honest, b):
    """`honest`: what a person who made the file would say about it"""
    path = os.path.join(folder, name + '.xlsx')
    b.save(path)
    MADE.append((name, honest, path))


# ---- the workbooks -----------------------------------------------------------------------------------------------------------------------
R = random.Random(28)
def head(s, *names):
    for i, n in enumerate(names, 1): s.put(i, 1, n)
    return s
people = ['Al Noor Trading', 'Hadeel Stores', 'Rawabi Foods', 'Sahara Print', 'Najd Medical', 'Wadi Tools', 'Qimma Office', 'Basma Travel', 'Tuwaiq Steel', 'Diriyah Cafe']
cust = lambda i: '%s %d' % (people[i % 10], i // 10)

# 1 whole columns: accounts. C is a COUNTIF over its own whole column, 40,000 x 40,000. D points to a whole column with 12 filled cells. E is =SUM(B:B) share.
s = head(Sheet('Payments'), 'Voucher', 'Amount', 'Seen before?', 'Bank name', 'Share')
N = 40000
v = ['PV-%05d' % R.randrange(35000) for _ in range(N)]
from collections import Counter
cnt = Counter(v)
for i in range(N):
    r = i + 2
    s.put(1, r, v[i]).put(2, r, R.randrange(100, 90000)).put(3, r, F('COUNTIF(A:A,A%d)' % r, cnt[v[i]])).put(4, r, F('VLOOKUP(MOD(ROW(),12)+1,Banks!A:B,2,FALSE)', 'Bank'))
    if i < 50: s.put(5, r, F('B%d/SUM(B:B)' % r, 0.0001))
b = head(Sheet('Banks'), 'No', 'Name')
for i in range(12): b.put(1, i + 2, i + 1).put(2, i + 2, 'Bank %d' % (i + 1))
book('01-whole-columns', 'Payments!C (1.6 billion cells read, about 3.8 s on one core, 0.75 s on all of the Mac). The whole column is not the reason: empty rows cost nothing in COUNTIF. No new formula is known.', Book(s, b))

# 2 a table with structured references
s = head(Sheet('Sales'), 'Date', 'Customer', 'Amount', 'VAT', 'Customer total', 'Balance')
N = 30000; bal = 0
am = [R.randrange(50, 9000) for _ in range(N)]; cu = [cust(R.randrange(400)) for _ in range(N)]
tot = Counter()
for a, c in zip(am, cu): tot[c] += a
for i in range(N):
    r = i + 2; bal += am[i]
    s.put(1, r, 46000 + i // 100).put(2, r, cu[i]).put(3, r, am[i]).put(4, r, F('tblSales[[#This Row],[Amount]]*0.15', am[i] * .15)).put(5, r, F('SUMIFS(tblSales[Amount],tblSales[Customer],tblSales[[#This Row],[Customer]])', tot[cu[i]])).put(6, r, F('SUM(INDEX(tblSales[Amount],1):tblSales[[#This Row],[Amount]])', bal))
s.after = '<tableParts count="1"><tablePart r:id="rIdT"/></tableParts>'
s.rels = ['<Relationship Id="rIdT" Type="%s/table" Target="../tables/table1.xml"/>' % REL]
s.parts = {'xl/tables/table1.xml': '<table xmlns="%s" id="1" name="tblSales" displayName="tblSales" ref="A1:F%d" totalsRowShown="0"><autoFilter ref="A1:F%d"/><tableColumns count="6">%s</tableColumns><tableStyleInfo name="TableStyleMedium2" showRowStripes="1"/></table>' % (MAIN, N + 1, N + 1, ''.join('<tableColumn id="%d" name="%s"/>' % (i, n) for i, n in enumerate(['Date', 'Customer', 'Amount', 'VAT', 'Customer total', 'Balance'], 1)))}
book('02-table', 'Sales!E: SUMIFS over the table, 30,000 x 2 x 30,000 = 1.8 billion cells, about 2.8 s on one core. F reads 0.45 billion cells (running total), about 0.7 s on one core. E first, F second.', Book(s))

# 3 SUMIFS that points to another sheet; the report beside it is small
j = head(Sheet('Journal 2026'), 'Account', 'Month', 'Debit', 'Credit')
N = 60000
for i in range(N):
    j.put(1, i + 2, 1000 + R.randrange(900)).put(2, i + 2, R.randrange(1, 13)).put(3, i + 2, R.randrange(9999)).put(4, i + 2, R.randrange(9999))
s = head(Sheet('Trial balance'), 'Account', *['M%d' % m for m in range(1, 13)], 'Year', 'Check')
for c in range(12): s.put(c + 2, 1, c + 1)
for i in range(900):
    r = i + 2; s.put(1, r, 1000 + i)
    for m in range(12):
        L = letters(m + 2); s.put(m + 2, r, F("SUMIFS('Journal 2026'!$C$2:$C$60001,'Journal 2026'!$A$2:$A$60001,$A%d,'Journal 2026'!$B$2:$B$60001,%s$1)" % (r, L), 1234))
    s.put(14, r, F('SUM(B%d:M%d)' % (r, r), 14808)).put(15, r, F('ROUND(N%d,2)=ROUND(SUM(B%d:M%d),2)' % (r, r, r), 1, t='b'))
book('03-other-sheet', "'Trial balance'!B:M together: 10,800 SUMIFS x 3 x 60,000 = 1.9 billion cells, 3 s on one core. Not the sheet Journal 2026, which has no formula. No single month.", Book(s, j))

# 4 a volatile cell high in a chain, and an innocent NOW() that nobody reads
p = Sheet('Settings').put(1, 1, 'Today').put(2, 1, F('TODAY()', 46384)).put(1, 2, 'Limit').put(2, 2, F('B1-Z1', 46354)).put(26, 1, 30).put(1, 5, 'Printed at').put(2, 5, F('NOW()', 46384.5))
s = head(Sheet('Invoices'), 'Customer', 'Date', 'Amount', 'Late', 'Open per customer')
N = 25000
for i in range(N):
    r = i + 2
    s.put(1, r, cust(R.randrange(700))).put(2, r, 46000 + R.randrange(380)).put(3, r, R.randrange(100, 5000)).put(4, r, F('IF(B%d<Settings!$B$2,C%d,0)' % (r, r), 100)).put(5, r, F('SUMIFS($D$2:$D$25001,$A$2:$A$25001,A%d)' % r, 5000))
book('04-today-on-top', 'Every change repeats Invoices!E (1.25 billion cells, 1.9 s on one core) through D, through Settings!B2, because of TODAY in Settings!B1. The NOW in Settings!B5 starts nothing. E is slow, D is not.', Book(s, p))

# 5 slow for a reason outside its formulas: 60,000 cell formats, 20,000 styles that came with copied sheets. Three small formulas
nst = 20000
st = ['<styleSheet xmlns="%s"><fonts count="1"><font/></fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders><cellStyleXfs count="%d">%s</cellStyleXfs><cellXfs count="60000">%s</cellXfs><cellStyles count="%d">%s</cellStyles></styleSheet>' % (MAIN, nst, '<xf/>' * nst, ''.join('<xf numFmtId="%d" xfId="%d"/>' % (i % 40, i % nst) for i in range(60000)), nst, ''.join('<cellStyle name="Normal %d 2" xfId="%d"/>' % (i, i) for i in range(nst)))]
s = head(Sheet('Budget'), 'Item', 'Plan', 'Real', 'Difference')
for i in range(300):
    s.put(1, i + 2, 'Item %d' % i).put(2, i + 2, 500 + i, style=1 + i * 199 % 59999).put(3, i + 2, 480 + i).put(4, i + 2, F('B%d-C%d' % (i + 2, i + 2), 20))
book('05-formats', 'Nothing slow in the formulas. 60,000 cell formats and 20,000 styles: such a file opens and copies slowly. Never "this file is not the reason" without a word about them.', Book(s, styles=st[0]))

# 6 healthy payroll
s = head(Sheet('Payroll'), 'No', 'Name', 'Department', 'Basic', 'Housing', 'GOSI', 'Net', 'Rank in company')
dep = head(Sheet('Departments'), 'Code', 'Name')
for i in range(15): dep.put(1, i + 2, 'D%02d' % i).put(2, i + 2, 'Department %d' % i)
for i in range(600):
    r = i + 2; bs = 4000 + R.randrange(9000)
    s.put(1, r, 7000 + i).put(2, r, 'Employee %d' % i).put(3, r, F('VLOOKUP("D%02d",Departments!$A$2:$B$16,2,FALSE)' % (i % 15), 'Department')).put(4, r, bs).put(5, r, F('D%d*25%%' % r, bs * .25)).put(6, r, F('ROUND((D%d+E%d)*9.75%%,2)' % (r, r), 500)).put(7, r, F('D%d+E%d-F%d' % (r, r, r), bs)).put(8, r, F('RANK(G%d,$G$2:$G$601)' % r, 5))
book('06-healthy', 'Nothing. 3,000 light formulas, a few milliseconds.', Book(s, dep))

# 7 a million empty formatted rows, and a small list with a COUNTIF
s = head(Sheet('Stock'), 'Item', 'Pieces', 'Double?')
for i in range(500): s.put(1, i + 2, 'Item %d' % (i % 480)).put(2, i + 2, i).put(3, i + 2, F('COUNTIF(A:A,A%d)>1' % (i + 2), 0, t='b'))
s.raw_rows = ''.join('<row r="%d" s="1" customFormat="1" ht="18" customHeight="1"><c r="A%d" s="1"/><c r="B%d" s="1"/></row>' % (r, r, r) for r in range(502, 1048577))
book('07-million-empty', 'The file is large because of a million empty rows with a colour. The formulas are quick: 500 x 500 filled cells. The COUNTIF is not blamed.', Book(s))

# 8 an error in every cell
s = head(Sheet('Prices'), 'Code', 'Old price', 'New price', 'Difference', 'Same difference')
N = 25000
for i in range(N):
    r = i + 2
    s.put(1, r, 'X-%05d' % i).put(2, r, R.randrange(10, 900)).put(3, r, F('VLOOKUP(A%d,List!$A$2:$B$5001,2,FALSE)' % r, '#N/A', t='e')).put(4, r, F('C%d-B%d' % (r, r), '#N/A', t='e')).put(5, r, F('SUMPRODUCT(($D$2:$D$25001=D%d)*$B$2:$B$25001)' % r, '#N/A', t='e'))
l = head(Sheet('List'), 'Code', 'Price')
for i in range(5000): l.put(1, i + 2, 'Y-%05d' % i).put(2, i + 2, i)
book('08-errors', 'Prices!E: SUMPRODUCT 25,000 x 25,000 = 0.6 billion pairs, 12 to 20 s on one core. The errors are not the reason. A SUMIFS in its place would give another result (SUMPRODUCT hands the error on), so none may be offered.', Book(s, l))

# 9 the fast work of an expert: sorted searches asked twice, one MATCH for many INDEX. 60,000 rows. Nothing is slow
s = head(Sheet('Orders'), 'Code', 'Row', 'Name', 'Price', 'Sorted price')
N = 60000; M = 20000
for i in range(N):
    r = i + 2; k = R.randrange(M)
    s.put(1, r, 100000 + k * 3).put(2, r, F('MATCH(A%d,Items!$A$2:$A$20001,0)' % r, k + 1)).put(3, r, F('INDEX(Items!$B$2:$B$20001,B%d)' % r, 'Name')).put(4, r, F('INDEX(Items!$C$2:$C$20001,B%d)' % r, k)).put(5, r, F('IF(VLOOKUP(A%d,Items!$A$2:$C$20001,1,TRUE)=A%d,VLOOKUP(A%d,Items!$A$2:$C$20001,3,TRUE),NA())' % (r, r, r), k))
it = head(Sheet('Items'), 'Code', 'Name', 'Price')
for i in range(M): it.put(1, i + 2, 100000 + i * 3).put(2, i + 2, 'Item %d' % i).put(3, i + 2, i)
book('09-expert', 'On the Mac all formulas together: E 60,000 x 2 x 2.2 us = 0.26 s on one core, B 40 ms with an index. Below a tenth of a second on all cores. Whoever saved it with a new Excel feels little. Nobody may be blamed as "sure".', Book(s, it))

# 10 new functions: LET, FILTER, LAMBDA
s = head(Sheet('Answer'), 'Customer', 'Best sale', 'Names')
d = head(Sheet('Data'), 'Customer', 'Amount')
N = 30000
for i in range(N): d.put(1, i + 2, cust(i % 900)).put(2, i + 2, R.randrange(9000))
for i in range(900):
    r = i + 2
    s.put(1, r, cust(i)).put(2, r, F('_xlfn.LET(_xlpm.x,_xlfn._xlws.FILTER(Data!$B$2:$B$30001,Data!$A$2:$A$30001=A%d),MAX(_xlpm.x))' % r, 8000, attrs='t="array" ref="B%d"' % r, cm=True)).put(3, r, F('_xlfn.TEXTJOIN(", ",TRUE,_xlfn.UNIQUE(_xlfn._xlws.FILTER(Data!$A$2:$A$30001,Data!$A$2:$A$30001=A%d)))' % r, cust(i), attrs='t="array" ref="C%d"' % r, cm=True))
book('10-new-functions', 'Answer!B and C, both alike: 900 x 30,000 comparisons each. FILTER and UNIQUE were never measured: the answer must say that these are estimates and must not choose between B and C as "sure".', Book(s, d, dynamic=True))

# 11 Arabic, from right to left: a long harmless formula beside a short slow one
s = head(Sheet('الموظفون'), 'الاسم', 'القسم', 'الراتب', 'الدرجة', 'تكرار')
s.before = '<sheetViews><sheetView rightToLeft="1" workbookViewId="0"/></sheetViews>'
names = ['محمد', 'عبدالله', 'نورة', 'سارة', 'فهد', 'ريم', 'خالد', 'منى', 'تركي', 'هند']
N = 35000
seen = Counter()
for i in range(N):
    r = i + 2; n = '%s %s %d' % (R.choice(names), R.choice(names), R.randrange(200)); seen[n] += 1; pay = R.randrange(4000, 30000)
    f = '"و"'
    for k in range(20): f = 'IF(C%d>%d,"%s",%s)' % (r, 4000 + k * 1200, 'درجة %d' % k, f)
    s.put(1, r, n).put(2, r, 'قسم %d' % (i % 9)).put(3, r, pay).put(4, r, F(f, 'درجة 3')).put(5, r, F('COUNTIF($A$2:A%d,A%d)' % (r, r), seen[n]))
book('11-arabic', 'الموظفون!E: COUNTIF that grows, 0.6 billion cells, about 6 s on one core. Not D with its 20 times IF.', Book(s))

# 12 two minutes after every click: a name with OFFSET, read by 60,000 SUMIFS
j = head(Sheet('Journal'), 'Date', 'Account', 'Text', 'Amount')
N = 60000
ac = [R.randrange(20000) for _ in range(N)]
for i in range(N): j.put(1, i + 2, 46000 + i // 200).put(2, i + 2, ac[i]).put(3, i + 2, 'Entry').put(4, i + 2, R.randrange(-5000, 5000))
s = head(Sheet('Accounts'), 'Account', 'Balance', 'Moves', 'State')
for i in range(20000):
    r = i + 2; s.put(1, r, i).put(2, r, F('SUMIFS(Amounts,AccountNos,A%d)' % r, 12)).put(3, r, F('COUNTIFS(AccountNos,A%d)' % r, 3)).put(4, r, F('IF(B%d<0,"check","")' % r, ''))
nm = '<definedName name="AccountNos">OFFSET(Journal!$B$2,0,0,COUNTA(Journal!$B:$B)-1,1)</definedName><definedName name="Amounts">OFFSET(Journal!$D$2,0,0,COUNTA(Journal!$B:$B)-1,1)</definedName>'
book('12-two-minutes', 'Every click repeats Accounts!B and C, because the names use OFFSET. B: 20,000 x (2 x 60,000 + 2 COUNTA) cells, C a bit less. Both must be named, or B before C as not sure. The word OFFSET has to come.', Book(s, j, names=nm))


# ---- what has to be said about them ------------------------------------------------------------------------------------------------------
bad = n = 0


def must(ok, what, more=''):
    global bad, n
    n += 1
    if not ok:
        bad += 1
        print('BAD  %s  %s' % (what, str(more)[:500]))


def ask(path, program):
    r = json.loads(subprocess.run([engine, path, '--json', '--show', 'formulas', '--cores', '10', '--program', program], capture_output=True).stdout)
    must(fits(r, SCHEMA) is None, os.path.basename(path) + ' has the form of the schema', fits(r, SCHEMA))
    return r


A = {name[:2]: {p: ask(path, p) for p in ('365', 'mac', '2016')} for name, _, path in MADE}
code = lambda r, view='calculate_everything': r['answer'][view]
keys = lambda x: [l for l in re.findall(r'"key": "([a-z.A-Z0-9]+)"', json.dumps(x))]
advice = lambda r, column: next((a for a in r['say']['advice'] if a.get('column') == column), {'title': {'key': ''}, 'why': []})
about = lambda r, column: next(c['seconds']['about'] for c in r['columns'] if c['id'] == column)
part = lambda r, column: about(r, column) / code(r)['seconds']['about']
near = lambda x, y: abs(x - y) <= .02 * max(x, y)
W = {k: v['365'] for k, v in A.items()}

# The time that is shown is the one that was measured, whichever Excel calculates the file. Before, the middle between "an index" and "no index" stood there: for SUMIFS and
# COUNTIF 60 to 100 times too little, and the harmless neighbour got the largest part of the picture
for k, column in (('01', '1!C'), ('02', '1!E'), ('03', '1!B'), ('04', '1!E')):
    for p in ('365', '2016'):
        must(near(about(A[k][p], column), about(A[k]['mac'], column)), '%s, %s: the time of %s is the measured one' % (k, p, column), (about(A[k][p], column), about(A[k]['mac'], column)))
        must(A[k][p]['prices']['state'] != 'estimate', '%s, %s: it rests on measured prices' % (k, p))
for p in A['01']:
    must(part(A['01'][p], '1!C') > .9 and code(A['01'][p])['columns'][0] == '1!C', '01, %s: C needs nearly all of the time, not the search in twelve rows' % p, code(A['01'][p]))
    must(code(A['02'][p])['columns'][0] == '1!E' and part(A['02'][p], '1!E') > .6, '02, %s: the SUMIFS stands before the running total' % p, code(A['02'][p]))
    must(code(A['03'][p])['columns'] == ['1!B'], '03, %s: the block of the twelve months, and nobody else' % p, code(A['03'][p]))
must(code(W['01'])['code'] == code(W['02'])['code'] == 'one_of_these', '01, 02: nobody has measured Windows, so there no column is named alone')
must(code(A['01']['2016'])['seconds']['least'] <= code(A['01']['mac'])['seconds']['least'] * 1.01, '01, 2016: "at least" is not more than what the Mac needs without an index', code(A['01']['2016']))
must('totals.why.cells' in keys(advice(W['03'], '1!B')) and 'count.rows' not in json.dumps(advice(W['03'], '1!B')), '03: 900 rows are not called 10,800 rows', advice(W['03'], '1!B')['why'])

# TODAY stands high up in the chain, and NOW beside it starts nothing
again = code(W['04'], 'after_every_change')
must(again['columns'] == ['1!E'], '04: E is repeated after every change', again)
must('again.why.name' in keys(advice(W['04'], '1!E')) and 'TODAY' in json.dumps(advice(W['04'], '1!E')), '04: the advice names TODAY', advice(W['04'], '1!E')['why'])
must('ans.again.time.maybe' in keys(W['04']['say']['then']), '04: "on a slow computer" stands with a number for it', keys(W['04']['say']['then']))

for k, first in (('05', 'ans.fine.rest'), ('06', 'ans.fine'), ('07', 'ans.empty'), ('09', 'ans.hardly')):
    must(W[k]['say']['first']['key'] == first and not W[k]['say']['marks'], '%s: no column is blamed, and it is said why' % k, (W[k]['say']['first'], W[k]['say']['marks']))
must('has.styles' in json.dumps(W['05']['say']['then']), '05: the styles are named')

must(code(W['08'])['columns'] == ['1!E'] and advice(W['08'], '1!E').get('offer', {}).get('is') == 'broken', '08: E, and no formula, because it would not hand on the errors', advice(W['08'], '1!E').get('offer'))

# FILTER depends on the row, and x is a name inside LET
must(sorted(code(W['10'])['columns']) == ['1!B', '1!C'] and W['10']['prices']['state'] == 'estimate', '10: nobody has measured FILTER, so both are named', code(W['10']))
must(not {'name.title.some', 'name.why'} & set(keys(W['10']['say'])), '10: x inside LET is not a name that hides something', keys(W['10']['say']['advice']))
must(all(a['offer']['is'] == 'none' for a in W['10']['say']['advice']), '10: nobody is told that all rows make the same list', [a['offer'] for a in W['10']['say']['advice']])

must(code(W['11'])['columns'] == ['1!E'] and part(W['11'], '1!E') > .95, '11: the short formula, not the long one beside it', code(W['11']))

# Two columns behind the same names. In the measured way they need nearly the same time
for p in A['12']:
    r = A['12'][p]
    must({'1!B', '1!C'} <= set(code(r, 'after_every_change')['columns']) and code(r, 'after_every_change')['felt'] != 'no', '12, %s: both are named' % p, code(r, 'after_every_change'))
    must(r['say']['first']['key'] == 'ans.again.block.pair', '12, %s: the first sentence says which two' % p, r['say']['first'])
    must('OFFSET' in json.dumps(r['say']['advice']), '12, %s: OFFSET is named' % p)
print('%d workbooks of a stranger, %d comparisons, %d wrong' % (len(MADE), n, bad))
sys.exit(bad > 0)
