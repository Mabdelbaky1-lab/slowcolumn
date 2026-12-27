"""The last gate before something becomes public. It looks at the two tables that a measurement in the real program has to fill, not at one opened file:
a file whose work nobody could measure (a search in an old program, another workbook, a macro) may honestly say "estimate" on a public page.

    python3 -I may_publish.py crates/core/prices.tsv crates/core/offers.tsv            says what is missing; ends with 0 (may) or 1 (may not)

  prices   the lines in MUST carry "measured", and all of them the same program and day
  offers   at least one running total and the conditional sum are "proven"; the other kinds may wait, then the tool shows no formula for them"""
import sys
MUST = ['cores_used', 'SUM', 'SUM running', 'SUMIFS =', 'COUNTIF =', 'COUNTIF >', 'COUNTIF running', 'SUMPRODUCT', 'MATCH exact', 'VLOOKUP exact', 'array compare text', 'array math']  # the same list as in table.rs


def missing(prices, offers):
    rows = lambda t: [l.split('\t') for l in t.split('\n') if l.strip() and not l.startswith('#')]
    line = {r[0]: r for r in rows(prices)}
    why = ['price "%s" is not measured' % k for k in MUST if k not in line or line[k][9] != 'measured']
    if not why and len({tuple(line[k][10:12]) for k in MUST}) > 1:
        why.append('the measured prices come from different runs')
    if not why and '-' in line['SUM'][10:12]:
        why.append('program or day of the measurement is missing')
    if 'NOT MEASURED' in prices.split('\n')[0]:
        why.append('this is the list for proofs, not a measurement')
    proven = {r[0] for r in rows(offers) if r[1] == 'proven'}
    if not proven & {'running_total', 'running_total_simple'}:
        why.append('no running total is proven in the real program')
    if 'conditional_sum' not in proven:
        why.append('the conditional sum is not proven in the real program')
    return why


if __name__ == '__main__':
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    why = missing(*(open(p, encoding='utf-8').read() for p in sys.argv[1:]))
    print('may be published' if not why else 'MAY NOT BE PUBLISHED\n  ' + '\n  '.join(why))
    sys.exit(bool(why))
