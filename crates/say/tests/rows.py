"""Every sentence that the tool can say about a file is reached by a workbook, and is true there.

    python3 -I crates/say/tests/rows.py PROGRAM [FOLDER] [--list] [--say]

PROGRAM is the command. FOLDER keeps the workbooks (target/rows). --list also shows which workbook reaches which sentence, --say what each one says.
Asked are the workbooks of proof/illnesses.py and proof/blame.py, which are small and have one known illness each, and those below, which are made for one
sentence. A small file becomes a slow one with a table of prices for a slow computer: nothing else about it changes."""
import csv, json, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__))
TOP = os.path.normpath(os.path.join(HERE, '..', '..', '..'))
sys.path[:0] = [HERE, os.path.join(TOP, 'proof')]
import blame, illnesses, own_books
from schema import SCHEMA, fits

args = [a for a in sys.argv[1:] if not a.startswith('--')]
program, folder = args[0], args[1] if len(args) > 1 else os.path.join(TOP, 'target', 'rows')
os.makedirs(folder, exist_ok=True)
TEXTS = {r[0]: r[1:3] for r in csv.reader(open(os.path.join(TOP, 'texts.csv'), encoding='utf-8'))}
holes = lambda text: set(re.findall(r'\{(\w+)\}', text))


def machine(source, low, high):
    to = os.path.join(folder, '%s-%s-%s.tsv' % (os.path.basename(source)[:-4], low, high))
    blame.narrowed(low, high, source, to)
    return to


like, narrow = os.path.join(TOP, 'proof', 'like-measured.tsv'), os.path.join(TOP, 'proof', 'narrow-prices.tsv')
today = os.path.join(TOP, 'crates', 'core', 'prices.tsv')
def dear(source, times):
    """Every step costs so many times more: a small file with the times of a large one"""
    to, out = os.path.join(folder, 'heavy.tsv'), []
    for line in open(source, encoding='utf-8'):
        c = line.split('\t')
        if len(c) > 9 and not line.startswith(('#', 'machine', 'cores_used', 'since_', 'noticed')):
            c[1:9] = [x if x == '-' else repr(float(x) * times) for x in c[1:9]]
        out.append('\t'.join(c))
    open(to, 'w', encoding='utf-8').write(''.join(out))
    return to


# Name: prices, cores, more. "slow" and "some" are the measured list on a computer that is so many times slower.
WAYS = {
    'today': ['--cores', '10'],
    # The list from before any measurement: the sentences for it stay, because an old Excel and links to other files still rest on it
    'guess': ['--prices', os.path.join(TOP, 'proof', 'estimated-prices.tsv'), '--cores', '10'],
    'like': ['--prices', like, '--cores', '10', '--unproven'],
    'proof': ['--prices', like, '--cores', '10'],
    'some': ['--prices', machine(like, 20, 200), '--cores', '10', '--unproven'],
    'slow': ['--prices', machine(like, 1000, 3000), '--cores', '10', '--unproven'],
    'heavy': ['--prices', dear(like, 5000), '--cores', '10', '--unproven'],
    'exact': ['--prices', machine(narrow, 1000, 1500), '--cores', '1', '--unproven'],
    'faint': ['--prices', machine(narrow, 30, 45), '--cores', '1', '--unproven'],
    'wide': ['--prices', machine(today, 50, 3000), '--cores', '1'],
    'old': ['--prices', machine(narrow, 1000, 1500), '--cores', '1', '--program', '2016'],
}

books = {}
for source in (illnesses.ALL, blame.ALL, own_books.ALL):
    for name, make in source.items():
        made = make()
        books[name] = made[0] if isinstance(made, tuple) else made
for name, book in books.items():
    path = os.path.join(folder, name + '.xlsx')
    open(path, 'wb').write(book) if isinstance(book, bytes) else book.save(path)


def ask(job):
    name, way = job
    p = subprocess.run([program, os.path.join(folder, name + '.xlsx'), '--json', '--show', 'formulas', *WAYS[way]], capture_output=True, timeout=60)
    return job, json.loads(p.stdout)


def words_in(l):
    """The key of a line, and of the texts that stand in its holes"""
    yield l['key']
    for v in l['with'].values():
        yield from [v['text']] if 'text' in v else v.get('texts', [])


def lines(x):
    """Every line in an answer: a key and the values for its holes"""
    if isinstance(x, dict):
        if set(x) == {'key', 'with'}:
            yield x
        else:
            for v in x.values():
                yield from lines(v)
    elif isinstance(x, list):
        for v in x:
            yield from lines(v)


def wrong_lines(say):
    for l in lines(say):
        if l['key'] not in TEXTS:
            yield 'no text ' + l['key']
            continue
        need = holes(TEXTS[l['key']][0])
        for v in l['with'].values():
            for k in [v['text']] if 'text' in v else v.get('texts', []):
                need |= holes(TEXTS[k][0]) if k in TEXTS else {'NO TEXT ' + k}
            if 'count' in v and v['count'] + '.many' not in TEXTS and v['count'] + '.other' not in TEXTS:
                yield 'no text ' + v['count']
        if need != set(l['with']):
            yield '%s: holes %s, values %s' % (l['key'], sorted(need), sorted(l['with']))


CONDITIONS = {'product.check.numbers': 'K1 K7 K18', 'product.check.empty': 'K2 K5', 'product.check.words': 'K3 K4', 'product.check.errors': 'K6', 'product.check.plain': 'K14 K16', 'product.check.exact': 'K15 K19',
              'product.check.compare': 'K17', 'grow.check.start': 'K11', 'grow.check.table': 'K12'}


def untrue(r):
    """What no answer may ever say, whatever stands in the file"""
    say, E, A = r['say'], r['answer']['calculate_everything'], r['answer']['after_every_change']
    first, then, by = say['first']['key'], [l['key'] for l in say['then']], {c['id']: c for c in r['columns']}
    fine = first in ('ans.fine', 'ans.none')
    if fine != say['not_the_reason'] or fine != (say['card'][0]['key'] == 'card.head.fine'):
        yield 'sentence, card and not_the_reason do not agree'
    if fine and (E['felt'] != 'no' or 'columns_with_unknown_time' in E['but'] or r['file']['macros'] or say['advice'] or say['marks']):
        yield 'the file is cleared, but something speaks against it'
    if fine and any(l['key'] in ('also.shared.do', 'also.protected.do', 'also.hyperlinks.do', 'also.lists.do', 'also.comments.do', 'also.styles.do', 'also.formats.do', 'also.refresh.do', 'out.view.do') for l in lines(say['also'])):
        yield 'the file is cleared, and further down stands what makes it slow'
    if r['typing_calculates'] == 'when_asked' and any(l['key'] in ('offset.title', 'offset.why', 'today.why', 'random.why', 'again.why', 'product.again') for l in lines(say['advice'])):
        yield 'calculated by hand, but something is said to happen after every change'
    if not all(l['key'].startswith('card.') for l in say['card']) or not 1 <= len(say['card']) <= 2:
        yield 'the card'
    if any(k in v for l in say['card'] for v in l['with'].values() for k in ('sheet', 'columns', 'cell', 'formula')):
        yield 'the card points into the file'
    unknown = any(c['verdict'] == 'unknown' for c in r['columns'])
    if unknown and not (first.startswith('ans.unknown') or 'but.unknown' in then) and say['view'] == 'everything':
        yield 'silent about a column of unknown time'
    for l in lines(say['first']):
        if 'sheet' in l['with'] and 'each' in l['with'] and 'col' in l['with']:
            for c in l['with']['col']['columns']:
                if not by[c.split(':')[0]]['after_every_change']['formulas']:
                    yield 'said to be repeated, but it is not surely: ' + c
    if ('measured' in TEXTS.get(first, ['', ''])[0] or first == 'ans.hardly') and r['prices']['state'] == 'estimate':
        yield 'speaks of a measurement that nobody has made'
    if (r['prices']['state'] == 'none') != ('times' not in say):
        yield 'a sentence about times without a time'
    for x in say['advice']:
        if 'column' not in x:
            continue
        c, offer = by[x['column']], x['offer']['is']
        holds, b = {k['id']: k['holds'] for k in c['checks']}, c.get('better')
        if (offer == 'formula') != bool(b and 'write' in b):
            yield 'the advice says %s, the engine something else' % offer
        if offer in ('unproven', 'broken') and (x['how'] or x['checked'] or x['later'] or 'warn' in x):
            yield 'speaks about a formula that is not shown'
        if offer == 'broken' and not x['broken']:
            yield 'broken, and no reason'
        for l in x['checked']:
            for k in CONDITIONS.get(l['key'], '').split():
                if k in b['needs'] and holds.get(k) is not True:
                    yield 'a tick for %s, which does not hold' % k
                if k not in b['needs'] and not any(o in b['needs'] for o in CONDITIONS[l['key']].split()):
                    yield 'a tick for %s, which is not needed' % k
        if b and b['kind'] == 'running_total_simple' and offer == 'formula' and 'warn' not in x:
            yield 'the plain running total without its warning'
    marked = {m['column'] for m in say['marks'] if {m['everything'], m['after_each_change']} & {'worst', 'slow'}}
    if marked != {x['column'] for x in say['advice'] if 'column' in x}:
        yield 'marked columns and advices are not the same'
    if len([l for l in say['sheets'] if l['key'] in ('who.by', 'who.none')]) != len(r['sheets']):
        yield 'sheets'
    if r['size']['parts'] and sum(b['bytes'] for b in say['big']) != sum(p['bytes'] for p in r['size']['parts']):
        yield 'the parts of the file do not add up'


bad, reached, said = 0, {}, {}
jobs = [(n, w) for n in books for w in WAYS]
with ThreadPoolExecutor(6) as pool:
    for (name, way), r in pool.map(ask, jobs):
        if 'problem' in r:
            continue
        wrong = [w for w in [fits(r, SCHEMA)] if w] + list(wrong_lines(r['say'])) + list(untrue(r))
        for l in lines(r['say']):
            for k in words_in(l):
                reached.setdefault(k, (name, way))
        said[name, way] = r['say']
        if name in own_books.NO_FORMULA and any((c.get('better') or {}).get('same_result') for c in r['columns']):
            wrong.append('a new formula is offered, and nobody knows whether it gives the same result')
        if wrong:
            bad += 1
            print('BAD ', name, way, '; '.join(map(str, wrong))[:400])

# Row by row: these workbooks must give exactly these sentences.
for (name, way), want in own_books.WANT.items():
    say = said.get((name, way))
    got = [l['key'] for l in [say['first'], *say['then']]] if say else None
    if got != want.split():
        bad += 1
        print('BAD ', name, way, 'says', got, 'and not', want)

if '--say' in sys.argv:
    for (name, way), say in said.items():
        print('%-48s %-6s %s' % (name, way, ' '.join(l['key'] for l in [*say['notes'], say['first'], *say['then']])))


# The answers for the samples and the example, which proof/fixtures.py keeps true.
for kind in ('today', 'measured'):
    for f in sorted(os.listdir(os.path.join(TOP, 'fixtures', kind))):
        for l in lines(json.load(open(os.path.join(TOP, 'fixtures', kind, f), encoding='utf-8'))['say']):
            for k in words_in(l):
                reached.setdefault(k, (f, 'fixtures'))
SRC = os.path.join(TOP, 'crates', 'say', 'src')
used = {k for f in ('first.rs', 'advice.rs', 'rest.rs') for k in re.findall(r'"([a-z]+(?:\.[a-zA-Z0-9]+)+)"', open(os.path.join(SRC, f), encoding='utf-8').read())} & set(TEXTS)


def wanted(key):
    return key.split('.')[0] in ('ans', 'but', 'break', 'note') or key.startswith(('card.head', 'ask.start')) or key in used


left = [k for k in TEXTS if wanted(k) and k not in reached and k not in own_books.NOT_HERE]
if '--list' in sys.argv:
    for k in TEXTS:
        if k in reached:
            print('%-34s %s, %s' % (k, *reached[k]))
for k in left:
    bad += 1
    print('BAD ', 'no workbook reaches', k)
for k in own_books.NOT_HERE:
    if k in reached or k not in TEXTS:
        bad += 1
        print('BAD ', k, 'stands in the list of sentences that nothing reaches, but', reached.get(k, 'it does not exist'))
print('%d answers, %d sentences reached, %d wrong' % (len(said), len(reached), bad))
sys.exit(bad > 0)
