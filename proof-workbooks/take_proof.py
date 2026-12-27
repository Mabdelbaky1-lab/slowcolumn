#!/usr/bin/python3 -I
"""Takes the answers of the real program into core/offers.tsv.

    take_proof.py SAVED/same-result.xlsx SAVED/same-result-own-column.xlsx offers.tsv [--day 2026-12-28] [--write]

The two workbooks must have been opened in the real program and saved there: only then they hold results. Without --write it only says what it would do.
A kind of formula is "proven" when every line below that belongs to it came out as the model says, and when the lines without an expectation that are named
under "must be the same" say TRUE in column F. Everything else stays "not_yet", with the reason. Standard library only."""
import re, sys, zipfile
import xml.etree.ElementTree as ET
NS = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'
SUMS = [11, 12, 13, 14, 15, 18, 19, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 35, 36, 37, 38, 39, 40, 41, 42, 43, 64, 65, 66, 68, 74]
# kind: (workbook, lines that must come out as the model says, lines without an expectation that must be the same)
KINDS = {'running_total': ('own', [1, 2, 3, 4, 5], []), 'running_total_simple': ('main', [1, 2, 3, 4, 6], []), 'conditional_sum': ('main', SUMS, []),
         'conditional_count': ('main', SUMS + [69, 70, 71], []), 'asked_twice_na': ('main', [56], [72]), 'asked_twice_error': ('main', [], [57, 73])}


# Two spellings of one word (condition K21)
SPELLINGS = [32, 33, 82, 83, 84, 85, 86]


def answers(path):
    with zipfile.ZipFile(path) as z:
        names = z.namelist()
        shared = [''.join(t.text or '' for t in si.iter(NS + 't')) for si in ET.fromstring(z.read('xl/sharedStrings.xml'))] if 'xl/sharedStrings.xml' in names else []
        cells = {}
        for c in ET.fromstring(z.read('xl/worksheets/sheet1.xml')).iter(NS + 'c'):
            v, t = c.find(NS + 'v'), c.get('t')
            cells[c.get('r')] = ''.join(x.text or '' for x in c.iter(NS + 't')) if t == 'inlineStr' else None if v is None else shared[int(v.text)] if t == 's' else {'1': True, '0': False}[v.text] if t == 'b' else v.text
    rows = sorted(int(k[1:]) for k in cells if re.fullmatch(r'A\d+', k) and int(k[1:]) > 4)
    out = {int(float(cells['A%d' % r])): (cells.get('F%d' % r), cells.get('I%d' % r), cells.get('C%d' % r)) for r in rows}
    if cells.get('C1') is None or any(f is None or i is None for f, i, _ in out.values()):
        sys.exit('%s holds no results. Open it in the real program, wait until it has calculated, and save it.' % path)
    return cells['C1'], out


def judge(main, own):
    have, result = {'main': main, 'own': own}, {}
    for kind, (book, lines, same) in KINDS.items():
        why = []
        for n in lines + same:
            f, says, words = have[book].get(n, (None, 'missing', ''))
            if f is not True and n in same or n in lines and says != 'as we think':
                why.append('line %d (%s): %s, same result %s' % (n, words, says, f))
        result[kind] = why
    return result


def main():
    a = [x for x in sys.argv[1:] if not x.startswith('--')]
    day = sys.argv[sys.argv.index('--day') + 1] if '--day' in sys.argv else '-'
    a = [x for x in a if x != day]
    if len(a) != 3:
        sys.exit(__doc__)
    (version, m), (_, o) = answers(a[0]), answers(a[1])
    out, result = [], judge(m, o)
    for l in open(a[2], encoding='utf-8').read().split('\n'):
        k = l.split('\t')
        if k[0] in result:
            l = '\t'.join([k[0], 'not_yet' if result[k[0]] else 'proven', k[2], version, day])
            print('%-22s %s' % (k[0], '; '.join(result[k[0]]) or 'proven'))
        out.append(l)
    print('asked in: %s' % version)
    # No answer of the real program is thrown away. These lines block nothing, because the engine already refuses the case, but each one is worth reading.
    used = {('main' if b == 'main' else 'own', n) for b, lines, same in KINDS.values() for n in lines + same}
    print('\nLines without an expectation. The engine refuses all these cases today:')
    for book, have in (('main', m), ('own', o)):
        for n, (f, says, words) in sorted(have.items()):
            if says == 'new: read column F' and (book, n) not in used:
                print('  %-9s line %d (%s)' % ('the same' if f is True else 'DIFFERENT', n, words))
    odd = [(book, n, f, says, words) for book, have in (('main', m), ('own', o)) for n, (f, says, words) in sorted(have.items()) if says not in ('as we think', 'new: read column F') and (book, n) not in used]
    if odd:
        print('\nLines of version 1.1 in which the real program does not agree with our model. Repair the model before that version uses them:')
        for book, n, f, says, words in odd:
            print('  %s line %d (%s): %s, same result %s' % (book, n, words, says, f))
    spellings = [n for n, (f, says, words) in m.items() if n in SPELLINGS]
    if spellings and all(m[n][0] is True for n in spellings):
        print('\nK21 (two spellings of one word) is not needed: "=" and SUMIFS agree in all %d lines. It may go in a later version.' % len(spellings))
    elif spellings:
        print('\nK21 (two spellings of one word) is needed: %s.' % ', '.join('line %d' % n for n in spellings if m[n][0] is not True))
    if '--write' in sys.argv:
        open(a[2], 'w', encoding='utf-8').write('\n'.join(out))


if __name__ == '__main__':
    main()
