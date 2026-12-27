"""No formula leaves the engine that the real program has not confirmed. Every sample and every step of "show" is asked without --unproven, and the list of confirmed
kinds (core/offers.tsv) says what may be there.

    python3 -I gate.py PROGRAM FOLDER_WITH_THE_SAMPLES PRICES.tsv
    MODULE=FILE.wasm python3 -I gate.py proof/module.sh FOLDER_WITH_THE_SAMPLES PRICES.tsv --module

--module: the engine is the web module that is inside the page. It is asked for unconfirmed formulas too, and also with numbers for "show" that do not exist, and must
give none away. It gives only JSON."""
import glob, json, os, subprocess, sys
engine, folder, prices = sys.argv[1:4]
module = '--module' in sys.argv
HERE = os.path.dirname(os.path.abspath(__file__))
lines = [l.rstrip('\n').split('\t') for l in open(os.path.join(HERE, '..', 'crates', 'core', 'offers.tsv'), encoding='utf-8') if l.strip() and not l.startswith('#')]
proven = {l[0] for l in lines if l[1] == 'proven'}
seen = bad = known = shown = 0
ask = lambda path, *more: subprocess.run([engine, path, '--prices', prices, *more], capture_output=True, timeout=60).stdout.decode()
thin = lambda t: ''.join(t.split())  # the text for people breaks long formulas into lines
for path in sorted(glob.glob(os.path.join(folder, '*.xlsx'))):
    if not module:
        # What the program would write if nobody had to confirm it. Then the text for people is searched for exactly these formulas.
        secret = [b for b in (c.get('better', {}) for c in json.loads(ask(path, '--json', '--show', 'formulas', '--unproven'))['columns']) if 'write' in b]
        open_, secret = thin(ask(path, '--show', 'formulas', '--unproven')), {thin(b['write']): b['kind'] for b in secret}
        shown += any(f in open_ for f in secret)
    for show in ('bare', 'names', 'formulas') + (('3', '4294967295') if module else ()):
        r = json.loads(ask(path, '--json', '--show', show, *(['--unproven'] if module else [])))
        for b in (c['better'] for c in r['columns'] if 'better' in c):
            seen += 1
            known += b['kind'] in {l[0] for l in lines}
            may = r['shows'] == 'formulas' and b['same_result'] and b['kind'] in proven
            bad += ('write' in b) != may or b['proven'] != (b['kind'] in proven)
        if not module:
            text = thin(ask(path, '--show', show))
            bad += sum(f in text for f, kind in secret.items() if show != 'formulas' or kind not in proven)
if not module and not shown:
    bad += 1
    print('BAD  the text for people shows no better formula even with --unproven, so looking for them proves nothing')
print('%d places where a better formula is known, %d kinds confirmed, %d times something was shown that is not confirmed' % (seen, len(proven), bad))
sys.exit(bad > 0 or seen == 0 or known != seen)
