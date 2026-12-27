"""A very large workbook in less than a minute: a few different sheets, each used several times (the packed bytes are written again, so only the reader has work).

    python3 -I large.py OUT.xlsx [rows 200000] [different sheets 3] [copies of each 4] [formula columns 2]"""
import random, struct, sys, zlib
out, rows, kinds, copies, forms = sys.argv[1], *(int(x) for x in (sys.argv[2:] + ['200000', '3', '4', '2'][len(sys.argv) - 2:])[:4])
NS = 'xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'
REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/'


def packed(pieces, level):
    c, crc, size, o = zlib.compressobj(level, zlib.DEFLATED, -15), 0, 0, []
    for p in pieces:
        crc, size = zlib.crc32(p, crc), size + len(p)
        o.append(c.compress(p))
    o.append(c.flush())
    return b''.join(o), crc, size


def sheet(kind):
    q = random.Random(kind)
    yield ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<worksheet %s><dimension ref="A1:H%d"/><sheetData><row r="1" spans="1:8">%s</row>' % (NS, rows, ''.join('<c r="%s1" t="s"><v>%d</v></c>' % (c, i) for i, c in enumerate('ABCDEFGH')))).encode()
    r = 2
    while r <= rows:
        o = []
        for r in range(r, min(rows + 1, r + 20000)):
            a, b = q.randrange(1000000, 9999999), q.randrange(100, 9999999) / 100
            o.append('<row r="%d" spans="1:8"><c r="A%d" t="s"><v>%d</v></c><c r="B%d" s="1"><v>%d</v></c><c r="C%d"><v>%s</v></c><c r="D%d"><v>%d</v></c><c r="E%d" t="s"><v>%d</v></c>' % (r, r, 8 + (r * 7919 + kind) % 50000, r, 44000 + q.randrange(1500), r, b, r, a, r, 8 + q.randrange(400)))
            if forms > 0:
                o.append('<c r="F%d"><f%s</f><v>%s</v></c>' % (r, ' t="shared" ref="F2:F%d" si="0">C2*D2' % rows if r == 2 else ' t="shared" si="0">', b * a))
            if forms > 1:
                o.append('<c r="G%d"><f%s</f><v>%s</v></c>' % (r, ' t="shared" ref="G2:G%d" si="1">SUMIFS($C$2:$C$%d,$E$2:$E$%d,E2)' % (rows, rows, rows) if r == 2 else ' t="shared" si="1">', b * 77))
            if forms > 2:
                o.append('<c r="H%d"><f%s</f><v>%s</v></c>' % (r, ' t="shared" ref="H2:H%d" si="2">SUM($C$2:C2)' % rows if r == 2 else ' t="shared" si="2">', b * r))
            o.append('</row>')
        r += 1
        yield ''.join(o).encode()
    yield b'</sheetData></worksheet>'


names = [('xl/worksheets/sheet%d.xml' % (i + 1), i % kinds) for i in range(kinds * copies)]
words = random.Random(5)
parts = {
    '[Content_Types].xml': '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/></Types>',
    '_rels/.rels': '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="%sofficeDocument" Target="xl/workbook.xml"/></Relationships>' % REL,
    'xl/workbook.xml': '<workbook %s><fileVersion appName="xl" lastEdited="7" lowestEdited="7" rupBuild="30729"/><sheets>%s</sheets><calcPr calcId="191029"/></workbook>' % (NS, ''.join('<sheet name="Data %d" sheetId="%d" r:id="rId%d"/>' % (i + 1, i + 1, i + 1) for i in range(len(names)))),
    'xl/_rels/workbook.xml.rels': '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">%s<Relationship Id="rIdS" Type="%ssharedStrings" Target="sharedStrings.xml"/><Relationship Id="rIdT" Type="%sstyles" Target="styles.xml"/></Relationships>' % (''.join('<Relationship Id="rId%d" Type="%sworksheet" Target="worksheets/sheet%d.xml"/>' % (i + 1, REL, i + 1) for i in range(len(names))), REL, REL),
    'xl/styles.xml': '<styleSheet %s><fonts count="1"><font/></fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="2"><xf/><xf numFmtId="14" applyNumberFormat="1"/></cellXfs></styleSheet>' % NS,
    'xl/sharedStrings.xml': '<sst %s>%s%s</sst>' % (NS, ''.join('<si><t>Heading %d</t></si>' % i for i in range(8)), ''.join('<si><t>Item %06x %s</t></si>' % (words.getrandbits(24), 'North South East West'.split()[i % 4]) for i in range(50000))),
}
done = {k: packed(sheet(k), 6) for k in range(kinds)}
whole, central, at = 0, [], 0
with open(out, 'wb') as f:
    for n, (data, crc, size) in [(n, packed([t.encode()], 6)) for n, t in parts.items()] + [(n, done[k]) for n, k in names]:
        head = struct.pack('<4s5H3I2H', b'PK\3\4', 20, 0, 8, 0, 33, crc, len(data), size, len(n), 0) + n.encode()
        central.append(struct.pack('<4s6H3I5H2I', b'PK\1\2', 20, 20, 0, 8, 0, 33, crc, len(data), size, len(n), 0, 0, 0, 0, 0, at) + n.encode())
        f.write(head)
        f.write(data)
        at, whole = at + len(head) + len(data), whole + size
    c = b''.join(central)
    f.write(c + struct.pack('<4s4H2IH', b'PK\5\6', 0, 0, len(central), len(central), len(c), at, 0))
print('%d sheets with %d rows, %.0f MB, unpacked %.0f MB, %d formulas' % (len(names), rows, (at + len(c)) / 1e6, whole / 1e6, len(names) * (rows - 1) * forms))
