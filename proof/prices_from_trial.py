"""Puts measured prices into the table of the engine.

    python3 -I prices_from_trial.py PRICES.json OLD.tsv NEW.tsv [--spread 1.5] [--results results.json] [--program "16.x"] [--day 2026-12-25] [--every-version]

PRICES.json: {"prices": {"SUM": [ns per call, ns per cell, ns per row of an index], ...}}, the file that the trial writes.
Every price becomes a pair of borders: price / spread and price * spread. The spread should be the largest difference that the trial has seen
between two runs, two computers or two versions.
Lines that were not measured belong to another computer, the one of 2015. They are converted with the price that both have, SUM for each cell, and get
borders twice as wide on each side, because not every kind of work became quicker by the same factor. Without this a column of MAX would look ten times
dearer than a column of SUM only because nobody has measured MAX.
"machine" is not converted: compared with a computer of 2026 other ones need 0.8 to 8 times as long (own estimate; converted from the old line it would be 0.6 to 37,
and then no time could ever be shown). "cores_used" comes from the trial: how many times faster everything went on all cores.
A price that the trial could not take is still a guess in PRICES.json (its list "not measured"). Such a line never becomes "measured".
--results: every single time of the trial. With it two mistakes of its price list are repaired, from the price tests alone, never from the six workbooks:
  1. Three sizes were measured for each search: 2,000 formulas in 20,000 rows, 2,000 in 100,000, and 8,000 in 20,000. When four times as many formulas need the same
     time and five times as many rows need more, the program makes an index once and asks it. The trial knew no price for the rows of such an index in its
     second round, so it wrote "reads every row" with a price for each cell. A list of 100,000 rows with 100,000 searches would have looked 20 times too dear.
  2. A work that was too short to be seen got the price 0, and 0 times any border is 0. Its upper border is now what could not have been seen: BLIND milliseconds for the
     formulas of the test, and its lower border one nanosecond.
--every-version: the index lines hold for all versions of the program, and nothing is converted (only for comparing two counters)."""
import json, sys

RELATIVES = {'MIN': 'MAX', 'SMALL': 'LARGE', 'OR': 'AND', 'NOT': 'AND', 'RIGHT': 'LEFT', 'LEN': 'LEFT', 'YEAR': 'MONTH', 'DAY': 'MONTH', 'DATE': 'MONTH',
             'NOW': 'TODAY', 'RAND': 'TODAY', 'COLUMN': 'ROW', 'ROWS': 'ROW', 'INT': 'ABS', 'UPPER': 'TRIM', 'LOWER': 'TRIM', 'PROPER': 'TRIM', 'FIND': 'SEARCH',
             'ISNA': 'ISNUMBER', 'ISERROR': 'ISNUMBER', 'ISBLANK': 'ISNUMBER', 'ISTEXT': 'ISNUMBER', 'IFNA': 'IFERROR', 'ROUNDUP': 'ROUND', 'ROUNDDOWN': 'ROUND',
             'STDEV.S': 'STDEV', 'PERCENTILE.INC': 'PERCENTILE', 'RANK.EQ': 'RANK', 'QUARTILE': 'PERCENTILE', 'PRODUCT': 'SUM', 'WORKDAY': 'NETWORKDAYS',
             'EOMONTH': 'MONTH', 'EDATE': 'MONTH', 'CONCAT': 'TEXTJOIN', 'CONCATENATE': 'TEXTJOIN', 'MINIFS': 'MAXIFS', 'AVERAGEIFS': 'SUMIFS', 'AGGREGATE': 'SUBTOTAL'}
BLIND = 5.0   # milliseconds: the same empty sheet differed by so much from one time to the next
middle = lambda x: sorted(x)[len(x) // 2]


def seen_index(results):
    """-> {key: [per call, per row of an index]} for the searches whose time follows the rows and not the number of formulas; the row is 0 when it follows neither"""
    tests, times = results['tests'], {}
    empty = middle(results['nothing']['C']['one']) / 1000
    for name, t in tests.items():
        words = name.split()
        if words[0] == 'C' and words[-1].isdigit() and t.get('one again'):
            times.setdefault(' '.join(words[1:-2]), {})[int(words[-2]), int(words[-1])] = max(0.0, middle(t['one again']) / 1000 - empty)
    out = {}
    for key, t in times.items():
        if set(t) != {(2000, 20000), (2000, 100000), (8000, 20000)} or not key.endswith(('exact', 'exact number', 'sorted')):
            continue
        small, rows, calls = t[2000, 20000], t[2000, 100000] - t[2000, 20000], t[8000, 20000] - t[2000, 20000]
        if rows > BLIND and calls < 0.375 * rows:      # without an index "calls" would be three quarters of "rows"
            out[key] = [max(0.0, calls) * 1e6 / 6000, rows * 1e6 / 80000]
        elif rows <= BLIND and calls <= BLIND:
            out[key] = [small * 1e6 / 2000, 0.0]
    return out


def option(name, other):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else other


def main():
    trial = json.load(open(sys.argv[1], encoding='utf-8'))
    notes, guessed = trial.get('notes', {}), set(trial.get('not measured', []))
    prices = {k: p for k, p in trial['prices'].items() if k not in guessed}
    spread = float(option('--spread', '1'))
    program, day = option('--program', '-'), option('--day', '-')
    every = '--every-version' in sys.argv
    from_ = {}      # these functions were not measured themselves: the list says so, and so does docs/prices.md
    for name, like in RELATIVES.items():
        for key in list(prices):
            head, _, tail = key.partition(' ')
            if head == like and (name + ' ' + tail).strip() not in prices:
                prices[(name + ' ' + tail).strip()], from_[(name + ' ' + tail).strip()] = prices[key], key
    results = json.load(open(option('--results', None), encoding='utf-8')) if '--results' in sys.argv else None
    if results:
        for key, (call, row) in seen_index(results).items():
            prices[key], notes[key] = [call, 0.0, row], {'most for a call': BLIND * 1e6 / 8000}
        for key, n in list(notes.items()):
            if n.get('too short'):
                n['most for a call'] = BLIND * 1e6 / max([int(t.split()[-2]) for t in results['tests'] if t.split()[-1].isdigit() and ' '.join(t.split()[1:-2]) == key] or [10000])
    # Prices that the trial itself calls inexact get wider borders.
    wide = lambda key: max(spread, 1 + notes.get(key, {}).get('biggest error', 0), 3 if notes.get(key, {}).get('too short') else 1)
    line = lambda key, p, spread=None: line_with(key, p, spread or wide(key))
    most = lambda key, call: max(call, notes.get(key, notes.get(RELATIVES.get(key), {})).get('most for a call', 0))
    least = lambda key, call: max(call, 1.0) if 'most for a call' in notes.get(key, notes.get(RELATIVES.get(key), {})) else call     # three ticks of the clock: no call is quicker
    line_with = lambda key, p, spread: '\t'.join([key] + ['%g' % x for x in (least(key, p[0] / spread), most(key, p[0] * spread), p[1] / spread, p[1] * spread)] + (['0', '0' if every else blank]) + ['%g' % (p[2] / spread), '%g' % (p[2] * spread)] + ['measured', program, day, 'price of ' + from_[key] if key in from_ else ''])
    out, seen = [], set()
    text = open(sys.argv[2], encoding='utf-8').read().split('\n')
    old = next((l.split('\t') for l in text if l.startswith('SUM\t')), None)
    k = prices['SUM'][1] / float(old[3]) if not every and 'SUM' in prices else 1.0
    blank = '%g' % (float(old[6]) * k * 2)

    def converted(l):
        c = l.split('\t')
        if c[0] in ('since_search', 'since_compare', 'noticed', 'noticed_typing'):
            return l
        if c[0] == 'machine':
            c[1], c[2], c[10], c[12] = '0.8', '8', option('--computer', 'the computer of the measurement'), 'how much faster or slower other computers are, own estimate'
            return '\t'.join(c)
        if c[0] == 'cores_used':
            n = trial.get('cores')
            if n and 'not known' not in trial.get('cores are', ''):
                c[1], c[2], c[9:] = '%g' % max(1, n / 1.3), '%g' % (n * 1.3), ['measured', program, day, 'so many times faster everything went on all cores than on one']
            return '\t'.join(c)
        for i in range(1, 9):
            if c[i] != '-':
                c[i] = '%g' % (float(c[i]) * k * (2 if i % 2 == 0 else 0.5))
        # An index that was measured is the better witness for the dear end: the published times knew only the asking, not the making.
        if c[0] in ('index_search', 'index_compare'):
            seen_rows = [(prices[x][0], prices[x][2]) for x in ('VLOOKUP exact', 'MATCH exact', 'XLOOKUP exact') if x in prices]
            c[2], c[8] = '%g' % max([float(c[2])] + [a * spread for a, _ in seen_rows]), '%g' % max([float(c[8])] + [b * spread for _, b in seen_rows])
        c[12] = 'converted from the computer of 2015 with SUM: ' + c[12]
        return '\t'.join(c)
    for l in text:
        key = l.split('\t')[0]
        if key in prices and not l.startswith('#'):
            l = line(key, prices[key])
            seen.add(key)
        elif every and key in ('since_search', 'since_compare'):
            l = '\t'.join([key] + ['0'] * 8 + l.split('\t')[9:])
        elif every and key == 'value':
            l = '\t'.join([key] + ['0'] * 8 + l.split('\t')[9:])
        elif every and key in ('function', 'text', 'step') and 'other' in prices:
            l = line(key, prices['other'])
        elif not every and l and not l.startswith('#'):
            l = converted(l)
        out.append(l)
    for key in sorted(set(prices) - seen - {'other'}):
        out.append(line(key, prices[key]))
    open(sys.argv[3], 'w', encoding='utf-8').write('\n'.join(l for l in out if l) + '\n')


main()
