"""Time and memory of one engine for some files, each asked several times.   python3 -I measure.py ENGINE TIMES FILE [FILE ...]"""
import json, os, re, subprocess, sys
engine, times, files = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
for f in files:
    t, m, r = [], [], None
    for _ in range(times):
        p = subprocess.run(['/usr/bin/time', '-l', engine, f, '--json', '--time'], capture_output=True, timeout=200)
        e = p.stderr.decode()
        t.append(float(re.search(r'([\d.]+) s\b', e).group(1)))
        web = re.search(r'memory ([\d.]+) MB', e)
        m.append(float(web.group(1)) if web else int(re.search(r'(\d+)\s+maximum resident', e).group(1)) / 1e6)
        r = json.loads(p.stdout)
    print('%-24s %6.1f MB (%6.1f unpacked) %9d formulas: %s s, memory %.1f MB, %s' % (os.path.basename(f), os.path.getsize(f) / 1e6, r['file']['unpacked'] / 1e6, r['file']['formulas'], ' '.join('%.2f' % x for x in sorted(t)), max(m), r['answer']['calculate_everything']['code']))
