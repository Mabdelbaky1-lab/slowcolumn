"""python3 -I test_may_publish.py : the gate must hold in every half-finished state"""
import os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
from may_publish import MUST, missing
CORE = os.path.join(HERE, '..', 'crates', 'core')
read = lambda *p: open(os.path.join(HERE, *p), encoding='utf-8').read()
today, like, offers = read(CORE, 'prices.tsv'), read('like-measured.tsv'), 'running_total\tnot_yet\t-\nrunning_total_simple\tproven\t-\nconditional_sum\tproven\t-'
real = like.split('\n', 1)[1]
rust = read(CORE, 'src', 'table.rs'); a = rust.index('const MUST'); rust = rust[a:rust.index('];', a)]
cases = [('today', bool(missing(today, read(CORE, 'offers.tsv'))), True), ('measured and proven', bool(missing(real, offers)), False), ('the list for proofs', bool(missing(like, offers)), True),
         ('nothing proven', bool(missing(real, read(CORE, 'offers.tsv').replace('\tproven', '\tnot_yet'))), True), ('two runs mixed', bool(missing(real.replace('2026-12-27', '2026-12-28', 1), offers)) if real.count('2026-12-27') else None, True),
         ('one line is only read', bool(missing('\n'.join(l.replace('\tmeasured\t', '\tread\t') if l.startswith('SUMIFS =\t') else l for l in real.split('\n')), offers)), True),
         ('the same list in Rust', all('"%s"' % k in rust for k in MUST) and rust.count('"') == 2 * len(MUST), True)]
bad = sum(have != want for _, have, want in cases)
for words, have, want in cases: print('%-4s %s' % ('ok' if have == want else 'BAD', words))
print('%d of %d wrong' % (bad, len(cases))); sys.exit(bad > 0)
