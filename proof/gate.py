"""No formula leaves the engine that the real program has not confirmed. Every sample and every step of "show" is asked without --unproven, and the list of confirmed
kinds (core/offers.tsv) says what may be there.   python3 -I gate.py ENGINE FOLDER_WITH_THE_SAMPLES PRICES.tsv"""
import glob, json, os, subprocess, sys
engine, folder, prices = sys.argv[1:4]
HERE = os.path.dirname(os.path.abspath(__file__))
lines = [l.rstrip('\n').split('\t') for l in open(os.path.join(HERE, '..', 'crates', 'core', 'offers.tsv'), encoding='utf-8') if l.strip() and not l.startswith('#')]
proven = {l[0] for l in lines if l[1] == 'proven'}
seen = bad = known = 0
for path in sorted(glob.glob(os.path.join(folder, '*.xlsx'))):
    for show in ('bare', 'names', 'formulas'):
        r = json.loads(subprocess.run([engine, path, '--json', '--show', show, '--prices', prices], capture_output=True, timeout=60).stdout)
        text = subprocess.run([engine, path, '--show', show, '--prices', prices], capture_output=True, timeout=60).stdout.decode()
        for b in (c['better'] for c in r['columns'] if 'better' in c):
            seen += 1
            known += b['kind'] in {l[0] for l in lines}
            may = show == 'formulas' and b['same_result'] and b['kind'] in proven
            bad += ('write' in b) != may or b['proven'] != (b['kind'] in proven) or (not may and 'instead:' in text)
print('%d places where a better formula is known, %d kinds confirmed, %d times something was shown that is not confirmed' % (seen, len(proven), bad))
sys.exit(bad > 0 or seen == 0 or known != seen)
