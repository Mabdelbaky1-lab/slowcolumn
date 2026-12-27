"""Follow our own advice and ask again. A better formula may never make the workbook wait where it did not wait before: the running total with OFFSET is
calculated after every change, and so is everything that reads it. Found on 27 December 2026: a heavy report on such a total was calculated again after
every change once the advice had been followed, and the engine then blamed the formula that it had offered itself.

    python3 -I after_advice.py ENGINE FOLDER PRICES.tsv [FOLDER_WITH_THE_SAMPLES]

ENGINE has to show unproven formulas too. PRICES: a list as it looks after a measurement."""
import glob, json, os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from xlsx import Book, F, Sheet, name
engine, folder, prices = sys.argv[1:4]
os.makedirs(folder, exist_ok=True)
N = 20001


def ask(path, *more):
    return json.loads(subprocess.run([engine, path, '--json', '--show', 'formulas', '--cores', '10', '--program', '365', '--prices', prices, *more], capture_output=True, timeout=60).stdout)


def down(text, row):
    """The formula of row 2, filled down to `row`"""
    return re.sub(r'(?<![$A-Z0-9])([A-Z]{1,3})2(?![0-9(])', lambda m: m[1] + str(row), text).replace('C1,', 'C%d,' % (row - 1))


def orders(better, n=N, more=lambda s: s):
    s = Sheet('Orders').put('B', 1, 'Amount').put('C', 1, 'Total').fill('B', 2, n, lambda r: r % 97)
    return more(s.fill('C', 2, n, lambda r: F(down(better, r) if better else 'SUM($B$2:B%d)' % r, 1)))


def report(area, k=400):
    return Sheet('Report').fill('A', 2, k + 1, lambda r: r).fill('B', 2, k + 1, lambda r: F('SUMPRODUCT((%s>A%d)*1)' % (area, r), 1))


ALL = 'Orders!$C$2:$C$%d' % N
CASES = {
    # name: (workbook, the kind that is right for it)
    'nobody_reads_it': (lambda b: Book(orders(b, 60001)), 'running_total'),
    'one_small_reader': (lambda b: Book(orders(b), Sheet('Report').put('A', 1, F('MAX(%s)' % ALL, 1))), 'running_total'),
    'a_heavy_report_reads_it': (lambda b: Book(orders(b), report(ALL, 4000)), 'running_total_simple'),
    'through_a_second_column': (lambda b: Book(orders(b, more=lambda s: s.fill('D', 2, N, lambda r: F('C%d*2' % r, 1))), report('Orders!$D$2:$D$%d' % N, 4000)), 'running_total_simple'),
    'through_a_name': (lambda b: Book(orders(b), report('Totals', 4000), names=name('Totals', ALL)), 'running_total_simple'),
    'through_a_whole_column': (lambda b: Book(orders(b), report('Orders!$C:$C', 60)), 'running_total_simple'),
    'too_many_rows_for_it': (lambda b: Book(orders(b, 250001)), 'running_total_simple'),
    'everything_is_calculated_anyway': (lambda b: Book(orders(b), report(ALL, 4000), calc='<calcPr calcId="191029" forceFullCalc="1"/>'), 'running_total'),
}
bad = 0


def compare(title, before, after, kind=None, want=None):
    global bad
    a, b, wrong = before['answer'], after['answer'], []
    if want and kind != want:
        wrong.append('offers %s, right is %s' % (kind, want))
    if b['calculate_everything']['seconds']['most'] > a['calculate_everything']['seconds']['most']:
        wrong.append('everything takes longer than before')
    if a['after_every_change']['felt'] == 'no' and b['after_every_change']['felt'] != 'no':
        wrong.append('now every change makes people wait: %s' % b['after_every_change']['seconds'])
    bad += bool(wrong)
    print('%-4s %-34s %-22s all %6.2f to %6.4f s, after a change up to %6.3f s  %s' % ('BAD' if wrong else 'ok', title, kind or '', a['calculate_everything']['seconds']['about'], b['calculate_everything']['seconds']['about'],
                                                                                   float('inf') if b['after_every_change']['seconds']['most'] is None else b['after_every_change']['seconds']['most'], '; '.join(wrong)))


for title, (build, want) in CASES.items():
    p = [os.path.join(folder, '%s-%s.xlsx' % (title, x)) for x in ('before', 'after')]
    build(None).save(p[0])
    r = ask(p[0])
    offer = next(c for c in r['columns'] if c['id'] == '1!C')['better']
    build(offer['write'][1:]).save(p[1])
    compare(title, r, ask(p[1]), offer['kind'], want)
    [os.remove(x) for x in p]
if len(sys.argv) > 4:
    for path in sorted(glob.glob(os.path.join(sys.argv[4], 'after', '*.xlsx'))):
        compare(os.path.basename(path)[:-5], ask(os.path.join(sys.argv[4], os.path.basename(path))), ask(path))
print('%d times our own advice made it worse' % bad)
sys.exit(bad > 0)
