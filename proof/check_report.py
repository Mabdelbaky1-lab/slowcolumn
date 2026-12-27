"""Two promises about the answer: it always has the form of report.schema.json, and without being asked it never holds anything from the cells.

    python3 -I check_report.py ENGINE FOLDER"""
import json, os, re, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import blame, illnesses
from borders import crossed
from schema import SCHEMA, fits
from xlsx import Book, F, Sheet, name, PKG

engine, folder = sys.argv[1], sys.argv[2]
os.makedirs(folder, exist_ok=True)


def ask(path, *more):
    p = subprocess.run([engine, path, *more], capture_output=True, timeout=30)
    return p.stdout.decode(), p.stderr.decode()


bad = n = 0
for title, make in {**illnesses.ALL, **blame.ALL}.items():
    b, _ = make()
    path = os.path.join(folder, title + '.xlsx')
    open(path, 'wb').write(b) if isinstance(b, bytes) else b.save(path)
    for show in ('bare', 'names', 'formulas'):
        # Also as it is after a measurement, on a small computer with two cores
        r = json.loads(ask(path, '--json', '--show', show, *(['--cores', '2', '--prices', os.path.join(HERE, 'like-measured.tsv')] if show == 'names' else []))[0])
        e = fits(r, SCHEMA) or crossed(r, about=True)
        n += 1
        if e:
            bad += 1
            print('BAD', title, show, e)

# ---- nothing from the cells -----------------------------------------------------------------------------------------------------------
# One marker for each place in which a workbook can hold a word of a person.
M = lambda s: 'Zq%sqZ' % s
s = Sheet(M('sheetname')).put('A', 1, M('heading')).put('B', 1, M('otherheading')).put('C', 1, M('third')).put('A', 3000, None, 1)
s.fill('A', 2, 400, lambda r: M('text%d' % r)).fill('B', 2, 400, lambda r: 918273645 + r)
s.fill('C', 2, 400, lambda r: F('SUMPRODUCT((%s!$A$2:$A$400="%s")*%s!$B$2:$B$400)+%s(B%d)+SUM(%s)+COUNTIF(A:A,A%d)+[1]%s!A1' % (M('sheetname'), M('constant'), M('sheetname'), M('Macro').upper(), r, M('rangename'), r, M('foreign')), M('result')))
s.fill('D', 2, 400, lambda r: F('SUM(%s[%s])' % (M('table'), M('heading')), 1))
s.fill('H', 2, 60, lambda r: F('SUMPRODUCT((%s!$A$2:$A$400="%s")*%s!$B$2:$B$400)' % (M('sheetname'), M('constant'), M('sheetname')), 1)).fill('I', 2, 60, lambda r: F('SUM(%s!$B$2:B%d)' % (M('sheetname'), r), 1))
s.put('E', 2, F('SUM((' + M('broken'), 1)).put('F', 2, F('_xlfn.' + M('Newer').upper() + '(1)', 1)).put('G', 2, F('HYPERLINK("https://%s.example/")' % M('address'), 1))
s.parts['xl/tables/table1.xml'] = '<table xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" id="1" name="%s" displayName="%s" ref="A1:C400"><tableColumns count="3">%s</tableColumns></table>' % (M('table'), M('table'), ''.join('<tableColumn id="%d" name="%s"/>' % (i, M(c)) for i, c in enumerate(('heading', 'otherheading', 'third'), 1)))
s.parts['xl/comments1.xml'] = '<comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><authors><author>%s</author></authors><commentList><comment ref="A1" authorId="0"><text><t>%s</t></text></comment></commentList></comments>' % (M('author'), M('comment'))
s.rels = ['<Relationship Id="rIdT1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/table" Target="../tables/table1.xml"/>', '<Relationship Id="rIdC1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="../comments1.xml"/>',
          '<Relationship Id="rIdH1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://%s.example/" TargetMode="External"/>' % M('link')]
s.after = ('<conditionalFormatting sqref="A2:A400"><cfRule type="expression" priority="1"><formula>$A2="%s"</formula></cfRule></conditionalFormatting><dataValidations count="1"><dataValidation type="list" sqref="B2"><formula1>"%s"</formula1></dataValidation></dataValidations>'
           '<hyperlinks><hyperlink ref="A2" r:id="rIdH1" display="%s"/></hyperlinks><tableParts count="1"><tablePart r:id="rIdT1"/></tableParts>') % (M('ruletext'), M('listentry'), M('shown'))
link = '<externalLink xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><externalBook r:id="rId1"><sheetNames><sheetName val="%s"/></sheetNames></externalBook></externalLink>' % M('foreign')
OD = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/'
book = Book(s, Sheet(M('hiddensheet'), 'hidden').put('A', 1, M('secret')), names=name(M('rangename'), "%s!$B$2:$B$400" % M('sheetname')) + name(M('deadname'), '#REF!'),
            after='<externalReferences><externalReference r:id="rIdX0"/></externalReferences>',
            parts={'xl/externalLinks/externalLink1.xml': (link, OD + 'externalLink'),
                   'xl/externalLinks/_rels/externalLink1.xml.rels': '<Relationships xmlns="%s"><Relationship Id="rId1" Type="%sexternalLinkPath" Target="file:///\\\\%s\\%s\\%s.xlsx" TargetMode="External"/></Relationships>' % (PKG, OD, M('server'), M('folder'), M('filename')),
                   'xl/connections.xml': ('<connections xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><connection id="1" name="%s"><dbPr connection="%s"/></connection></connections>' % (M('connection'), M('password')), OD + 'connections'),
                   'xl/media/%s.png' % M('picture'): b'x' * 5000, 'docProps/core.xml': '<x><creator>%s</creator><modified>%s</modified></x>' % (M('person'), M('time')), 'docProps/custom.xml': '<x>%s</x>' % M('company')})
path = os.path.join(folder, M('file') + '.xlsx')
book.save(path)
raw = open(path, 'rb').read()
allowed = {'bare': set(), 'names': {'sheetname', 'hiddensheet', 'heading', 'otherheading', 'third', 'Macro', 'Newer'}}
allowed['formulas'] = allowed['names'] | {'constant', 'rangename', 'foreign', 'table', 'address', 'broken', 'ruletext'}
slow = os.path.join(folder, 'slow-computer.tsv')  # on a slow computer the small columns are a reason too, and then the engine writes a better formula
open(slow, 'w').write(''.join('machine\t1000000\t3000000\t' + '\t'.join(l.split('\t')[3:]) if l.startswith('machine\t') else l for l in open(os.path.join(HERE, 'narrow-prices.tsv'), encoding='utf-8')))
written = 0
for show, may in allowed.items():
    for mode in (['--json'], ['--json', '--prices', slow], [], ['--prices', slow]) if 'wasm' not in engine else (['--json'], ['--json', '--prices', slow]):
        out, err = ask(path, '--show', show, *mode)
        found = {m.lower() for m in re.findall(r'zq([a-z0-9]+?)qz', (out + err).lower())}
        n += 1
        more = found - {m.lower() for m in may}
        numbers = re.findall(r'9182\d{5}', out + err)
        if more or numbers:
            bad += 1
            print('BAD', show, mode, 'holds', more or numbers)
        else:
            print('ok   --show %-9s %-7s holds %s' % (show, ' '.join(m for m in mode if '/' not in m) or 'text', ', '.join(sorted(found)) or 'no word of the workbook'))
        if '--json' in mode:
            written += '"write"' in out
            if show != 'formulas' and '"write"' in out:
                bad += 1
                print('BAD', show, 'shows a formula')
            e = fits(json.loads(out), SCHEMA)
            if e:
                bad += 1
                print('BAD', show, e)
if not written:
    bad += 1
    print('BAD no better formula was written, so this test proved nothing about it')
cut = os.path.join(folder, M('cut') + '.xlsx')
for i in range(40, len(raw), max(1, len(raw) // 300)):
    open(cut, 'wb').write(raw[:i] if i % 2 else raw[:i] + bytes([raw[i] ^ 255]) + raw[i + 1:])
    out, err = ask(cut, '--json')
    n += 1
    if 'zq' in (out + err).lower():
        bad += 1
        print('BAD broken file at', i, (out + err)[:200])
print('%d answers checked, %d bad' % (n, bad))
sys.exit(bad > 0)
