"""More than 4 million formulas are not followed cell by cell. Then a column in which every cell waits for the one above may not count as work that all cores share.
    python3 -I large_chain.py ENGINE FOLDER"""
import json, os, subprocess, sys, zipfile
engine, folder = sys.argv[1:3]
os.makedirs(folder, exist_ok=True)
MAIN, REL, PKG = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main', 'http://schemas.openxmlformats.org/officeDocument/2006/relationships', 'http://schemas.openxmlformats.org/package/2006/'
path, n = os.path.join(folder, 'large-chain.xlsx'), 1048576
# A: numbers. B waits for the cell above. C to F read only A and B
cols = {'B': 'B1*0+SUM($A$2:$A$9)', 'C': 'SUM($A$2:$A$9)+A2', 'D': 'A2*2', 'E': 'A2*3', 'F': 'B2+1'}
with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED, compresslevel=1) as z:
    z.writestr('[Content_Types].xml', '<Types xmlns="%scontent-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>' % PKG)
    z.writestr('_rels/.rels', '<Relationships xmlns="%srelationships"><Relationship Id="rId1" Type="%s/officeDocument" Target="xl/workbook.xml"/></Relationships>' % (PKG, REL))
    z.writestr('xl/workbook.xml', '<workbook xmlns="%s" xmlns:r="%s"><fileVersion appName="xl" lastEdited="7" rupBuild="30625"/><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets><calcPr calcId="191029"/></workbook>' % (MAIN, REL))
    z.writestr('xl/_rels/workbook.xml.rels', '<Relationships xmlns="%srelationships"><Relationship Id="rId1" Type="%s/worksheet" Target="worksheets/sheet1.xml"/></Relationships>' % (PKG, REL))
    with z.open('xl/worksheets/sheet1.xml', 'w', force_zip64=True) as f:
        f.write(('<worksheet xmlns="%s"><sheetData>' % MAIN).encode())
        for r in range(1, n + 1):
            cells = ''.join('<c r="%s%d"><f t="shared"%s si="%d"%s<v>1</v></c>' % (c, r, ' ref="%s2:%s%d"' % (c, c, n) if r == 2 else '', i, '>%s</f>' % t if r == 2 else '/>') for i, (c, t) in enumerate(cols.items())) if r > 1 else ''
            f.write(('<row r="%d"><c r="A%d"><v>1</v></c>%s</row>' % (r, r, cells)).encode())
        f.write(b'</sheetData></worksheet>')
r = json.loads(subprocess.run([engine, path, '--json', '--cores', '10'], capture_output=True, check=True).stdout)
os.remove(path)
have = {c['column']: c['useful_cores'] for c in r['columns']}
wrong = []
if r['answer']['after_every_change']['counted'] != 'column_by_column':
    wrong.append('this file was followed cell by cell, so it tests nothing')
if have['B']['least'] != 1:
    wrong.append('the chain counts as shared: %s' % have['B'])
for c in 'CDE':
    if have[c]['least'] < 1000:
        wrong.append('%s does not count as shared: %s' % (c, have[c]))
print('; '.join(wrong) or 'a chain in %s formulas is seen, and the others are shared' % '{:,}'.format(r['file']['formulas']))
sys.exit(bool(wrong))
