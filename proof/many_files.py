"""Asks the engine for every workbook below some folders (only reading them): no crash, no long wait, the form of the schema.

    python3 -I many_files.py ENGINE FOLDER [FOLDER ...]"""
import hashlib, json, os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from schema import SCHEMA, fits
engine, folders = sys.argv[1], sys.argv[2:]
seen, codes, writers, slow, bad, odd = set(), {}, {}, (0, ''), 0, []
for folder in folders:
    for where, _, names in os.walk(folder):
        for n in sorted(names):
            if not n.lower().endswith(('.xlsx', '.xlsm', '.xls', '.xlsb')):
                continue
            path = os.path.join(where, n)
            h = hashlib.sha256(open(path, 'rb').read()).digest()
            if h in seen:
                continue
            seen.add(h)
            t = time.time()
            p = subprocess.run([engine, path, '--json'], capture_output=True, timeout=60)
            used = time.time() - t
            slow = max(slow, (used, n))
            try:
                r = json.loads(p.stdout)
                e = fits(r, SCHEMA)
            except ValueError:
                r, e = {}, 'no JSON'
            if p.returncode not in (0, 2) or e:
                bad += 1
                print('BAD', path, p.returncode, e, p.stderr.decode()[:200])
                continue
            code = r['problem']['code'] + ' ' + r['problem']['place'] if 'problem' in r else 'answer: ' + r['answer']['calculate_everything']['code']
            codes[code] = codes.get(code, 0) + 1
            if 'file' in r:
                w = r['file']['written_by']
                writers[w] = writers.get(w, 0) + 1
            elif os.environ.get('LIST'):
                odd.append((code, n))
print('%d different files, %d bad' % (len(seen), bad))
for k, v in sorted(codes.items(), key=lambda x: -x[1]):
    print('%5d  %s' % (v, k))
print('written by', writers, ' slowest %.2f s %s' % slow)
for x in sorted(odd):
    print('  %-28s %s' % x)
