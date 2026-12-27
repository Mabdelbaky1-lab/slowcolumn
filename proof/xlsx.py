"""Writes small workbooks with the standard library only. Shares no code with the engine."""
import zipfile

MAIN = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
PKG = 'http://schemas.openxmlformats.org/package/2006/relationships'
STRICT_MAIN = 'http://purl.oclc.org/ooxml/spreadsheetml/main'
STRICT_REL = 'http://purl.oclc.org/ooxml/officeDocument/relationships'


def letters(n):
    s = ''
    while n:
        n, r = divmod(n - 1, 26)
        s = chr(65 + r) + s
    return s


def number(s):
    n = 0
    for c in s:
        n = n * 26 + ord(c) - 64
    return n


def esc(s):
    return str(s).replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;').replace('"', '&quot;')


class F:
    """A formula. kind: None, 'shared' (master with ref, or child), 'array', 'dataTable'"""
    def __init__(self, text=None, value=0, attrs='', cm=False, t=None):
        self.text, self.value, self.attrs, self.cm, self.t = text, value, attrs, cm, t


class Sheet:
    def __init__(self, name, state=''):
        self.name, self.state, self.rows, self.before, self.after, self.rels, self.parts = name, state, {}, '', '', [], {}
        self.raw_rows = ''

    def put(self, col, row, v, style=None):
        self.rows.setdefault(row, {})[number(col) if isinstance(col, str) else col] = (v, style)
        return self

    def fill(self, col, r0, r1, fn):
        for r in range(r0, r1 + 1):
            self.put(col, r, fn(r) if callable(fn) else fn)
        return self

    def shared(self, col, r0, r1, text, si, value=0):
        """One text for all rows, as the program itself writes it"""
        self.put(col, r0, F(text, value, 't="shared" ref="%s%d:%s%d" si="%d"' % (col, r0, col, r1, si)))
        for r in range(r0 + 1, r1 + 1):
            self.put(col, r, F(None, value, 't="shared" si="%d"' % si))
        return self

    def xml(self, ns, rel_ns, book):
        out = ['<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<worksheet xmlns="%s" xmlns:r="%s">%s<sheetData>' % (ns, rel_ns, self.before)]
        for r in sorted(self.rows):
            out.append('<row r="%d">' % r)
            for c in sorted(self.rows[r]):
                v, style = self.rows[r][c]
                s = ' s="%d"' % style if style else ''
                ref = '%s%d' % (letters(c), r)
                if v is None:
                    out.append('<c r="%s"%s/>' % (ref, s))
                elif isinstance(v, F):
                    t = v.t or ('str' if isinstance(v.value, str) else None)
                    f = '<f%s>%s</f>' % (' ' + v.attrs if v.attrs else '', esc(v.text)) if v.text is not None else '<f %s/>' % v.attrs
                    val = '' if v.value is None else '<v>%s</v>' % esc(v.value)
                    out.append('<c r="%s"%s%s%s>%s%s</c>' % (ref, s, ' t="%s"' % t if t else '', ' cm="1"' if v.cm else '', f, val))
                elif isinstance(v, bool):
                    out.append('<c r="%s"%s t="b"><v>%d</v></c>' % (ref, s, v))
                elif isinstance(v, str) and v.startswith('#') and v.endswith(('!', '?', 'A')):
                    out.append('<c r="%s"%s t="e"><v>%s</v></c>' % (ref, s, v))
                elif isinstance(v, str) and book.inline:
                    out.append('<c r="%s"%s t="inlineStr"><is><t>%s</t></is></c>' % (ref, s, esc(v)))
                elif isinstance(v, str):
                    out.append('<c r="%s"%s t="s"><v>%d</v></c>' % (ref, s, book.string(v)))
                else:
                    out.append('<c r="%s"%s><v>%s</v></c>' % (ref, s, v))
            out.append('</row>')
        out.append('%s</sheetData>%s</worksheet>' % (self.raw_rows, self.after))
        return ''.join(out)


class Book:
    def __init__(self, *sheets, names='', calc='<calcPr calcId="191029"/>', build='<fileVersion appName="xl" lastEdited="7" lowestEdited="7" rupBuild="29029"/>', strict=False, inline=False,
                 app='Microsoft Excel', styles=None, parts=None, after='', dynamic=False):
        self.sheets, self.names, self.calc, self.build, self.strict, self.inline, self.app = list(sheets), names, calc, build, strict, inline, app
        self.styles, self.parts, self.after, self.dynamic = styles, dict(parts or {}), after, dynamic
        self.table, self.count = {}, 0

    def string(self, s):
        self.count += 1
        return self.table.setdefault(s, len(self.table))

    def save(self, path, stored=False):
        ns, rel = (STRICT_MAIN, STRICT_REL) if self.strict else (MAIN, REL)
        types, parts, rels = [], {}, []
        for i, s in enumerate(self.sheets, 1):
            parts['xl/worksheets/sheet%d.xml' % i] = s.xml(ns, rel, self)
            types.append('<Override PartName="/xl/worksheets/sheet%d.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>' % i)
            rels.append('<Relationship Id="rId%d" Type="%s/worksheet" Target="worksheets/sheet%d.xml"/>' % (i, rel, i))
            if s.rels:
                parts['xl/worksheets/_rels/sheet%d.xml.rels' % i] = '<Relationships xmlns="%s">%s</Relationships>' % (PKG, ''.join(s.rels))
            parts.update(s.parts)
        n = len(self.sheets)
        if self.table:
            parts['xl/sharedStrings.xml'] = '<sst xmlns="%s" count="%d" uniqueCount="%d">%s</sst>' % (ns, self.count, len(self.table), ''.join('<si><t>%s</t></si>' % esc(s) for s in self.table))
            rels.append('<Relationship Id="rId%d" Type="%s/sharedStrings" Target="sharedStrings.xml"/>' % (n + 1, rel))
        parts['xl/styles.xml'] = self.styles or '<styleSheet xmlns="%s"><fonts count="1"><font/></fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="2"><xf/><xf fillId="0" applyFill="1"/></cellXfs></styleSheet>' % ns
        rels.append('<Relationship Id="rId%d" Type="%s/styles" Target="styles.xml"/>' % (n + 2, rel))
        if self.dynamic:
            parts['xl/metadata.xml'] = ('<metadata xmlns="%s" xmlns:xda="http://schemas.microsoft.com/office/spreadsheetml/2017/dynamicarray"><metadataTypes count="1"><metadataType name="XLDAPR" minSupportedVersion="120000" copy="1" pasteAll="1" '
                                        'pasteValues="1" merge="1" splitFirst="1" rowColShift="1" clearFormats="1" clearComments="1" assign="1" coerce="1" cellMeta="1"/></metadataTypes><futureMetadata name="XLDAPR" count="1"><bk><extLst>'
                                        '<ext uri="{bdbb8cdc-fa1e-496e-a857-3c3f30c029c3}"><xda:dynamicArrayProperties fDynamic="1" fCollapsed="0"/></ext></extLst></bk></futureMetadata><cellMetadata count="1"><bk><rc t="1" v="0"/></bk></cellMetadata></metadata>') % MAIN
            rels.append('<Relationship Id="rId%d" Type="%s/sheetMetadata" Target="metadata.xml"/>' % (n + 3, rel))
        for i, (name, data) in enumerate(self.parts.items()):
            parts[name] = data[0] if isinstance(data, tuple) else data
            if isinstance(data, tuple):
                rels.append('<Relationship Id="rIdX%d" Type="%s" Target="/%s"/>' % (i, data[1], name))
        sheets = ''.join('<sheet name="%s" sheetId="%d"%s r:id="rId%d"/>' % (esc(s.name), i, ' state="%s"' % s.state if s.state else '', i) for i, s in enumerate(self.sheets, 1))
        parts['xl/workbook.xml'] = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<workbook xmlns="%s" xmlns:r="%s"%s>%s<sheets>%s</sheets>%s%s%s</workbook>' % (
            ns, rel, ' conformance="strict"' if self.strict else '', self.build, sheets, self.after, '<definedNames>%s</definedNames>' % self.names if self.names else '', self.calc)
        parts['xl/_rels/workbook.xml.rels'] = '<Relationships xmlns="%s">%s</Relationships>' % (PKG, ''.join(rels))
        parts['_rels/.rels'] = '<Relationships xmlns="%s"><Relationship Id="rId1" Type="%s/officeDocument" Target="xl/workbook.xml"/><Relationship Id="rId2" Type="%s/extended-properties" Target="docProps/app.xml"/></Relationships>' % (PKG, rel, rel)
        if self.app:
            parts['docProps/app.xml'] = '<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>%s</Application></Properties>' % self.app
        parts['[Content_Types].xml'] = ('<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
                                        '<Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>%s</Types>') % ''.join(types)
        with zipfile.ZipFile(path, 'w', zipfile.ZIP_STORED if stored else zipfile.ZIP_DEFLATED, compresslevel=None if stored else 6) as z:
            for name in ['[Content_Types].xml', '_rels/.rels', 'xl/workbook.xml'] + [p for p in parts if p not in ('[Content_Types].xml', '_rels/.rels', 'xl/workbook.xml')]:
                z.writestr(zipfile.ZipInfo(name, (2026, 12, 25, 0, 0, 0)), parts[name], zipfile.ZIP_STORED if stored else zipfile.ZIP_DEFLATED)
        return path


def name(n, text, attrs=''):
    return '<definedName name="%s"%s>%s</definedName>' % (n, ' ' + attrs if attrs else '', esc(text))
