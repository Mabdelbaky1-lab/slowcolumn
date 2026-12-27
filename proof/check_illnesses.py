"""Builds the small workbooks with one known illness each, asks the engine, and compares with the answer that must come out.

    python3 -I check_illnesses.py ENGINE FOLDER [name ...]

Each workbook is asked three times:
  narrow   prices that are known within a factor of 1.5 on each side, and a computer that is 1,000 times slower, so that a small file behaves like a big one
  wide     the prices of today with the same slow computer: here the engine may say "one of these", but never the opposite of the truth
  real     the prices of today and real computers
"""
import json, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from borders import crossed
import illnesses

engine, folder, only = sys.argv[1], sys.argv[2], sys.argv[3:]
os.makedirs(folder, exist_ok=True)


def machine(source, low, high, to):
    out = []
    for line in open(source, encoding='utf-8'):
        if line.startswith('machine\t'):
            c = line.split('\t')
            c[1], c[2] = str(low), str(high)
            line = '\t'.join(c)
        elif line.startswith('cores_used\t'):
            line = 'cores_used\t1\t1\t' + line.split('\t', 3)[3]    # the computer of the measurement counts too, so it gets one core as well
        out.append(line)
    open(to, 'w', encoding='utf-8').write(''.join(out))
    return to


narrow = machine(os.path.join(HERE, 'narrow-prices.tsv'), 1000, 1500, os.path.join(folder, 'narrow.tsv'))
wide = machine(os.path.join(HERE, 'estimated-prices.tsv'), 50, 3000, os.path.join(folder, 'wide.tsv'))


def ask(path, *more):
    p = subprocess.run([engine, path, '--json', '--show', 'formulas', '--cores', '1', *more], capture_output=True, timeout=30)
    return p.returncode, json.loads(p.stdout)


def close(a, b):
    return b is None or abs(a - b) <= max(0.5, 1e-9 * abs(b))


bad = checks = 0
for title, make in illnesses.ALL.items():
    if only and title not in only:
        continue
    book, want = make()
    path = os.path.join(folder, title + '.xlsx')
    wrong = []

    def test(ok, text):
        global checks
        checks += 1
        if not ok:
            wrong.append(text)

    if isinstance(book, bytes):
        open(path, 'wb').write(book)
        code, r = ask(path)
        test(code == 2 and r.get('problem', {}).get('code') == want['problem'], 'problem: %s' % r)
        r = None
    else:
        book.save(path)
        (c1, r), (c2, w), (c3, real) = ask(path, '--prices', narrow), ask(path, '--prices', wide), ask(path)
        test(c1 == c2 == c3 == 0, 'no answer: %s' % str(r)[:200])
        for prices, x in (('narrow', r), ('wide', w), ('real', real)):
            test(crossed(x) is None, 'borders with %s prices %s' % (prices, crossed(x)))
    if r and 'columns' in r:
        # a wide column entry stands for all the columns in it
        cols = {}
        for c in r['columns']:
            a, b = illnesses.__dict__['letters'], c['column']
            n0 = sum((ord(x) - 64) * 26 ** i for i, x in enumerate(reversed(c['column'])))
            n1 = sum((ord(x) - 64) * 26 ** i for i, x in enumerate(reversed(c['to_column'])))
            for n in range(n0, n1 + 1):
                cols['%d!%s' % (c['sheet'], a(n))] = c
        ans = r['answer']
        main = sorted(i for i, c in cols.items() if c['verdict'] == 'main')
        if 'code' in want:
            test(ans['calculate_everything']['code'] == want['code'], 'code %s, wanted %s' % (ans['calculate_everything']['code'], want['code']))
        if 'main' in want:
            test(main == sorted(want['main']), 'main %s, wanted %s' % (main, want['main']))
        if 'typing' in want:
            t = ans['after_every_change']['code']
            test(t == want['typing'] or want['typing'] == 'any', 'typing %s, wanted %s' % (t, want['typing']))
        if 'again' in want:
            test(ans['after_every_change']['formulas'] == want['again'], 'again %s, wanted %s' % (ans['after_every_change']['formulas'], want['again']))
        for i, (lo, hi) in want.get('reads', {}).items():
            x = cols[i]['cells_read'] if i in cols else {}
            test(x and close(x['least'], lo) and close(x['most'], hi), 'reads %s %s, wanted %s' % (i, x, (lo, hi)))
        for i, n in want.get('empties', {}).items():
            x = cols[i]['empty_cells_read']
            test(close(x['least'], n) and close(x['most'], n), 'empty %s %s, wanted %s' % (i, x, n))
        for i, n in want.get('until', {}).items():
            x = cols[i].get('cells_until_found') or {'least': -1, 'most': -1}
            test(close(x['least'], n) and close(x['most'], n), 'until %s %s, wanted %s' % (i, x, n))
        for i, ps in want.get('patterns', {}).items():
            have = [p['id'] for p in cols[i]['patterns']]
            test(all(p in have for p in ps) and (ps or not have), 'patterns %s %s, wanted %s' % (i, have, ps))
        for p in want.get('no_pattern', []):
            test(all(p not in [q['id'] for q in c['patterns']] for c in cols.values()), 'pattern %s must not be there' % p)
        for i, ks in want.get('checks', {}).items():
            have = {k['id']: k['holds'] for k in cols[i]['checks']}
            for k, v in ks.items():
                test(have.get(k) == v, 'check %s %s = %s, wanted %s' % (i, k, have.get(k), v))
        for i, n in want.get('different', {}).items():
            test(cols[i]['different_formulas'] == n, 'different %s' % cols[i]['different_formulas'])
        if 'together' in want:
            x = cols[want['main'][0]]
            test(len(x.get('together_with', [])) == want['together'] - 1, 'together with %s' % x.get('together_with'))
        found = {f['id']: f.get('count') for f in r['findings']}
        for f, n in want.get('findings', {}).items():
            test(f in found and (n is None or found[f] == n), 'findings %s, wanted %s %s' % (found, f, n))
        if want.get('no_findings'):
            test(not found, 'findings %s' % found)
        for k, v in want.get('settings', {}).items():
            test(r['settings'][k] == v, 'setting %s is %s' % (k, r['settings'][k]))
        o = r['order_of_calculation']
        if 'chain' in want:
            test(o['longest_chain'] == want['chain'], 'chain %s, wanted %s' % (o['longest_chain'], want['chain']))
        if 'circle' in want:
            test(o['circles'] == want['circle'], 'circle %s' % o['circles'])
        for k in want.get('not_known', []):
            test(k in r['not_known'], 'not known %s, wanted %s' % (r['not_known'], k))
        for k in want.get('beside', []):
            test(k in [b['kind'] for b in r['beside']], 'beside %s' % r['beside'])
        if 'each_time' in want:
            test(any(b.get('cells') == want['each_time'] for b in r['beside']), 'beside %s' % r['beside'])
        if 'opens' in want:
            test(ans['when_it_opens']['calculates'] == want['opens'], 'opens %s' % ans['when_it_opens'])
        if 'size' in want:
            test(r['size']['parts'][0]['kind'] == want['size'], 'size %s' % r['size']['parts'][:2])
        if 'formulas' in want:
            test(r['file']['formulas'] == want['formulas'], 'formulas %s' % r['file']['formulas'])
        if want.get('strict'):
            test(r['file']['strict'] is True, 'strict')
        if 'writer' in want:
            test(r['file']['written_by'] == want['writer'], 'writer %s' % r['file']['written_by'])
        for i, n in want.get('typing_into', {}).items():
            into = [t for t in r['typing'] if t['into'] == i]
            test(into and max(p['formulas'] for p in into[0]['places']) == n, 'typing into %s: %s, wanted %s' % (i, into, n))
        if want.get('readable'):
            test(all(c['formulas_not_understood'] == 0 and c['unknown_functions'] == 0 for c in cols.values()), 'not understood')
        for i in want.get('unknown', []):
            test(cols[i]['verdict'] == 'unknown', 'verdict %s %s, wanted unknown' % (i, cols[i]['verdict']))
        # With the wide prices: the reason is never called harmless, a healthy column is never blamed.
        wcols = {'%d!%s' % (c['sheet'], c['column']): c for c in w['columns']}
        for i in want.get('main', []) + want.get('ill', []):
            v = wcols.get(i) or cols[i]
            test(v['verdict'] in ('main', 'candidate'), 'with wide prices %s is called %s (%s)' % (i, v['verdict'], v['proof']))
        # On a computer that is a thousand times slower the only column of a file is rightly the reason, so this is asked for real computers.
        for i in want.get('healthy', []):
            for x in (real,):
                for c in x['columns']:
                    if '%d!%s' % (c['sheet'], c['column']) == i:
                        test(c['verdict'] != 'main', 'healthy %s is blamed' % i)
        if 'real_code' in want:
            test(real['answer']['calculate_everything']['code'] == want['real_code'], 'real: %s' % real['answer']['calculate_everything'])
    print('%-4s %-34s %s' % ('ok' if not wrong else 'BAD', title, '; '.join(wrong)[:900]))
    bad += bool(wrong)
print('%d workbooks, %d comparisons, %d workbooks do not agree' % (len(only or illnesses.ALL), checks, bad))
sys.exit(bad > 0)
