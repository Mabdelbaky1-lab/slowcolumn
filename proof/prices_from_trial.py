"""Puts measured prices into the table of the engine.

    python3 -I prices_from_trial.py PRICES.json OLD.tsv NEW.tsv [--spread 1.5] [--program "16.x"] [--day 2026-12-25] [--every-version]

PRICES.json: {"prices": {"SUM": [ns per call, ns per cell, ns per row of an index], ...}}, the file that the trial writes.
Every price becomes a pair of borders: price / spread and price * spread. The spread should be the largest difference that the trial has seen
between two runs, two computers or two versions.
Lines that were not measured belong to another computer, the one of 2015. They are converted with the price that both have, SUM for each cell, and get
borders twice as wide on each side, because not every kind of work became quicker by the same factor. Without this a column of MAX would look ten times
dearer than a column of SUM only because nobody has measured MAX.
"machine" is not converted: compared with a computer of 2026 other ones need 0.8 to 8 times as long (own estimate; converted from the old line it would be 0.6 to 37,
and then no time could ever be shown). "cores_used" comes from the trial: how many times faster everything went on all cores.
A price that the trial could not take is still a guess in PRICES.json (its list "not measured"). Such a line never becomes "measured".
--every-version: the index lines hold for all versions of the program, and nothing is converted (only for comparing two counters)."""
import json, sys

RELATIVES = {'MIN': 'MAX', 'SMALL': 'LARGE', 'OR': 'AND', 'NOT': 'AND', 'RIGHT': 'LEFT', 'LEN': 'LEFT', 'YEAR': 'MONTH', 'DAY': 'MONTH', 'DATE': 'MONTH',
             'NOW': 'TODAY', 'RAND': 'TODAY', 'COLUMN': 'ROW', 'ROWS': 'ROW', 'INT': 'ABS', 'UPPER': 'TRIM', 'LOWER': 'TRIM', 'PROPER': 'TRIM', 'FIND': 'SEARCH',
             'ISNA': 'ISNUMBER', 'ISERROR': 'ISNUMBER', 'ISBLANK': 'ISNUMBER', 'ISTEXT': 'ISNUMBER', 'IFNA': 'IFERROR', 'ROUNDUP': 'ROUND', 'ROUNDDOWN': 'ROUND',
             'STDEV.S': 'STDEV', 'PERCENTILE.INC': 'PERCENTILE', 'RANK.EQ': 'RANK', 'QUARTILE': 'PERCENTILE', 'PRODUCT': 'SUM', 'WORKDAY': 'NETWORKDAYS',
             'EOMONTH': 'MONTH', 'EDATE': 'MONTH', 'CONCAT': 'TEXTJOIN', 'CONCATENATE': 'TEXTJOIN', 'MINIFS': 'MAXIFS', 'AVERAGEIFS': 'SUMIFS', 'AGGREGATE': 'SUBTOTAL'}
CLASSES = {'formula': 'formula', 'operator': 'operator'}


def option(name, other):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else other


def main():
    trial = json.load(open(sys.argv[1], encoding='utf-8'))
    notes, guessed = trial.get('notes', {}), set(trial.get('not measured', []))
    prices = {k: p for k, p in trial['prices'].items() if k not in guessed}
    spread = float(option('--spread', '1'))
    program, day = option('--program', '-'), option('--day', '-')
    every = '--every-version' in sys.argv
    for name, like in RELATIVES.items():
        for key in list(prices):
            head, _, tail = key.partition(' ')
            if head == like:
                prices.setdefault((name + ' ' + tail).strip(), prices[key])
    # Prices that the trial itself calls inexact get wider borders.
    wide = lambda key: max(spread, 1 + notes.get(key, {}).get('biggest error', 0), 3 if notes.get(key, {}).get('too short') else 1)
    line = lambda key, p, spread=None: line_with(key, p, spread or wide(key))
    line_with = lambda key, p, spread: '\t'.join([key] + ['%g' % x for a, b, c in [p] for v in (a, b, 0, c) for x in (v / spread, v * spread)][:4] + (['0', '0' if every else blank]) + ['%g' % (p[2] / spread), '%g' % (p[2] * spread)] + ['measured', program, day, ''])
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
