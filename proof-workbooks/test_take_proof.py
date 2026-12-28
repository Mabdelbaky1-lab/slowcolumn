#!/usr/bin/python3 -I
"""take_proof.py against workbooks as the real program would save them: results in every cell, words in a table of their own. python3 -I test_take_proof.py"""
import importlib.util, os, re, subprocess, sys, tempfile, zipfile
HERE = os.path.dirname(os.path.abspath(__file__))
def save(source, target, answer):
    """answer(line, model says) -> (same, verdict)"""
    texts = []
    with zipfile.ZipFile(source) as z, zipfile.ZipFile(target, 'w') as out:
        for n in z.namelist():
            d = z.read(n).decode('utf-8')
            if n == 'xl/worksheets/sheet1.xml' and answer:
                says = {int(r): v for r, v in re.findall(r'<c r="H(\d+)"[^>]*>(?:<v>|<is><t[^>]*>)([^<]*)', d)}
                def cell(m):
                    at, col, row = m[1], m[1][0], int(m[1][1:])
                    if at == 'C1': v = ('s', 'version 16.0, mac')
                    elif col == 'F' and row > 4: v = ('b', '%d' % answer(row - 4, says[row])[0])
                    elif col == 'I' and row > 4: v = ('s', answer(row - 4, says[row])[1])
                    else: v = ('n', '0')
                    if v[0] == 's': texts.append(v[1]); v = ('s', str(len(texts) - 1))
                    return '<c r="%s" t="%s">%s<v>%s</v></c>' % (at, v[0], m[2], v[1])
                d = re.sub(r'<c r="([A-Z]+\d+)"[^>]*>(<f>.*?</f>)</c>', cell, d)
            out.writestr(n, d)
        if answer: out.writestr('xl/sharedStrings.xml', '<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">%s</sst>' % ''.join('<si><t>%s</t></si>' % t for t in texts))
def run(folder, one, two):
    save(os.path.join(HERE, 'same-result.xlsx'), os.path.join(folder, 'a.xlsx'), one); save(os.path.join(HERE, 'same-result-own-column.xlsx'), os.path.join(folder, 'b.xlsx'), two)
    offers = os.path.join(folder, 'offers.tsv'); open(offers, 'w').write(open(os.path.join(HERE, '..', 'crates', 'core', 'offers.tsv')).read().replace('\tproven\t', '\tnot_yet\t'))
    p = subprocess.run([sys.executable, '-I', os.path.join(HERE, 'take_proof.py'), os.path.join(folder, 'a.xlsx'), os.path.join(folder, 'b.xlsx'), offers, '--day', '2026-12-28', '--write'], capture_output=True, text=True)
    return p.returncode, {l.split('\t')[0] for l in open(offers) if '\tproven\t' in l}, p.stdout + p.stderr
right = lambda n, says: (True, 'new: read column F') if says == '?' else (says == '1', 'as we think')
but = lambda bad: lambda n, says: bad.get(n) or right(n, says)
ALL = {'running_total', 'running_total_simple', 'conditional_sum', 'conditional_count', 'asked_twice_na', 'asked_twice_error'}
LOOK, NEW = (False, 'LOOK HERE'), (False, 'new: read column F')
with tempfile.TemporaryDirectory(dir=HERE) as t:
    cases = [('everything as we think', right, right, 0, ALL), ('line 24 is another one', but({24: LOOK}), right, 0, ALL - {'conditional_sum', 'conditional_count'}), ('a circle in the own column', right, but({1: LOOK, 2: LOOK}), 0, ALL - {'running_total'}),
             ('IFNA makes an empty text out of an empty cell', but({72: NEW}), right, 0, ALL - {'asked_twice_na'}), ('IFERROR does', but({57: NEW}), right, 0, ALL - {'asked_twice_error'}),
             ('an old program does not know IFNA', but({56: (False, 'function not known here'), 72: (False, 'function not known here')}), right, 0, ALL - {'asked_twice_na'}), ('never opened in the real program', None, None, 1, set())]
    bad = 0
    for words, one, two, code, want in cases:
        c, have, said = run(t, one, two); ok = c == code and have == want; bad += not ok
        print('%-4s %s' % ('ok' if ok else 'BAD', words), '' if ok else '%s %s %s' % (c, have, said))
    # Nothing may be swallowed: every line that comes back in another way must be printed
    strange = (16, 17, 20, 31, 32, 33, 34, 67, 75, 76, 80, 82, 87)
    c, have, said = run(t, but(dict([(n, NEW) for n in strange] + [(45, LOOK)])), right)
    ok = c == 0 and have == ALL and all('DIFFERENT line %d (' % n in said for n in strange) and 'main line 45 (' in said and 'K21 (two spellings of one word) is needed: line 32, line 33, line 82.' in said
    c, _, said = run(t, right, right); ok = ok and 'K21 (two spellings of one word) is not needed' in said and 'DIFFERENT line' not in said
    bad += not ok; print('%-4s every other answer is printed' % ('ok' if ok else 'BAD'), '' if ok else said)
print('%d of %d wrong' % (bad, len(cases) + 1)); sys.exit(bad > 0)
