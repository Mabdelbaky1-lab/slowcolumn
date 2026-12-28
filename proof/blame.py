"""Workbooks that invite a wrong blame. Each one was thought out to make the engine accuse somebody innocent, or to be sure where nobody can be.

    python3 -I blame.py ENGINE FOLDER [name ...]

Each case gives back a workbook and a function that looks at four answers:
  now      the prices of today on real computers
  narrow   prices known within a factor of 1.5, on a computer that is 1,000 times slower
  wide     the prices of today on the slow computer
  old      like narrow, calculated by an old program without an index
and says what is wrong, or nothing."""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from borders import crossed
from illnesses import OLD, data, table
from xlsx import Book, F, Sheet, letters, name

ALL = {}


def case(f):
    ALL[f.__name__] = f
    return f


def by(r, i):
    """The entry for a column, also when it stands for several columns"""
    s, c = i.split('!')
    n = lambda x: sum((ord(ch) - 64) * 26 ** k for k, ch in enumerate(reversed(x)))
    return next(x for x in r['columns'] if x['sheet'] == int(s) and n(x['column']) <= n(c) <= n(x['to_column']))


def head(r):
    return r['answer']['calculate_everything']


def after(r):
    return r['answer']['after_every_change']


def running(s, col, of, a, b):
    return s.fill(col, a, b, lambda r: F('SUM($%s$%d:%s%d)' % (of, a, of, r), 1))


@case
def a_formula_that_nobody_can_read():
    """Column C holds formulas in a grammar that the engine does not know. How long they need is not known, so nobody may be sure that B is the reason"""
    s = running(Sheet('Sales').fill('A', 1, 2000, lambda r: r), 'B', 'A', 1, 2000).fill('C', 1, 2000, lambda r: F('SUM(A1:A9 | FAST[%d})' % r, 1))

    def look(a):
        for k, r in a.items():
            if by(r, '1!C')['verdict'] != 'unknown':
                yield '%s: C is called %s' % (k, by(r, '1!C')['verdict'])
            if by(r, '1!B')['sure'] == 'sure' and by(r, '1!B')['verdict'] == 'main' or head(r)['sure'] == 'sure':
                yield '%s: sure, although a column was not read' % k
            if 'columns_with_unknown_time' not in head(r)['but']:
                yield '%s: the headline is silent about C' % k
    return Book(s), look


@case
def the_small_twin():
    """D asks the same question of the same list as C, but in ten rows instead of 4,000. It must not be accused together with C"""
    s = Sheet('Orders').fill('A', 2, 4001, lambda r: 'P-%05d x' % (r % 3000)).fill('C', 2, 4001, lambda r: F('VLOOKUP(A%d,List!$A$2:$B$3001,2,FALSE)' % r, 1)).fill('D', 2, 11, lambda r: F('VLOOKUP(A%d,List!$A$2:$B$3001,2,FALSE)*2' % r, 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)).fill('B', 2, 3001, lambda r: r)

    def look(a):
        for k, r in a.items():
            if by(r, '1!D')['verdict'] == 'main' or '1!D' in head(r)['columns']:
                yield '%s: the small column is accused' % k
        if head(a['old'])['code'] != 'one_column' or head(a['old'])['columns'] != ['1!C']:
            yield 'old: %s' % head(a['old'])
    return Book(s, t, build=OLD), look


@case
def the_circle_that_goes_round():
    """Ten cells wait for each other, and the workbook allows 32,000 rounds. One round is nothing, all of them are more than column B. How many are needed is not known"""
    s = running(Sheet('Plan').fill('A', 1, 1500, lambda r: r), 'B', 'A', 1, 1500)
    s.put('D', 1, F('D10*0.5+SUM(A1:A300)', 1)).fill('D', 2, 10, lambda r: F('D%d+SUM(A1:A300)' % (r - 1), 1))

    def look(a):
        for k, r in a.items():
            if head(r)['sure'] == 'sure':
                yield '%s: sure, although the circle can be worse' % k
            if by(r, '1!D')['verdict'] == 'fine':
                yield '%s: the circle is called harmless (%s)' % (k, by(r, '1!D')['sure'])
            if 'circles_with_rounds' not in head(r)['but']:
                yield '%s: the headline is silent about the rounds' % k
    return Book(s, calc='<calcPr calcId="191029" iterate="1" iterateCount="32000"/>'), look


@case
def calculated_only_when_asked():
    """TODAY in every dear formula, but the workbook is set to "by hand": after a change nothing is calculated"""
    s = Sheet('Report').fill('A', 2, 201, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 201, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=A%d)*(Data!$B$2:$B$3001<TODAY()-30)*Data!$C$2:$C$3001)' % r, 1))

    def look(a):
        for k, r in a.items():
            if after(r)['code'] != 'only_when_asked' or after(r)['columns'] or after(r)['formulas']:
                yield '%s: after every change %s' % (k, after(r))
            if by(r, '1!B')['after_every_change']['verdict'] == 'main':
                yield '%s: B is blamed for the wait after every change' % k
            if r['typing_calculates'] != 'when_asked':
                yield '%s: typing' % k
        if head(a['narrow'])['columns'] != ['1!B']:
            yield 'narrow: %s' % head(a['narrow'])
    return Book(s, data(), calc='<calcPr calcId="191029" calcMode="manual"/>'), look


@case
def perhaps_after_every_change():
    """SUMIF with two areas of different size, and CELL: some versions calculate them always. "Nothing happens after a change" would be a promise that nobody can keep"""
    s = Sheet('Report').fill('A', 2, 1201, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 1201, lambda r: F('SUMIF(Data!$A$2:$A$3001,A%d,Data!$C$2)' % r, 1)).put('D', 1, F('CELL("filename",A1)', 'x'))

    def look(a):
        for k, r in a.items():
            if after(r)['code'] == 'nothing' or after(r)['formulas_perhaps'] != 1201 or after(r)['formulas'] != 0:
                yield '%s: after every change %s' % (k, after(r))
            if by(r, '1!B')['after_every_change']['verdict'] == 'main':
                yield '%s: B is blamed for something that is only possible' % k
            if 'functions_that_are_sometimes_always_calculated' not in r['not_known']:
                yield '%s: not said' % k
    return Book(s, data()), look


@case
def results_that_were_never_calculated():
    """A program wrote the formulas without their results. What the amounts are is not known, so no condition of a better formula may be called fulfilled"""
    s = running(Sheet('Sales').fill('A', 1, 1500, lambda r: r).fill('B', 1, 1500, lambda r: F('IF(A%d>700,"none",A%d)' % (r, r), None)), 'C', 'B', 1, 1500)
    s.fill('E', 1, 20, lambda r: r).fill('F', 1, 20, lambda r: F('SUMPRODUCT(($B$1:$B$1500=E%d)*$B$1:$B$1500)' % r, None))

    def look(a):
        for k in ('narrow', 'wide'):
            for i, ks in (('1!C', ['K1']), ('1!F', ['K2', 'K6', 'K7', 'K16', 'K18'])):
                have = {x['id']: x['holds'] for x in by(a[k], i)['checks']}
                for x in ks:
                    if have.get(x) is not None:
                        yield '%s: %s says %s = %s' % (k, i, x, have.get(x))
    return Book(s), look


@case
def the_branch_that_is_never_taken():
    """The dear part of B stands behind a question that is always answered with no. Only the running total in C surely works"""
    s = Sheet('Plan').fill('A', 1, 1500, lambda r: r).fill('B', 1, 1500, lambda r: F('IF($A%d<0,SUMPRODUCT(($A$1:$A$1500=A%d)*$A$1:$A$1500),"")' % (r, r), ''))
    running(s, 'C', 'A', 1, 1500)

    def look(a):
        for k, r in a.items():
            if by(r, '1!B')['verdict'] == 'main' or k == 'now' and by(r, '1!B')['sure'] == 'sure' and by(r, '1!B')['verdict'] != 'fine':
                yield '%s: B is %s (%s)' % (k, by(r, '1!B')['verdict'], by(r, '1!B')['sure'])
            if by(r, '1!C')['verdict'] == 'fine' and k != 'now':
                yield '%s: C is called harmless' % k
            if head(r)['sure'] == 'sure':
                yield '%s: sure' % k
    return Book(s), look


@case
def rules_that_are_dearer_than_the_columns():
    """A small volatile column, and behind it a rule for colours that goes through 3,000 rows for each cell on the screen"""
    s = data(3000)
    s.put('E', 1, F('NOW()', 1)).fill('F', 2, 301, lambda r: F('SUM($C$2:$C$3001)*$E$1', 1))
    s.after = '<conditionalFormatting sqref="A2:C3001"><cfRule type="expression" dxfId="0" priority="1"><formula>SUMPRODUCT(($A$2:$A$3001=$A2)*$C$2:$C$3001)&gt;100</formula></cfRule></conditionalFormatting>'

    def look(a):
        for k, r in a.items():
            if after(r)['sure'] == 'sure' and after(r)['code'] != 'not_the_formulas' or after(r)['code'] == 'not_the_formulas' and after(r)['felt'] == 'no':
                yield '%s: %s, and not a word about the rules' % (k, after(r))
            if after(r)['code'] in ('one_column', 'one_of_these', 'spread') and 'colour_rules' not in after(r)['but']:
                yield '%s: the headline is silent about the rules' % k
    return Book(s), look


@case
def one_cell_against_sixty_thousand():
    """One single formula asks 3,000 questions and spills. 20,000 small formulas next to it look much more suspicious"""
    s = Sheet('Report').fill('A', 1, 3000, lambda r: 'Shop %03d' % (r % 50)).put('B', 1, F('COUNTIF(Data!$A$1:$A$3001,">"&A1:A3000)', 1, 't="array" ref="B1:B3000"', cm=True))
    for r in range(2, 3001):
        s.put('B', r, 1)
    for c in 'DEFGHIJ':
        s.fill(c, 1, 3000, lambda r: F('LEN($A%d)*2+1' % r, 1))

    def look(a):
        if head(a['narrow'])['columns'] != ['1!B']:
            yield 'narrow: %s' % head(a['narrow'])
        for k, r in a.items():
            if by(r, '1!D')['verdict'] == 'main':
                yield '%s: the small formulas are accused' % k
            if by(r, '1!B')['verdict'] == 'fine':
                yield '%s: the one cell is called harmless' % k
    return Book(s, data(), dynamic=True), look


@case
def the_same_sum_on_forty_sheets():
    """Each sheet holds two and a half percent of the work. No column is the reason, but the file has one: the same running total, forty times"""
    sheets = [running(Sheet('M%02d' % m).put('A', 1, 'Amount').put('B', 1, 'Total').fill('A', 2, 301, lambda r: r), 'B', 'A', 2, 301).fill('C', 2, 301, lambda r: F('A%d*2' % r, 1)) for m in range(40)]

    def look(a):
        for k in ('narrow', 'wide'):
            h = head(a[k])
            if h['code'] != 'spread':
                yield '%s: %s' % (k, h)
                continue
            top = h['spread_over'][0] if h.get('spread_over') else {}
            if (top.get('code'), top.get('function'), top.get('grows'), top.get('columns'), top.get('sheets')) != ('reads_all', 'SUM', True, 40, 40):
                yield '%s: the common reason is not named: %s' % (k, h.get('spread_over'))
            if any(by(a[k], '%d!B' % m).get('better', {}).get('write') not in ('=SUM(OFFSET(B2,-1,0),A2)', '=SUM(B1,A2)') for m in range(1, 41)):
                yield '%s: the advice is missing' % k
            if any(c['verdict'] == 'main' for c in a[k]['columns']):
                yield '%s: one sheet is accused' % k
        if head(a['narrow']).get('spread_over') and head(a['narrow'])['spread_over'][0]['share']['least'] < 0.4:
            yield 'narrow: share %s' % head(a['narrow'])['spread_over'][0]
    return Book(*sheets), look


@case
def a_total_that_grows_to_the_right():
    """The same illness lying on its side: 600 months next to each other, each adds up everything on its left. No single column does it"""
    s = Sheet('Plan')
    for c in range(2, 602):
        for r in range(1, 6):
            s.put(c, r, c * r)
            s.put(c, r + 10, F('SUM($B%d:%s%d)' % (r, letters(c), r), 1))
    s.fill('A', 11, 15, lambda r: F('LEN("x%d")' % r, 1))

    def look(a):
        h = head(a['narrow'])
        if h['code'] != 'columns_together' or h['columns'] != ['1!B'] or by(a['narrow'], '1!B')['to_column'] != letters(601):
            yield 'narrow: %s' % h
        elif by(a['narrow'], '1!B')['why'].get('grows_across') is not True:
            yield 'the reason is not named: %s' % by(a['narrow'], '1!B')['why']
    return Book(s), look


@case
def the_function_that_calls_itself():
    """A named LAMBDA that calls itself: how deep it goes stands in the cells. Its column is unknown, and the others are not surely the reason"""
    s = running(Sheet('Plan').fill('A', 1, 1500, lambda r: r % 20), 'B', 'A', 1, 1500).fill('C', 1, 1500, lambda r: F('Fib(A%d)' % r, 1))

    def look(a):
        for k, r in a.items():
            if by(r, '1!C')['verdict'] != 'unknown':
                yield '%s: C is called %s' % (k, by(r, '1!C')['verdict'])
            if head(r)['sure'] == 'sure':
                yield '%s: sure' % k
    return Book(s, names=name('Fib', '_xlfn.LAMBDA(_xlpm.n,IF(_xlpm.n<2,1,Fib(_xlpm.n-1)+Fib(_xlpm.n-2)))')), look


@case
def the_innocent_date():
    """Only one cell holds TODAY, and the dear column next to it does not hang on it. The dear column is not the reason for the wait after a change, and the date is not one either"""
    s = running(Sheet('Plan').put('E', 1, F('TODAY()', 46383)).fill('A', 1, 1500, lambda r: r), 'B', 'A', 1, 1500)

    def look(a):
        for k, r in a.items():
            if after(r)['formulas'] != 1 or '1!B' in after(r)['columns'] or k == 'now' and after(r)['code'] != 'not_the_formulas':
                yield '%s: %s' % (k, after(r))
    return Book(s), look


@case
def the_macro_that_may_always_run():
    """An own function can tell the program "calculate me after every change". The file does not show it, so "nothing happens after a change" is not sure"""
    s = Sheet('Plan').fill('A', 1, 300, lambda r: r).fill('B', 1, 300, lambda r: F('MYPRICE(A%d)' % r, 1)).fill('C', 1, 300, lambda r: F('B%d*2' % r, 1))

    def look(a):
        for k, r in a.items():
            if after(r)['code'] == 'nothing' or after(r)['formulas_perhaps'] != 600 or after(r)['formulas']:
                yield '%s: %s' % (k, after(r))
            if by(r, '1!B')['verdict'] == 'main' or by(r, '1!C')['verdict'] == 'main':
                yield '%s: somebody is accused' % k
    return Book(s), look


@case
def two_that_start_it():
    """Two cells are always calculated. On TODAY hangs one small formula, on the OFFSET all the dear ones. The date must not be named as the one who starts it"""
    s = data(3000)
    s.put('E', 1, F('TODAY()', 46383)).put('F', 1, F('E1+1', 1)).put('G', 1, F('OFFSET($C$2,1,0)', 1)).fill('H', 2, 401, lambda r: F('SUM($C$2:$C$3001)*$G$1', 1))

    def look(a):
        for k, r in a.items():
            hangs = by(r, '1!H')['after_every_change']['hangs_on']
            if hangs != ['1!G'] or by(r, '1!F')['after_every_change']['hangs_on'] != ['1!E']:
                yield '%s: H hangs on %s, F on %s' % (k, hangs, by(r, '1!F')['after_every_change']['hangs_on'])
            first = after(r)['starts'][0]
            if first['column'] != '1!G' or first['formulas'] != 401 or after(r)['starts'][1]['formulas'] != 2:
                yield '%s: it starts in %s' % (k, after(r)['starts'])
    return Book(s), look


@case
def twenty_that_start_it():
    """More columns that are always calculated than the engine can follow one by one: the sum must stay right, and no name may be wrong"""
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r)
    for c in range(2, 22):
        s.fill(c, 1, 50, lambda r, c=c: F('RAND()*%d' % c, 1))
    s.fill('W', 1, 50, lambda r: F('SUM(B%d:U%d)' % (r, r), 1)).fill('X', 1, 50, lambda r: F('U%d+1' % r, 1))

    def look(a):
        for k, r in a.items():
            if after(r)['formulas'] != 1100:
                yield '%s: %s' % (k, after(r)['formulas'])
            if not set(by(r, '1!X')['after_every_change']['hangs_on']) <= {'1!U'} or len(after(r)['starts']) > 8:
                yield '%s: X hangs on %s' % (k, by(r, '1!X')['after_every_change']['hangs_on'])
    return Book(s), look


@case
def one_cell_out_of_the_list():
    """INDEX takes one cell out of a list in which one cell is always calculated. Whether it is that one stands in no file"""
    s = Sheet('Plan').fill('A', 1, 100, lambda r: r).put('A', 50, F('TODAY()', 46383)).fill('B', 1, 100, lambda r: 1 + r % 9).fill('C', 1, 100, lambda r: F('INDEX($A$1:$A$100,B%d)' % r, 1)).fill('D', 1, 100, lambda r: F('SUM($A$1:$A$100)+B%d' % r, 1))

    def look(a):
        r = a['now']
        c, d = by(r, '1!C')['after_every_change'], by(r, '1!D')['after_every_change']
        if (c['formulas'], c['formulas_perhaps'], d['formulas'], d['formulas_perhaps']) != (0, 100, 100, 0):
            yield 'C %s, D %s' % (c, d)
    return Book(s), look


@case
def the_program_that_does_not_say_its_age():
    """The Mac writes only month and day into the file. A search that is quick in a new program and slow in an old one may not be a sure reason"""
    s = Sheet('Orders').fill('A', 2, 2001, lambda r: 'P-%05d x' % (r + 900)).fill('B', 2, 2001, lambda r: F('MATCH(A%d,List!$A$2:$A$3001,0)' % r, 1)).fill('C', 2, 2001, lambda r: F('SUM(List!$B$2:$B$500)+A%d' % r, 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)).fill('B', 2, 3001, lambda r: r)

    def look(a):
        for k in ('now', 'narrow', 'wide'):
            if by(a[k], '1!B')['verdict'] == 'main' and by(a[k], '1!B')['sure'] == 'sure' or head(a[k])['sure'] == 'sure' and head(a[k])['code'] == 'one_column':
                yield '%s: %s' % (k, head(a[k]))
        if a['now']['program']['index_for_searches'] is not None:
            yield 'the age is claimed to be known'
        if head(a['old'])['columns'] != ['1!B'] or a['old']['program']['chosen_by'] != 'person':
            yield 'old: %s' % head(a['old'])
    return Book(s, t, build='<fileVersion appName="xl" lastEdited="7" lowestEdited="7" rupBuild="11219"/>', app='Microsoft Macintosh Excel'), look


@case
def the_name_that_hides_the_work():
    """Column B only says "=Open": the dear part stands in the list of names. Column C looks long and is cheap"""
    s = Sheet('Report').fill('A', 2, 301, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 301, F('Open', 1)).fill('C', 2, 301, lambda r: F('IF(LEN(A%d)>3,UPPER(LEFT(A%d,3))&"-"&TEXT(ROW(),"000"),"none")' % (r, r), 'x'))

    def look(a):
        for k in ('narrow', 'wide', 'old'):
            if head(a[k])['columns'] != ['1!B']:
                yield '%s: %s' % (k, head(a[k]))
    return Book(s, data(), names=name('Open', 'SUMPRODUCT((Data!$A$2:$A$3001=Report!$A1)*(Data!$B$2:$B$3001>46100)*Data!$C$2:$C$3001)')), look


@case
def two_with_the_same_weight():
    """Two equal running totals on two sheets: each does half of the work. Whoever names only one of them is wrong"""
    a, b = (running(Sheet(n).fill('A', 1, 1200, lambda r: r), 'B', 'A', 1, 1200) for n in ('North', 'South'))

    def look(x):
        for k in ('narrow', 'wide', 'old'):
            if sorted(head(x[k])['columns']) != ['1!B', '2!B'] or head(x[k])['code'] != 'one_of_these':
                yield '%s: %s' % (k, head(x[k]))
    return Book(a, b), look


@case
def one_word_among_the_amounts():
    """One amount is the word "open". (A=x)*F then shows an error, SUMIFS would leave the row out without a word: not the same result. As an own argument, SUMPRODUCT(--(A=x),F), it is the same"""
    s = Sheet('Report').fill('A', 2, 301, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 301, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=A%d)*Data!$C$2:$C$3001)' % r, 1)).fill('C', 2, 301, lambda r: F('SUMPRODUCT(--(Data!$A$2:$A$3001=A%d),Data!$C$2:$C$3001)' % r, 1))
    d = data().put('C', 777, 'open')

    def look(a):
        for k in ('narrow', 'wide'):
            b, c = ({x['id']: x['holds'] for x in by(a[k], i)['checks']} for i in ('1!B', '1!C'))
            if b.get('K1') is not False:
                yield '%s: B says %s' % (k, b)
            if False in c.values():
                yield '%s: C says %s' % (k, c)
    return Book(s, d), look


def shops(n=8000):
    return Sheet('Data').put('A', 1, 'Shop').put('B', 1, 'Amount').fill('A', 2, n + 1, lambda r: 'Shop %04d x' % (r * 7 % n)).fill('B', 2, n + 1, lambda r: r * 3 % 997)


def innocent(a, column, guilty):
    """On two cores the shared work can be the slower one, on many cores never. So nobody may name it alone, and the other one is never harmless"""
    for k in ('many', 'like'):
        r = a.more[k]
        if head(r)['columns'] == [column] or by(r, column)['verdict'] == 'main':
            yield '%s: %s is blamed: %s' % (k, column, head(r))
        if by(r, guilty)['verdict'] == 'fine':
            yield '%s: %s is called harmless' % (k, guilty)


@case
def work_for_the_main_thread():
    """INDIRECT is calculated on one core only. F does three times as much work, but all cores share it, so on most computers D is the wait"""
    s = shops().fill('D', 2, 9001, lambda r: F('SUM(INDIRECT("B2:B8001"))+B%d' % r, 1)).fill('F', 2, 30001, lambda r: F('SUM($B$2:$B$8001)+A%d' % r, 1))
    return Book(s), lambda a: innocent(a, '1!F', '1!D')


@case
def a_name_with_a_formula_in_it():
    """What stands in the definition of a name is calculated on one core only, for example SUM(Rng) with Rng = OFFSET(...)"""
    s = shops().fill('D', 2, 9001, lambda r: F('SUM(Rng)+B%d' % r, 1)).fill('F', 2, 30001, lambda r: F('SUM($B$2:$B$8001)+A%d' % r, 1))
    return Book(s, names=name('Rng', 'OFFSET(Data!$B$2,0,0,8000,1)')), lambda a: innocent(a, '1!F', '1!D')


@case
def a_chain_that_cannot_be_shared():
    """Every cell of D waits for the one above. No core can help"""
    s = shops().put('D', 1, 1).fill('D', 2, 9001, lambda r: F('SUM($B$2:$B$8001)*0+D%d' % (r - 1), 1)).fill('F', 2, 30001, lambda r: F('SUM($B$2:$B$8001)+A%d' % r, 1))

    def look(a):
        yield from innocent(a, '1!F', '1!D')
        for r in a.more.values():
            if by(r, '1!D')['useful_cores']['most'] > 1.01 or by(r, '1!F')['useful_cores']['least'] < 8:
                yield 'cores: %s %s' % (by(r, '1!D')['useful_cores'], by(r, '1!F')['useful_cores'])
    return Book(s), look


@case
def two_columns_that_wait_for_each_other():
    """Opening and closing balance: D waits for E above, E waits for D. Neither chain stands in one column, so how many cores help is not known, and nobody may be sure"""
    s = shops().put('E', 1, 1).fill('D', 2, 9001, lambda r: F('SUM($B$2:$B$8001)*0+E%d' % (r - 1), 1)).fill('E', 2, 9001, lambda r: F('D%d+B%d' % (r, r), 1)).fill('G', 2, 30001, lambda r: F('SUM($B$2:$B$8001)+A%d' % r, 1))
    return Book(s), lambda a: innocent(a, '1!G', '1!D')


@case
def one_large_formula():
    """One cell compares 8,000 values with 8,000 values. Next to it 8,000 cells do twice as much work, but they share it"""
    s = shops().put('C', 1, 'Rank').fill('C', 2, 8001, lambda r: F('SUMPRODUCT(($A$2:$A$8001=A%d)*($B$2:$B$8001>B%d))+1' % (r, r), 1))
    t = Sheet('Summary').put('A', 1, 'Largest amounts').put('B', 1, F('SUMPRODUCT((COUNTIF(Data!$B$2:$B$8001,">"&Data!$B$2:$B$8001)=0)*1)', 8000))
    return Book(s, t), lambda a: innocent(a, '1!C', '2!B')


def keys(n=20000, star=False):
    return Sheet('Orders').put('A', 1, 'Key').put('D', 1, 'Found').fill('A', 2, n + 1, lambda r: ('*%05d*' if star else 'P-%05d x') % (r * 31 % 8000 + 2))


LIST = 'List!$A$2:$A$8001'


def patterned(formula, star):
    s = keys(star=star).fill('D', 2, 20001, lambda r: F(formula.replace('#', str(r)), 1))
    t = Sheet('List').put('A', 1, 'Key').put('B', 1, 'Value').fill('A', 2, 8001, lambda r: 'P-%05d x' % r).fill('B', 2, 8001, lambda r: r)

    def look(a):
        r = a.more['like']
        if by(r, '1!D')['verdict'] == 'fine' or head(r)['code'] == 'not_the_formulas':
            yield 'a search with a star is called harmless: %s, D is %s' % (head(r)['code'], by(r, '1!D')['verdict'])
        if head(r)['sure'] == 'sure' and 'COUNTIF(' not in formula:
            yield 'sure, although nobody has measured such a search'
    return Book(s, t), look


@case
def a_star_in_the_search_word():
    """An index of whole words does not help for "*abc*". Whether the program has another way is not known"""
    return patterned('VLOOKUP("*"&A#&"*",List!$A$2:$B$8001,2,FALSE)', False)


@case
def a_star_in_the_search_of_match():
    return patterned('INDEX(List!$B$2:$B$8001,MATCH(A#&"*",List!$A$2:$A$8001,0))', False)


@case
def a_star_in_the_condition():
    return patterned('SUMIFS(List!$B$2:$B$8001,List!$A$2:$A$8001,"*"&A#&"*")', False)


@case
def stars_in_the_cells():
    """The formula looks harmless. The stars stand in the cells that it searches for"""
    return patterned('COUNTIF(List!$A$2:$A$8001,A#)', True)


@case
def stars_in_the_cells_of_a_search():
    return patterned('VLOOKUP(TRIM(A#),List!$A$2:$B$8001,2,FALSE)', True)


@case
def one_question_mark_among_many_keys():
    """One key of 20,000 holds a question mark. That is one slow search, not a slow column"""
    s = keys().put('A', 777, 'who?').fill('D', 2, 20001, lambda r: F('VLOOKUP(A%d,List!$A$2:$B$8001,2,FALSE)' % r, 1))
    t = Sheet('List').put('A', 1, 'Key').put('B', 1, 'Value').fill('A', 2, 8001, lambda r: 'P-%05d x' % r).fill('B', 2, 8001, lambda r: r)

    def look(a):
        if head(a.more['like'])['code'] != 'not_the_formulas' or head(a.more['like'])['felt'] != 'no':
            yield 'like: %s' % head(a.more['like'])
    return Book(s, t), look


def keys_and_a_running_sum(made):
    """20,000 keys. B counts how often a key stands in the whole list, D adds up from row to row, over typed texts"""
    key = lambda r: 'Dept %02d|A%d' % (r * 7 % 40, 1000 + r * 5 % 12)
    s = Sheet('Bookings').fill('A', 2, 20001, lambda r: F('E%d&"|"&F%d' % (r, r), key(r), t='str') if made else key(r))
    s.fill('B', 2, 20001, lambda r: F('COUNTIF($A$2:$A$20001,A%d)' % r, 42)).fill('C', 2, 20001, lambda r: r % 500)
    s.fill('E', 2, 20001, lambda r: 'Dept %02d' % (r * 7 % 40)).fill('F', 2, 20001, lambda r: 'A%d' % (1000 + r * 5 % 12))
    s.fill('D', 2, 20001, lambda r: F('SUMIF($E$2:E%d,E%d,$C$2:C%d)' % (r, r, r), 1))
    return Book(s)


# One core of the real program needed 8.7 seconds for exactly this column on 28 December 2026, and the price of typed texts gives 0.9.
SEEN = 8.7e9


@case
def texts_that_a_formula_made():
    """The measured list alone would name D, but the real program needs more time for B"""
    def look(a):
        r = a.more['like']
        b = next(c for c in r['columns'] if c['column'] == 'B')
        if b['work_ns']['most'] < SEEN:
            yield 'like: B needs %.1f s at most, the real program needed %.1f' % (b['work_ns']['most'] / 1e9, SEEN / 1e9)
        if '1!B' not in head(r)['columns']:
            yield 'like: %s' % head(r)
    return keys_and_a_running_sum(True), look


@case
def the_same_texts_typed():
    """Without a formula behind the texts the measured price holds, so this case shows that the one above tests something. And nobody has measured an index of the
    program for Windows: there a condition can be far cheaper than on the Mac"""
    def look(a):
        b = next(c for c in a.more['like']['columns'] if c['column'] == 'B')
        if b['work_ns']['most'] >= SEEN / 2:
            yield 'like: typed texts are as dear as made ones: %s' % b['work_ns']
        if b['work_ns']['least'] * 20 > b['work_ns']['most']:
            yield 'like: the index of Windows is not thought of: %s' % b['work_ns']
    return keys_and_a_running_sum(False), look


@case
def only_a_dear_colour_rule():
    """No formula in any cell, but one rule counts 60,000 rows for every visible cell. "Nothing is calculated" would be false"""
    s = Sheet('Data').put('A', 1, 'Shop').fill('A', 2, 60001, lambda r: 'Shop %04d x' % (r * 7 % 8000))
    s.after = '<conditionalFormatting sqref="A2:B60001"><cfRule type="expression" dxfId="0" priority="1"><formula>COUNTIF($A$2:$A$60001,$A2)&gt;1</formula></cfRule></conditionalFormatting>'

    def look(a):
        for r in (a['now'], a.more['like']):
            if after(r)['code'] != 'perhaps_the_colour_rules' or r['beside'][0]['verdict'] == 'fine':
                yield 'after a change %s, the rule is %s' % (after(r)['code'], r['beside'][0]['verdict'])
    return Book(s), look


@case
def a_formula_that_nobody_can_read_with_the_time_in_it():
    """NOW() stands in a formula with semicolons, which the engine does not read. "After a change nothing is repeated" would be a promise that nobody can keep"""
    s = shops().fill('F', 2, 3001, lambda r: F('SUMPRODUCT(($A$2:$A$8001=A%d)*1;NOW())' % r, 1))

    def look(a):
        for k, r in list(a.items()) + list(a.more.items()):
            if after(r)['code'] == 'nothing' or after(r)['sure'] == 'sure' or after(r)['formulas_perhaps'] != 3000:
                yield '%s: after every change %s' % (k, after(r))
    return Book(s), look


@case
def a_list_that_meets_itself():
    """TRANSPOSE lays a column on its side: 3,000 values meet 3,000 values, nine million comparisons in one cell. E does the same work through MAP. Whoever counts D as 3,000 blames E alone"""
    s = Sheet('Matrix').fill('A', 1, 3000, lambda r: r).put('D', 1, F('SUM(--(A1:A3000>TRANSPOSE(A1:A3000)))', 1, 't="array" ref="D1"'))
    s.put('E', 1, F('SUM(_xlfn.MAP(A1:A3000,_xlfn.LAMBDA(_xlpm.x,SUM(--(A1:A3000<_xlpm.x)))))', 1)).put('G', 1, F('SUM(MMULT(--(A1:A3000>TRANSPOSE(A1:A3000)),A1:A3000^0))', 1, 't="array" ref="G1"'))

    def look(a):
        for k, r in a.items():
            for x in 'DG':
                if by(r, '1!' + x)['verdict'] == 'fine' and head(r)['felt'] != 'no':
                    yield '%s: %s is called harmless' % (k, x)
            if head(r)['code'] == 'one_column' and head(r)['columns'] == ['1!E']:
                yield '%s: E alone is accused' % k
    return Book(s), look


@case
def a_fiftieth_of_a_second():
    """20,000 rows of a running total need 0.04 seconds. Only a computer that is fifty times slower could make it felt, so no column is named"""
    s = running(Sheet('Sales').fill('A', 1, 20000, lambda r: r), 'B', 'A', 1, 20000)

    def look(a):
        h = head(a.more['like'])
        if h['felt'] != 'hardly' or h['code'] != 'not_the_formulas' or h['columns']:
            yield 'like: %s' % h
        if head(a['now'])['felt'] == 'hardly':
            yield 'now: with estimated prices nobody can say "hardly"'
    return Book(s), look


class Answers(dict):
    """The four answers, and in `more`: `many` = narrow prices on ten cores, `like` = a list as it looks after a measurement, on a real computer with ten cores"""
    more = {}


def narrowed(low, high, source, to, many=False):
    out = []
    for line in open(source, encoding='utf-8'):
        if line.startswith('machine\t'):
            c = line.split('\t')
            c[1], c[2] = str(low), str(high)
            line = '\t'.join(c)
        elif line.startswith('cores_used\t') and not many:
            line = 'cores_used\t1\t1\t' + line.split('\t', 3)[3]    # the computer of the measurement counts too, so it gets one core as well
        out.append(line)
    open(to, 'w', encoding='utf-8').write(''.join(out))
    return to


def main():
    engine, folder, only = sys.argv[1], sys.argv[2], sys.argv[3:]
    os.makedirs(folder, exist_ok=True)
    narrow = narrowed(1000, 1500, os.path.join(HERE, 'narrow-prices.tsv'), os.path.join(folder, 'narrow.tsv'))
    more_cores = narrowed(1000, 1500, os.path.join(HERE, 'narrow-prices.tsv'), os.path.join(folder, 'many.tsv'), many=True)
    wide = narrowed(50, 3000, os.path.join(HERE, 'estimated-prices.tsv'), os.path.join(folder, 'wide.tsv'))
    bad = 0
    for title, make in ALL.items():
        if only and title not in only:
            continue
        book, look = make()
        path = os.path.join(folder, title + '.xlsx')
        book.save(path)
        answers, wrong = Answers(), []
        answers.more = {}
        for k, more in (('now', ['--prices', os.path.join(HERE, 'estimated-prices.tsv')]), ('narrow', ['--prices', narrow]), ('wide', ['--prices', wide]), ('old', ['--prices', narrow, '--program', '2016']),
                        ('many', ['--prices', more_cores, '--cores', '10']), ('like', ['--prices', os.path.join(HERE, 'like-measured.tsv'), '--cores', '10', '--program', '365'])):
            p = subprocess.run([engine, path, '--json', '--show', 'formulas', *(more if '--cores' in more else ['--cores', '1', *more])], capture_output=True, timeout=40)
            r = json.loads(p.stdout)
            (answers.more if k in ('many', 'like') else answers)[k] = r
            if 'answer' not in r:
                wrong.append('%s: %s' % (k, r))
            elif crossed(r):
                wrong.append('%s: borders %s' % (k, crossed(r)))
        if not wrong:
            try:
                wrong = list(look(answers))
            except (KeyError, StopIteration, IndexError) as e:
                wrong.append('the answer has no %r' % e)
        print('%-4s %-42s %s' % ('ok' if not wrong else 'BAD', title, '; '.join(wrong)[:700]))
        bad += bool(wrong)
    print('%d workbooks that invite a wrong blame, %d times the engine fell for it' % (len(only or ALL), bad))
    sys.exit(bad > 0)


if __name__ == '__main__':
    main()
