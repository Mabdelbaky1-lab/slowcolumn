"""The answers of the engine that stand in fixtures/, so that sentences and page can be written and tested without a build. A stand-in can never be kinder than the
engine: every run asks the engine again and compares, and every answer must have the form of the schema.

    python3 -I proof/fixtures.py PROGRAM SAMPLES            ends with 1 when an answer is another one
    python3 -I proof/fixtures.py PROGRAM SAMPLES --write    writes them again, after a wanted change

PROGRAM is the real program, without --unproven. SAMPLES holds the 24 samples, example/ and more/ (tests/more_workbooks.py).
  fixtures/today      the prices that are built in, and only formulas that are confirmed
  fixtures/guess      the list from before any measurement, for a few workbooks: an old Excel and a link to another file still rest on such prices
  fixtures/measured   proof/like-measured.tsv, as the list looks after a measurement, and all formulas, as if they were confirmed"""
import glob, json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from schema import SCHEMA, fits
program, samples = sys.argv[1:3]
write = '--write' in sys.argv
OUT = os.path.join(HERE, '..', 'fixtures')
FEW = ('example', '01-', '04-', '12-')
MORE = {'today': [], 'guess': ['--prices', os.path.join(HERE, 'estimated-prices.tsv')], 'measured': ['--prices', os.path.join(HERE, 'like-measured.tsv'), '--unproven']}
files = sorted(p for pattern in ('*.xlsx', 'example/*.xlsx', 'more/*.xls[xm]') for p in glob.glob(os.path.join(samples, pattern)))
bad = n = 0
names = [os.path.splitext(os.path.basename(p))[0] for p in files]
if len(files) != 40 or len(set(names)) != 40:
    sys.exit('BAD  %d workbooks instead of 40: python3 -I tests/more_workbooks.py %s' % (len(files), samples))
for kind, more in MORE.items():
    os.makedirs(os.path.join(OUT, kind), exist_ok=True)
    there = {os.path.splitext(f)[0] for f in os.listdir(os.path.join(OUT, kind))}
    for path, name in zip(files, names):
        if kind == 'guess' and not name.startswith(FEW):
            continue
        r = json.loads(subprocess.run([program, path, '--json', '--show', 'formulas', '--cores', '10', *more], capture_output=True, timeout=60).stdout)
        n += 1
        wrong = fits(r, SCHEMA)
        place = os.path.join(OUT, kind, name + '.json')
        if write and not wrong:
            open(place, 'w', encoding='utf-8').write(json.dumps(r, ensure_ascii=False, indent=1) + '\n')
        elif not wrong:
            old = json.load(open(place, encoding='utf-8')) if name in there else None
            if old != r:
                wrong = 'another answer than the stored one' if old else 'is not stored'
        there.discard(name)
        if wrong:
            bad += 1
            print('BAD ', kind, name, wrong)
    for name in sorted(there):
        bad += 1
        print('BAD ', kind, name, 'belongs to no workbook')
print('%d answers %s, %d bad' % (n, 'written' if write else 'compared', bad))
sys.exit(bad > 0)
