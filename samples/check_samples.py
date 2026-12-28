#!/usr/bin/env python3
"""Opens every sample again and counts from the file itself, not from the script that wrote it.
Then it compares FOLDER/after, the repaired files, with the slow ones: every stored result must be the same.   use: check_samples.py FOLDER"""
import glob, json, os, re, sys, zipfile
import xml.etree.ElementTree as ET
N = '{http://schemas.openxmlformats.org/spreadsheetml/2006/main}'; R = '{http://schemas.openxmlformats.org/officeDocument/2006/relationships}'
folder = sys.argv[1]; truth = json.load(open(os.path.join(folder, 'truth.json'))); bad = 0
def say(ok, text):
    global bad
    if not ok: bad += 1; print('   WRONG', text)
def cell(ref): m = re.match(r'([A-Z]+)(\d+)$', ref); c = 0; [c := c * 26 + ord(x) - 64 for x in m.group(1)]; return c, int(m.group(2))
for path in sorted(glob.glob(os.path.join(folder, '*.xlsx'))):
    z = zipfile.ZipFile(path); say(z.testzip() is None, 'damaged'); parts = {n: z.read(n) for n in z.namelist()}; tree = {n: ET.fromstring(b) for n, b in parts.items()}
    base = os.path.basename(path); key, lang = base[3:].split('.')[:2]; t = truth[key]
    types = {x.get('PartName')[1:] for x in tree['[Content_Types].xml'] if x.get('PartName')}
    for n in parts:                                  # every part has a type, every relation leads to a part
        say(n in types or n.endswith('.rels') or n == '[Content_Types].xml', 'no type for ' + n)
        if n.endswith('.rels'):
            home = os.path.dirname(os.path.dirname(n)); say(len({x.get('Id') for x in tree[n]}) == len(tree[n]), 'double id in ' + n)
            for x in tree[n]:
                if x.get('TargetMode') != 'External': say(os.path.normpath(os.path.join(home, x.get('Target'))) in parts, '%s leads to nothing: %s' % (n, x.get('Target')))
    texts = [''.join(e.itertext()) for e in tree['xl/sharedStrings.xml']]; wb = tree['xl/workbook.xml']; got = dict(formulas=0, empty=0, rules=0, linked=0); sheets = {}; v = wb.find(N + 'fileVersion')
    say((v.get('lastEdited'), v.get('rupBuild')) == (('6', '14420') if key == 'five-lookups' else ('7', '30625')), 'version')
    for i, s in enumerate(wb.find(N + 'sheets'), 1):
        x = tree['xl/worksheets/sheet%d.xml' % i]; last = 0; vals = {}; say((x.find('.//' + N + 'sheetView').get('rightToLeft') == '1') == (lang == 'ar'), 'direction')
        for row in x.iter(N + 'row'):
            r = int(row.get('r')); say(r > last, 'rows out of order'); last = r; lc = 0
            for c in row:
                a, b = cell(c.get('r')); say(b == r and a > lc, 'cells out of order'); lc = a; f = c.find(N + 'f'); v = c.find(N + 'v')
                if f is None and v is None: got['empty'] += 1; continue
                if f is not None: got['formulas'] += 1; got['linked'] += '[' in (f.text or ''); say(v is not None, 'no result in ' + c.get('r'))
                if c.get('t') == 's': vals[a, r] = texts[int(v.text)]
                elif c.get('t') == 'str': vals[a, r] = v.text or ''
                else: vals[a, r] = float(v.text)
        for f in x.iter(N + 'f'):
            if f.get('ref') and f.get('t') == 'shared': a, b = f.get('ref').split(':'); say(cell(a)[0] == cell(b)[0], 'shared range')
        got['rules'] += len(list(x.iter(N + 'cfRule'))); sheets[s.get('name')] = vals
    say(got['formulas'] == t['formulas'] or key == 'what-if-table' and got['formulas'] == t['formulas'] + 1, 'formulas %r' % got)
    S = list(sheets.values())
    plain = lambda k: isinstance(k, str) and k and len(k) < 256 and not re.search(r'[*?~\u200e\u200f\u0640]|^[<>=]|^\s*[-+]?[\d.,:/%\s-]+$|^(TRUE|FALSE|#.*)$', k, re.I)      # K2 to K6, K14, K16
    if key == 'running-total':
        s = S[0]; run = 0; n = t['formulas']; say(t['reads'] == sum(range(1, n + 1)), 'cells read')
        for r in range(2, n + 2): run += s[2, r]; say(s[3, r] == run, 'total in row %d' % r)
        say(all(isinstance(s[2, r], float) for r in range(2, n + 2)) and isinstance(s[3, 1], str) and not any('tables/' in x for x in parts), 'conditions of the better formula')
    if key == 'five-lookups':
        s, p = S; n = t['formulas'] // 5; m = {k: r for (c, r), k in p.items() if c == 1 and r > 1}; say(5 * n * len(m) == t['reads'] and len(m) == 12000, 'a key is there twice')
        say(all(s[k + 1, r] == p[k, m[s[1, r]]] for r in range(2, n + 2) for k in range(2, 7)), 'looked up values')
        say(5 * sum(m[s[1, r]] - 1 for r in range(2, n + 2)) == t['reads_until_found'], 'cells read until the key is found')
    if key == 'whole-columns':
        a, o = S; g = {}; last = max(r for c, r in o); k = t['formulas'] // 12
        for r in range(2, last + 1): g[o[3, r], o[2, r]] = g.get((o[3, r], o[2, r]), 0) + o[4, r]
        say(all(a[m + 1, i] == g.get((a[1, i], a[m + 1, 1]), 0) for i in range(2, k + 2) for m in range(1, 13)) and sum(g.values()) == sum(a[m + 1, i] for i in range(2, k + 2) for m in range(1, 13)), 'sums')
        say(t['reads'] == k * 12 * 3 * 1048576 and t['reads_after'] == k * 12 * 3 * last, 'cells read'); say(all(plain(o[3, r]) and isinstance(o[2, r], float) and isinstance(o[4, r], float) for r in range(2, last + 1)) and all(plain(a[1, i]) for i in range(2, k + 2)), 'conditions of the better formula')
    if key == 'always-again':
        a, o = S; saved = 46387; g = {}; last = max(r for c, r in o); k = t['formulas']      # 46387 is 31 December 2026
        for r in range(2, last + 1): g[o[3, r]] = g.get(o[3, r], 0) + (o[4, r] if o[1, r] < saved - 30 else 0)
        say(all(a[2, i] == g.get(a[1, i], 0) for i in range(2, k + 2)) and max(o[1, r] for r in range(2, last + 1)) == saved, 'sums'); say(t['reads'] == k * 3 * 1048576 and t['reads_after'] == k * 3 * last, 'cells read')
        say(all(plain(o[3, r]) and o[1, r] == int(o[1, r]) and isinstance(o[4, r], float) for r in range(2, last + 1)) and all(plain(a[1, i]) for i in range(2, k + 2)), 'conditions of the better formula')
    if key == 'copied-rules': say(got['rules'] == t['rules'], 'rules')
    if key == 'empty-cells': say(got['empty'] == t['empty_formatted'], 'empty cells %d' % got['empty'])
    if key == 'invisible-drawings': d = tree['xl/drawings/drawing1.xml']; say(len(d) == t['drawings'] and sum(e.get('hidden') == '1' for e in d.iter() if e.tag.endswith('cNvPr')) == t['hidden'], 'drawings')
    if key == 'dead-names': d = wb.find(N + 'definedNames'); say(len(d) == t['names'] and sum(e.text == '#REF!' for e in d) == t['broken'], 'names'); say([e.get('name').lower() for e in d] == sorted(e.get('name').lower() for e in d), 'order of the names')
    if key == 'stored-twice':
        a, b = parts['xl/pivotCache/pivotCacheRecords1.xml'], parts['xl/pivotCache/pivotCacheRecords2.xml']; say(a == b and len(tree['xl/pivotCache/pivotCacheRecords1.xml']) == 4000, 'records')
        s, x, y = S; say(all(x[2, r] == sum(s[5, i] for i in range(2, 4002) if s[2, i] == x[1, r]) for r in range(4, 16)) and all(y[2, r] == sum(s[5, i] for i in range(2, 4002) if s[3, i] == y[1, r]) for r in range(4, 44)), 'pivot sums')
        for k, f, n in ((1, 1, 12), (2, 2, 40)): say([e.get('v') for e in tree['xl/pivotCache/pivotCacheDefinition%d.xml' % k].iter(N + 's')][:12] == [('Shop %02d' if lang == 'en' else 'متجر %02d') % j for j in range(1, 13)], 'pivot items')
    if key == 'other-files': say(got['linked'] == t['linked'], 'links'); say(all(S[0][k + 2, int(c.get('r')[1:])] == float(c[0].text) for k in range(3) for c in tree['xl/externalLinks/externalLink%d.xml' % (k + 1)].iter(N + 'cell')), 'stored values of the links')
    if key == 'what-if-table':
        s = S[0]
        def paid(loan, rate):
            rest, all_ = loan, 0.0
            for _ in range(360): z = rest * rate / 12; rest = max(0.0, rest + z - s[2, 3]); all_ += z
            return all_
        say(abs(s[4, 1] - paid(s[2, 1], s[2, 2])) < 1e-6 and all(abs(s[c, r] - paid(s[c, 5], s[6, r])) < 1e-5 for c in range(7, 47) for r in range(6, 66)) and t['cells'] == 40 * 60 and t['formulas_each_time'] == 2400 * 721, 'table')
    print('%-34s %7d bytes  %3d parts  %6d formulas  %s' % (base, os.path.getsize(path), len(parts), got['formulas'], ' | '.join(sheets)))

# ---------------------------------------------------------------- the repaired files
def look(path):                                      # all stored results, the first formula of each column, and some counts
    z = zipfile.ZipFile(path); tree = {n: ET.fromstring(z.read(n)) for n in z.namelist()}; texts = [''.join(e.itertext()) for e in tree['xl/sharedStrings.xml']]; vals = {}; first = {}; count = dict(empty=0, rules=0)
    for n, x in tree.items():
        if n.endswith('.rels'):
            home = os.path.dirname(os.path.dirname(n))
            for e in x: say(e.get('TargetMode') == 'External' or os.path.normpath(os.path.join(home, e.get('Target'))) in tree, n + ' leads to nothing')
        if not n.startswith('xl/worksheets/sheet'): continue
        for c in x.iter(N + 'c'):
            f, v = c.find(N + 'f'), c.find(N + 'v'); k = cell(c.get('r'))
            if f is not None and f.text: first.setdefault((n[19:-4], k[0]), (k[1], f.text))
            if v is None: count['empty'] += f is None
            else: vals[(n[19:-4],) + k] = texts[int(v.text)] if c.get('t') == 's' else v.text
        count['rules'] += len(list(x.iter(N + 'cfRule')))
    wb = tree['xl/workbook.xml']; count.update(names=len(wb.findall('.//' + N + 'definedName')), drawings=sum(len(x) for n, x in tree.items() if n.startswith('xl/drawings/drawing')), records=sum(len(x) for n, x in tree.items() if 'pivotCacheRecords' in n and not n.endswith('.rels')), tables=wb.find(N + 'calcPr').get('calcMode'))
    return vals, first, count, os.path.getsize(path), sum(i.file_size for i in z.infolist())
want = {'copied-rules': ('rules', 6000, 3), 'empty-cells': ('empty', 238400, 1600), 'invisible-drawings': ('drawings', 8000, 0), 'dead-names': ('names', 5001, 1), 'stored-twice': ('records', 8000, 4000), 'what-if-table': ('tables', None, 'autoNoTable')}
for path in sorted(glob.glob(os.path.join(folder, 'after', '*.xlsx'))):
    base = os.path.basename(path); key, lang = base[3:].split('.')[:2]; a, fa, ca, sa, ua = look(os.path.join(folder, base)); b, fb, cb, sb, ub = look(path); t = truth[key]
    say(all(b.get(k) == v for k, v in a.items()), 'a result has changed'); extra = {k[:2] for k in b if k not in a}; say(extra == ({('1', 8)} if key == 'five-lookups' else set()), 'more cells than before')
    if 'better' in t:
        changed = sorted(k for k in fb if fa.get(k) != fb[k]); say(bool(changed), 'no formula has changed')
        if lang == 'en': say(fb[changed[0]][1] in t['better'], 'better formula %r' % (fb[changed[0]],))
    else: k, x, y = want[key]; say(fa == fb and (ca[k], cb[k]) == (x, y), '%s: %r and %r' % (k, ca[k], cb[k]))
    if lang == 'en': print('%-26s %8d -> %8d bytes, unpacked %9d -> %9d   %s' % (base[:-8], sa, sb, ua, ub, {k: (ca[k], cb[k]) for k in ca if ca[k] != cb[k]} or ' | '.join('%s -> %s' % (fa[k][1], fb[k][1]) for k in sorted(fb) if k in fa and fa[k] != fb[k])[:170]))
print('all right' if not bad else '%d things are wrong' % bad); sys.exit(bad > 0)
