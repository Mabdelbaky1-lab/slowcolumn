#!/usr/bin/env python3
"""Does the example still show what it is for? After every new list of prices:  python3 check_example.py ENGINE PRICES.tsv FOLDER
Asked is the wanted ANSWER, never a number of seconds. ENGINE has to show unproven formulas too (proof/unproven.sh)."""
import json, os, subprocess, sys
engine, prices, folder = sys.argv[1:4]
bad = 0
for lang in ('en', 'ar'):
    ask = lambda p: json.loads(subprocess.run([engine, os.path.join(folder, p), '--json', '--show', 'formulas', '--prices', prices, '--program', '365', '--cores', '10'], capture_output=True, check=True).stdout)
    r, then = ask('example.%s.xlsx' % lang), ask('after/example.%s.xlsx' % lang)
    h, all_ = r['answer']['calculate_everything'], sum(c['seconds']['about'] for c in r['columns'])
    share = {c['id']: 100 * c['seconds']['about'] / all_ for c in r['columns']}
    by = {c['id']: c for c in r['columns']}
    also = [i for i in share if by[i]['verdict'] == 'candidate' and share[i] >= 5]
    want = {'one column, sure': h['code'] == 'one_column' and h['sure'] == 'sure', 'it makes people wait, without "may"': h['felt'] == 'yes', 'it is the sales column': h['columns'] == ['1!B'],
            'two more columns are slow, and none is a sliver': sorted(also) == ['1!C', '2!B'], 'the slowest has 50 to 75 percent': 50 <= share['1!B'] <= 75,
            'all three have another formula with the same result': all(by[i].get('better', {}).get('same_result') for i in ('1!B', '1!C', '2!B')), 'nothing waits after the repair': then['answer']['calculate_everything']['felt'] == 'no',
            'small enough for the page': os.path.getsize(os.path.join(folder, 'example.%s.xlsx' % lang)) < 120000}
    bad += sum(not v for v in want.values())
    print(lang, '%.1f s' % all_, ', '.join('%s %.0f %%' % (i, s) for i, s in sorted(share.items(), key=lambda x: -x[1])[:4]), h['seconds'], '->', 'right' if all(want.values()) else 'WRONG: ' + '; '.join(k for k, v in want.items() if not v))
sys.exit(bad > 0)
