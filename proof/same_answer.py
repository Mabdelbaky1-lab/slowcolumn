"""The command line program and the web module must give the same answer, letter for letter.

    python3 -I same_answer.py ENGINE OTHER_ENGINE FOLDER_OR_FILE ..."""
import os, subprocess, sys
a, b, places = sys.argv[1], sys.argv[2], sys.argv[3:]
n = bad = 0
for p in places:
    for path in ([p] if os.path.isfile(p) else sorted(os.path.join(p, x) for x in os.listdir(p) if x.endswith('.xlsx'))):
        for more in (['--show', 'formulas'], ['--show', 'bare', '--program', '2016']):
            x, y = (subprocess.run([e, path, '--json', '--cores', '4', *more], capture_output=True, timeout=200) for e in (a, b))
            n += 1
            if x.stdout != y.stdout or x.returncode != y.returncode or not x.stdout:
                bad += 1
                i = next((i for i, (c, d) in enumerate(zip(x.stdout, y.stdout)) if c != d), 0)
                print('BAD', os.path.basename(path), more, x.returncode, y.returncode, x.stdout[max(0, i - 60):i + 40], y.stdout[max(0, i - 60):i + 40])
print('%d answers of both engines compared, %d differ' % (n, bad))
sys.exit(bad > 0)
