"""Time and memory of one engine for some files, each asked several times.   python3 -I measure.py ENGINE TIMES FILE [FILE ...]"""
import json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from memory import run
engine, times, files = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
for f in files:
    t, m, r = [], [], None
    for _ in range(times):
        _, out, e, memory = run([engine, f, '--json', '--time'], 200)
        e = e.decode()
        t.append(float(re.search(r'([\d.]+) s\b', e).group(1)))
        web = re.search(r'memory ([\d.]+) MB', e)
        m.append(float(web.group(1)) if web else memory)
        r = json.loads(out)
    print('%-24s %6.1f MB (%6.1f unpacked) %9d formulas: %s s, memory %.1f MB, %s' % (os.path.basename(f), os.path.getsize(f) / 1e6, r['file']['unpacked'] / 1e6, r['file']['formulas'], ' '.join('%.2f' % x for x in sorted(t)), max(m), r['answer']['calculate_everything']['code']))
