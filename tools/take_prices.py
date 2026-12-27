"""Takes the prices of a trial in the real Excel over into the engine, or says why it does not. It starts no Excel.

    python3 -I tools/take_prices.py RUN --judge against_excel.py --trial FOLDER --computer "ITS NAME"            only says what it would do
    ... --write                                       and writes crates/core/prices.tsv, proof/like-measured.tsv and docs/prices.md
    ... --into FOLDER                                 writes into another copy of the project. Only there a rehearsal (no real Excel) is taken, to try the way
    python3 -I tools/take_prices.py --page [--check]  writes docs/prices.md from crates/core/prices.tsv, or asks whether it still agrees

RUN is the folder of one trial, with verdict.json, results.json and prices-measured.json. Nothing is written there.
A list is taken only when all of this is true:
  1. the trial says GO or PRICES, came to its end, and was made with the real Excel;
  2. the twelve lines behind nearly every slow workbook were measured (proof/may_publish.py);
  3. the tool itself, with this list, names the columns that Excel calls the worst (--judge: against_excel.py, which needs the workbooks of the trial).
The engine has to be built before (cargo build --release). Afterwards: build again, all proofs, and look at the list that is printed at the end."""
import json, os, re, subprocess, sys, tempfile
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
sys.path.insert(0, os.path.join(ROOT, 'proof'))
from may_publish import MUST
ESTIMATES = os.path.join(ROOT, 'proof', 'estimated-prices.tsv')   # the list before any measurement: a measured list must never be converted a second time
option = lambda name: sys.argv[sys.argv.index(name) + 1] if name in sys.argv else None
read = lambda p: open(p, encoding='utf-8').read()


def refuse(*why):
    sys.exit('NOT TAKEN\n  ' + '\n  '.join(why))


def rows(table):
    return [l.split('\t') for l in table.split('\n') if l.strip() and not l.startswith('#')]


# ---- the page for people ---------------------------------------------------------------------------------------------------------------
WHAT = {'machine': 'other computers', 'cores_used': 'all cores together', 'formula': 'every formula', 'value': 'a value out of another cell', 'operator': 'one + - * / & or comparison', 'function': 'any other small function',
        'text': 'any other text function', 'read': 'any other function that reads an area', 'compare': 'any other condition', 'compare_pattern': 'a condition with * or ?', 'search': 'any other exact search',
        'index_compare': 'a condition, when an index is there', 'index_search': 'an exact search, when an index is there', 'step': 'one halving in a sorted list', 'array': 'any other work with arrays', 'sort': 'sorting, for each halving',
        'solve': 'trial and error, such as IRR', 'pivot': 'asking a pivot table', 'outside': 'waiting for another program or the internet', 'unknown': 'a function that is not known, such as a macro', 'link': 'a cell in another workbook'}
TAILS = {'running': 'the area grows from row to row', 'exact': 'exact search', 'exact number': 'exact search among numbers', 'sorted': 'search in a sorted list', '*': 'a pattern with * or ?', '=': 'an equal value',
         '= number': 'an equal number', '>': 'larger, smaller or not equal'}


def number(x):
    if x == '-':
        return 'no limit'
    x = float(x)
    return '0' if x == 0 else '{:,.0f}'.format(x) if x >= 100 else '%.3g' % x


def pair(r, i):
    low, high = number(r[i]), number(r[i + 1])
    return low if low == high else low + ' to ' + high


def name(key):
    if key in WHAT:
        return WHAT[key]
    head, _, tail = key.partition(' ')
    return '`%s`%s' % (head, ', ' + TAILS.get(tail, tail) if tail else '') if head.isupper() else key


def page(table):
    lines = rows(table)
    line = {r[0]: r for r in lines}
    missing = [k for k in MUST if k not in line or line[k][9] != 'measured']
    taken = re.search(r'^# taken: (.*)$', table, re.M)
    out = ['# What one piece of work costs', '',
           '<!-- Made by tools/take_prices.py --page from crates/core/prices.tsv. Do not change it by hand. -->', '',
           json.loads(read(os.path.join(ROOT, 'project.json')))['name'] + ' counts the work in your file: how many cells every formula reads. To turn this work into time it needs a price for each kind of work. This page shows all of them.', '']
    if missing:
        out += ['**These prices are estimates. None of them was measured in the real Excel yet.** They come from pages of 2007 to 2015 and from our own judgement, and the two ends of each price are far apart on purpose. '
                'That is why the tool often says "one of these columns" and not "this column".' if len(missing) == len(MUST) else
                '**Only some of these prices were measured in the real Excel.** Still estimates: %s.' % ', '.join(name(k) for k in missing), '']
    else:
        s = line['SUM']
        d = dict(x.split('=', 1) for x in taken[1].split('; ')) if taken else {}
        out += ['Measured in Excel %s on %s%s. A line that is not marked as measured is an estimate, converted to the same computer, with borders twice as far apart.' % (s[10], s[11], ', on a ' + d['computer'] if 'computer' in d else ''), '']
        if d.get('verdict') == 'PRICES':
            out += ['Our first guess, written down before the test, was **wrong**: with it the calculation did not name the columns that Excel needed the most time for. The measurement repaired it.', '']
        out += ['Other computers and other versions need another time. In our calculation they need %s times as long as this one, which is an estimate.' % pair(line['machine'], 1), '']
    out += ['## How to read the table', '', '- All prices are nanoseconds on **one** core. A nanosecond is a billionth of a second: 60,000 formulas that read 30,000 cells each, at 1 nanosecond for a cell, need 1.8 seconds.',
            '- Every price has two ends. The true one should lie between them. Only a column that is the slowest for every mixture of prices between these ends is called "sure".',
            '- "Each empty cell" counts only cells between filled ones. Whole columns such as `A:A` end at the last used row.', '- "Each row of an index" is paid once for a whole column of formulas, not for each formula.', '- "No limit": nobody can know it from the file.', '',
            '| Work | each call | each cell | each empty cell | each row of an index | basis |', '|---|---|---|---|---|---|']
    basis = {'measured': '**measured**', 'read': 'published', 'own': 'own estimate'}
    skip = ('machine', 'cores_used', 'since_search', 'since_compare', 'noticed', 'noticed_typing')
    for r in lines:
        if r[0] not in skip:
            out.append('| %s | %s | %s |' % (name(r[0]).replace('|', '\\|'), ' | '.join(pair(r, i) for i in (1, 3, 5, 7)), basis[r[9]]))
    out += ['', '## Other numbers', '',
            '- Other computers: %s times as long as %s (%s).' % (pair(line['machine'], 1), line['machine'][10] if 'measurement' in line['machine'][10] else 'the computer of 2015 to which the prices belong', basis[line['machine'][9]].strip('*')),
            '- All cores together: %s times as fast as one core (%s).' % (pair(line['cores_used'], 1), basis[line['cores_used'][9]].strip('*')),
            '- Excel for Windows keeps an index for exact searches from build %s on, and for conditions from build %s on ([Microsoft](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements)).' % (line['since_search'][1], line['since_compare'][1]),
            '- A wait is felt from %s ms on, and always above %s ms. After a single change: from %s ms on, always above %s ms.' % (*map(number, line['noticed'][1:3]), *map(number, line['noticed_typing'][1:3])), '',
            '## Where the estimates come from', '', '- [Full column references and the used range](https://fastexcel.wordpress.com/2015/12/12/excel-full-column-references-and-used-range-good-idea-or-bad-idea/), FastExcel, 2015',
            '- [Improving calculation performance](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-improving-calculation-performance), Microsoft',
            '- [Performance and limit improvements](https://learn.microsoft.com/en-us/office/vba/excel/concepts/excel-performance/excel-performance-and-limit-improvements), Microsoft', '',
            'The reason for each line stands in [`crates/core/prices.tsv`](../crates/core/prices.tsv). The command line takes another list with `--prices FILE`.', '']
    return '\n'.join(out)


# ---- from the trial --------------------------------------------------------------------------------------------------------------------
def take():
    run, judge, trial, computer, into, write = sys.argv[1], option('--judge'), option('--trial'), option('--computer'), option('--into'), '--write' in sys.argv
    target = into or ROOT
    try:
        verdict, results = (json.loads(read(os.path.join(run, f)).lstrip('\ufeff')) for f in ('verdict.json', 'results.json'))
    except (OSError, ValueError) as e:
        refuse('this is no folder of a finished trial: %s' % e)
    rehearsal = 'stand-in' in results.get('excel', '') or 'REHEARSAL' in results.get('about', '') or 'rehearsal' in os.path.basename(os.path.abspath(run))
    if rehearsal and (not into or os.path.realpath(into) == os.path.realpath(ROOT)):
        refuse('this was a rehearsal with a stand-in for Excel: it says nothing about the real one')
    if verdict['verdict'] not in ('GO', 'PRICES'):
        refuse('the trial says %s. PLAN.md, chapter 7, says what to do then' % verdict['verdict'])
    prices = os.path.join(run, 'prices-measured.json')
    if results.get('stopped') or not os.path.exists(prices):
        refuse('the trial did not come to its end: ' + str(results.get('stopped') or 'no list of prices'))
    if not computer:
        refuse('--computer is missing: on which computer was it measured? People read this')
    drift = results.get('drift')
    if not drift:
        refuse('the trial did not measure the same work twice, so nobody knows how exact it is')
    spread, program, day = max(1.25, drift, 1 / drift), re.sub(r'\s+', ' ', results['excel']), results['started'][:10]
    with tempfile.TemporaryDirectory() as folder:
        new = os.path.join(folder, 'new.tsv')
        subprocess.run([sys.executable, '-I', os.path.join(ROOT, 'proof', 'prices_from_trial.py'), prices, ESTIMATES, new, '--spread', '%g' % spread, '--program', program, '--day', day, '--computer', 'the computer of the measurement'], check=True)
        table = read(new)
        line = {r[0]: r for r in rows(table)}
        missing = [k for k in MUST if k not in line or line[k][9] != 'measured']
        print('%s, Excel %s, %s. Borders: %.2f times cheaper and dearer. %d lines measured, %d not.' % (verdict['verdict'], program, day, spread, sum(r[9] == 'measured' for r in line.values()), sum(r[9] != 'measured' for r in line.values())))
        if missing:
            refuse('these prices were not measured: ' + ', '.join(missing))
        if not judge or not trial:
            refuse('nobody asked the tool itself yet: --judge against_excel.py --trial FOLDER')
        engine = os.path.join(ROOT, 'target', 'release', json.loads(read(os.path.join(ROOT, 'project.json')))['command'])
        asked = subprocess.run([sys.executable, '-I', judge, engine, trial, folder, run], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        print(asked.stdout.decode().rstrip())
        if asked.returncode:
            refuse('with these prices the tool does not name the columns that Excel calls the worst, or blames a wrong one')
    if not write:
        print('It could be taken: the same again with --write')
        return
    table = '# taken: verdict=%s; computer=%s; spread=%.2f\n' % (verdict['verdict'], computer, spread) + table
    for place, text in (('crates/core/prices.tsv', table), ('proof/like-measured.tsv', table), ('docs/prices.md', page(table))):
        open(os.path.join(target, place), 'w', encoding='utf-8').write(text)
        print('written ', place)
    keys = lambda k: ', '.join('%s %s' % (x, 'keeps an index' if float(line[x][8]) > 0 else 'reads every cell') for x in k if x in line and line[x][9] == 'measured')
    print('To look at now:\n  ' + '\n  '.join([
        'build again, then all proofs, then proof/fixtures.py ... --write',
        'on this computer: ' + keys(['MATCH exact', 'VLOOKUP exact', 'SUMIFS =', 'COUNTIF =', 'COUNTIF >']) + '. When Windows is different, it needs a list of its own',
        'searches with * or ?: ' + (', '.join('%s %s ns for each cell' % (k, pair(line[k], 3)) for k in ('VLOOKUP *', 'MATCH *') if k in line) or 'not measured'),
        'the two borders of "hardly" in answer.rs: a fifth, and six times',
        'the sizes of the samples 1, 3, 4 and 11 and of the example (proof/samples_truth.py and samples/check_example.py say which): set the wanted answer, never seconds']))


if __name__ == '__main__':
    if sys.argv[1:2] == ['--page']:
        text, place = page(read(os.path.join(ROOT, 'crates', 'core', 'prices.tsv'))), os.path.join(ROOT, 'docs', 'prices.md')
        if '--check' in sys.argv:
            same = os.path.exists(place) and read(place) == text
            print('docs/prices.md agrees with the list' if same else 'BAD  docs/prices.md is older than the list: python3 -I tools/take_prices.py --page')
            sys.exit(not same)
        open(place, 'w', encoding='utf-8').write(text)
    elif len(sys.argv) < 2 or sys.argv[1].startswith('-'):
        sys.exit(__doc__)
    else:
        take()
