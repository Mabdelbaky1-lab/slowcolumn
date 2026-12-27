"""The command as people see it: letter for letter as stored, in both languages, and what must never happen in a terminal.

    python3 -I crates/cli/tests/words.py PROGRAM SAMPLES [--write]      SAMPLES: samples/out, with example/ and more/

crates/cli/tests/out holds the stored outputs. --write writes them again after a wanted change: read them then, line by line."""
import json, os, re, subprocess, sys, unicodedata
HERE = os.path.dirname(os.path.abspath(__file__))
TOP = os.path.normpath(os.path.join(HERE, '..', '..', '..'))
sys.path.insert(0, os.path.join(TOP, 'proof'))
from xlsx import Book, F, Sheet

program, samples = sys.argv[1:3]
OUT, WORK = os.path.join(HERE, 'out'), os.path.join(TOP, 'target', 'words')
os.makedirs(WORK, exist_ok=True)
os.makedirs(OUT, exist_ok=True)
PROJECT = json.load(open(os.path.join(TOP, 'project.json'), encoding='utf-8'))
MEASURED = ['--prices', os.path.join(TOP, 'proof', 'like-measured.tsv'), '--unproven', '--cores', '10']
bad = n = 0


def run(*args, lang='en', **more):
    env = {'LANG': 'en_US.UTF-8', 'PATH': os.environ['PATH'], **more}
    p = subprocess.run([program, *args, '--lang', lang], capture_output=True, timeout=60, env=env)
    return p.returncode, p.stdout.decode(), p.stderr.decode()


def must(ok, what, more=''):
    global bad, n
    n += 1
    if not ok:
        bad += 1
        print('BAD ', what, str(more)[:600])


def long(s):
    return sum(not unicodedata.combining(c) for c in s)


def nameless(text):
    """The name of the tool stands only where tools/rename.py writes it, so the stored outputs hold a stand-in"""
    for word, instead in ((PROJECT['address'].split('://')[-1].strip('/'), 'ADDRESS'), (PROJECT['command'], 'PROGRAM')):
        text = text.replace(word, instead)
    return text


def tidy(text, what):
    for l in text.splitlines():
        must(long(l) <= 80 or l.lstrip().startswith('='), 'longer than 80 places: ' + what, l)
        must(not re.search(r'[\x00-\x08\x0b-\x1f\x7f-\x9f\u200e\u200f\u202a-\u202e\u2066-\u2069]', l), 'a sign that steers the terminal: ' + what, repr(l))
        must('{' not in l or l.lstrip().startswith('='), 'an open hole: ' + what, l)


place = lambda name: os.path.join(samples, name + '.xlsx')
password = os.path.join(WORK, 'suppliers.xlsx')
from illnesses import with_a_password
open(password, 'wb').write(with_a_password()[0])
CASES = {
    'answer': (0, [place('example/example.%s'), *MEASURED]),
    'answer-today': (0, [place('example/example.%s'), '--cores', '10']),
    'answer-wait': (0, [place('example/example.%s'), '--wait', '40', *MEASURED]),
    'answer-bare': (0, [place('example/example.%s'), '--show', 'bare', *MEASURED]),
    'answer-all': (0, [place('12-healthy.%s'), '--all', '--wait', '40', *MEASURED]),
    'total': (0, [place('01-running-total.%s'), *MEASURED]),
    'searches': (0, [place('02-five-lookups.%s'), *MEASURED]),
    'each-change': (0, [place('04-always-again.%s'), *MEASURED]),
    'rules': (0, [place('05-copied-rules.%s'), *MEASURED]),
    'empty': (0, [place('06-empty-cells.%s'), *MEASURED]),
    'drawings': (0, [place('07-invisible-drawings.%s'), *MEASURED]),
    'names': (0, [place('08-dead-names.%s'), *MEASURED]),
    'links': (0, [place('10-other-files.%s'), *MEASURED]),
    'table': (0, [place('11-what-if-table.%s'), *MEASURED]),
    'macro': (0, [place('more/the_macro_that_may_always_run'), *MEASURED]),
    'check': (1, ['check', place('example/example.%s'), '--max-cells', '1000000', '--max-seconds', '2', '--max-size', '20kB', *MEASURED]),
    'check-good': (0, ['check', place('12-healthy.%s'), '--max-cells', '1000000', *MEASURED]),
    'check-unknown': (0, ['check', place('more/the_macro_that_may_always_run'), '--max-seconds', '60', *MEASURED]),
    'not-read': (2, [password]),
    'not-there': (2, ['nowhere.xlsx']),
    'no-limit': (2, ['check', 'nowhere.xlsx']),
    'help': (0, ['--help']),
}
stored = set(os.listdir(OUT))
for name, (end, args) in CASES.items():
    for lang in ('en', 'ar'):
        code, out, err = run(*[a % lang if '%s' in a else a for a in args], lang=lang)
        must(code == end, '%s.%s ends with %d and not %d' % (name, lang, code, end))
        must(bool(err) == (end == 2) and bool(out) != bool(err), '%s.%s: answers on the output, mistakes on the error output' % (name, lang))
        text, file = out or err, '%s.%s.txt' % (name, lang)
        tidy(text, file)
        text = nameless(text)
        if '--write' in sys.argv:
            open(os.path.join(OUT, file), 'w', encoding='utf-8').write(text)
        else:
            old = open(os.path.join(OUT, file), encoding='utf-8').read() if file in stored else ''
            must(old == text, 'another output than the stored one: ' + file, text)
        stored.discard(file)
must(not stored, 'stored outputs that belong to nothing', stored)

example = place('example/example.en')
# A terminal without such signs gets other bars, and nothing else changes.
plain, blocks = run(example, *MEASURED, LANG='C')[1], run(example, *MEASURED)[1]
must('#' in plain and '█' not in plain and re.sub('#+ *', '', plain) == re.sub('[█▏▎▍▌▋▊▉]+ *', '', blocks), 'bars without the signs for them', plain)
must(run(example, *MEASURED, LANG='ar_SA.UTF-8')[1] == blocks, '--lang is stronger than the surroundings')
p = subprocess.run([program, place('12-healthy.en')], capture_output=True, env={'LC_ALL': 'ar_SA.UTF-8', 'LANG': 'en_US.UTF-8'})
must('السبب' in p.stdout.decode(), 'LC_ALL is stronger than LANG')

# The report for programs holds nothing out of the cells unless somebody asks for it, the text for people does.
bare = json.loads(run(example, '--json')[1])
must(bare['shows'] == 'bare' and 'Paid' not in json.dumps(bare), '--json is bare')
must('Paid this quarter' in blocks and '=SUMPRODUCT' in blocks, 'the text shows formulas')
text = run(example, '--show', 'bare', *MEASURED)[1]
must('Report' not in text and '=SUM' not in text and 'Paid' not in text, '--show bare holds a word of the file', text)
text = run(example, '--show', 'names', *MEASURED)[1]
must('Report' in text and '=SUM' not in text, '--show names', text)

# Every way to call it wrongly ends with 2 and says so.
for args in (['--foo', 'x'], ['a', 'b'], [], ['x', '--wait', '0'], ['x', '--wait', 'nan'], ['x', '--wait'], ['x', '--program', '2013'], ['x', '--show', 'all'], ['check', 'x', '--max-size', '20 parsecs'],
             ['check', 'x', '--max-cells', '-1'], ['x', '--max-cells', '5'], ['check', 'x', '--all', '--max-cells', '5']):
    code, out, err = run(*args)
    must(code == 2 and not out and '--help' not in err and len(err) > 20, 'wrong call %s' % args, (code, out, err))
code, out, err = run(password, '--json')
must(code == 2 and json.loads(out)['problem']['code'] == 'password', 'the mistake as JSON', out)
code, out, _ = run('check', example, '--max-cells', '100', '--json')
must(code == 1 and json.loads(out)['over'] == ['max_cells'], 'check as JSON', out)
code, out, _ = run('check', example, '--max-seconds', '20', '--wait', '40', '--json', *MEASURED)
must(code == 1 and json.loads(out)['seconds'] == 40, 'check with an own time', out)

# Names that want to steer the terminal.
s = Sheet("a\u202eb'c\u200f").put('A', 1, '\u202e\u009b31mred').fill('A', 2, 9001, lambda r: r).fill('B', 2, 9001, lambda r: F('SUM($A$2:A%d)' % r, 1)).put('B', 1, 'x\u2066y')
s.fill('C', 2, 40, lambda r: F('MY\u200fMACRO(A%d)' % r, 1))
nasty = os.path.join(WORK, 'na\u202esty\x1b[31m.xlsx')
Book(s).save(nasty)
for lang in ('en', 'ar'):
    for more in ([], ['--all'], ['--wait', '5']):
        tidy(run(nasty, *more, lang=lang)[1], 'nasty names')
    tidy(run('check', nasty, '--max-cells', '1', lang=lang)[1], 'nasty file name')
print('%d looks at the command, %d wrong' % (n, bad))
sys.exit(bad > 0)
