"""Workbooks in which nearly every formula is different. Nothing can be done once for a whole column there, so this is the worst case for time and memory.
The limits: 20 seconds, and 400 MB for the program of the command line.

  many_different.py ENGINE FOLDER [rows]
"""
import json, os, resource, subprocess, sys, time, zipfile

engine, folder = sys.argv[1], sys.argv[2]
rows = int(sys.argv[3]) if len(sys.argv) > 3 else 200000
os.makedirs(folder, exist_ok=True)

HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
MAIN = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
PKG = 'http://schemas.openxmlformats.org/package/2006'


def save(path, formula, columns=2):
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED, compresslevel=1) as z:
        z.writestr('[Content_Types].xml', HEAD + '<Types xmlns="%s/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>'
                   '<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>'
                   '<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>' % PKG)
        z.writestr('_rels/.rels', HEAD + '<Relationships xmlns="%s/relationships"><Relationship Id="r1" Type="%s/officeDocument" Target="xl/workbook.xml"/></Relationships>' % (PKG, REL))
        z.writestr('xl/workbook.xml', HEAD + '<workbook xmlns="%s" xmlns:r="%s"><sheets><sheet name="S" sheetId="1" r:id="r1"/></sheets></workbook>' % (MAIN, REL))
        z.writestr('xl/_rels/workbook.xml.rels', HEAD + '<Relationships xmlns="%s/relationships"><Relationship Id="r1" Type="%s/worksheet" Target="worksheets/sheet1.xml"/></Relationships>' % (PKG, REL))
        with z.open('xl/worksheets/sheet1.xml', 'w') as f:
            f.write((HEAD + '<worksheet xmlns="%s"><sheetData>' % MAIN).encode())
            part = []
            for r in range(1, rows + 1):
                part.append('<row r="%d"><c r="A%d"><v>%d</v></c><c r="B%d"><v>%d</v></c>' % (r, r, r * 7919 % rows, r, r))
                for c in range(columns):
                    part.append('<c r="%s%d"><f>%s</f><v>0</v></c>' % ('CDEF'[c], r, formula(r, c)))
                part.append('</row>')
                if len(part) > 20000:
                    f.write(''.join(part).encode())
                    part = []
            f.write((''.join(part) + '</sheetData></worksheet>').encode())


KINDS = {
    # another number in each formula
    'constants': lambda r, c: 'SUM($A$1:A%d)*%d' % (r, r * 3 + c) if c == 0 else 'A%d*%d+%d' % (r, r + 7, r),
    # another list in each formula: an exact search each time
    'lists': lambda r, c: 'VLOOKUP(A%d,$A$1:$B$%d,2,FALSE)' % (r, rows - r % (rows // 2)) if c == 0 else 'SUM(B%d:B%d)' % (r, min(rows, r + r % 50)),
    # other functions and another depth in each formula
    'shapes': lambda r, c: '+'.join(['A%d' % r] + ['ROUND(B%d*%d,%d)' % (r, r + k, k % 3) for k in range(r % 6)]) + ('+COUNTIF($A$1:$A$%d,%d)' % (100 + r % 997, r) if c else ''),
}
worst = 0
for title, formula in KINDS.items():
    path = os.path.join(folder, title + '.xlsx')
    save(path, formula)
    t = time.time()
    p = subprocess.run(['/usr/bin/time', '-l', engine, path, '--json'], capture_output=True, timeout=55)
    t = time.time() - t
    r = json.loads(p.stdout)
    memory = next((int(x.split()[0]) for x in p.stderr.decode().splitlines() if 'maximum resident' in x), 0) / 1e6
    right = r.get('file', {}).get('formulas') == rows * 2 and t < 20 and (memory < 400 or engine.endswith('.sh'))
    worst += not right
    print('%s %-10s %d formulas, %d different in the first column: %.2f s, %.0f MB, answer %s, columns %s, sure %s' % (
        'ok ' if right else 'BAD', title, rows * 2, max(c['different_formulas'] for c in r['columns']), t, memory,
        r['answer']['calculate_everything']['code'], r['answer']['calculate_everything']['columns'], r['answer']['calculate_everything']['sure']))
print('%d of %d wrong' % (worst, len(KINDS)))
sys.exit(worst > 0)
