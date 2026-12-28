#!/usr/bin/env python3
"""Writes twelve small invented workbooks. Each one shows one reason why a workbook is slow or big.
Every workbook exists in English and in Arabic (sheets from right to left). All shops, items and numbers are invented.
FOLDER/after holds the same workbooks after the repair (not for 10 and 12): all results must stay the same.
Standard library only. The output is always the same, byte for byte.   use: make_samples.py FOLDER"""
import json, os, random, sys, zipfile
from datetime import date
from xml.sax.saxutils import escape

MAIN = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main'
REL = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
PKG = 'http://schemas.openxmlformats.org/package/2006/'
CT = 'application/vnd.openxmlformats-officedocument.'
HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
LAST = 1048576
AFTER = False                                        # True while the repaired files are written
day = lambda y, m, d: (date(y, m, d) - date(1899, 12, 30)).days

def col(n):
    s = ''
    while n: n, r = divmod(n - 1, 26); s = chr(65 + r) + s
    return s
at = lambda c, r: col(c) + str(r)
q = lambda name: "'" + name.replace("'", "''") + "'" if not name.isascii() or ' ' in name else name   # sheet name inside a formula

# styles by number: 0 plain, 1 heading, 2 date, 3 whole number with separators, 4 yellow, 5 percent, 6 two decimals
STYLES = HEAD + '<styleSheet xmlns="%s"><fonts count="2"><font><sz val="11"/><name val="Calibri"/><family val="2"/></font><font><b/><sz val="11"/><name val="Calibri"/><family val="2"/></font></fonts><fills count="4"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFE4ECE9"/><bgColor indexed="64"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFFF6D6"/><bgColor indexed="64"/></patternFill></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="7"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="2" borderId="0" xfId="0" applyFont="1" applyFill="1"/><xf numFmtId="14" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/><xf numFmtId="3" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/><xf numFmtId="0" fontId="0" fillId="3" borderId="0" xfId="0" applyFill="1"/><xf numFmtId="10" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/><xf numFmtId="4" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles><dxfs count="3"><dxf><fill><patternFill><bgColor rgb="FFFFD9D0"/></patternFill></fill></dxf><dxf><fill><patternFill><bgColor rgb="FFFFF0C2"/></patternFill></fill></dxf><dxf><fill><patternFill><bgColor rgb="FFD8F0E0"/></patternFill></fill></dxf></dxfs></styleSheet>' % MAIN

class F:                                             # a formula with its stored result; own = how it is written into the file
    def __init__(s, text, value, own=None): s.text, s.value, s.own = text, value, own

class Sheet:
    def __init__(s, book, name, widths=()):
        s.book, s.name, s.rows, s.widths, s.after, s.rels, s.shared = book, name, {}, widths, {}, [], {}
        s.height = {}
    def put(s, c, r, v, style=0): s.rows.setdefault(r, {})[c] = (v, style)
    def line(s, r, values, styles=(), first=1):
        for i, v in enumerate(values):
            if v is not None: s.put(first + i, r, v, styles[i] if i < len(styles) else 0)
    def fill(s, c, r0, texts, values, style=0):
        """One column of formulas that was filled down: written as one shared formula, as Excel does it when nothing points to another sheet."""
        n = len(values)
        if '!' in texts(r0):                         # Excel never shares a formula that points to another sheet, and throws such formulas away: check_shared.py
            for i in range(n): s.put(c, r0 + i, F(texts(r0 + i), values[i]), style)
            return
        k = len(s.shared); s.shared[k] = 1
        for i in range(n):
            own = '<f t="shared" ref="%s:%s" si="%d">%s</f>' % (at(c, r0), at(c, r0 + n - 1), k, escape(texts(r0))) if i == 0 else '<f t="shared" si="%d"/>' % k
            s.put(c, r0 + i, F(texts(r0 + i), values[i], own), style)
    def rel(s, kind, target): s.rels.append((kind, target)); return 'rId%d' % len(s.rels)
    def xml(s):
        out = []; last = [1, 1]
        for r in sorted(s.rows):
            cells = []
            for c in sorted(s.rows[r]):
                v, st = s.rows[r][c]; a = ' r="%s"%s' % (at(c, r), ' s="%d"' % st if st else ''); last = [max(last[0], c), r]
                f = ''
                if isinstance(v, F): f = v.own or '<f>%s</f>' % escape(v.text); v = v.value
                if v is None: cells.append('<c%s/>' % a if not f else '<c%s>%s</c>' % (a, f))
                elif isinstance(v, str): cells.append('<c%s t="str">%s<v>%s</v></c>' % (a, f, escape(v)) if f else '<c%s t="s"><v>%d</v></c>' % (a, s.book.text(v)))
                else: cells.append('<c%s>%s<v>%s</v></c>' % (a, f, repr(v) if isinstance(v, int) else '%.15g' % v))
            out.append('<row r="%d"%s>%s</row>' % (r, s.height.get(r, ''), ''.join(cells)))
        cols = '<cols>%s</cols>' % ''.join('<col min="%d" max="%d" width="%s" customWidth="1"/>' % (i, i, w) for i, w in enumerate(s.widths, 1)) if s.widths else ''
        order = ['conditionalFormatting', 'dataValidations', 'pageMargins', 'drawing']
        s.after.setdefault('pageMargins', '<pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/>')
        view = '<sheetViews><sheetView%s%s workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/><selection pane="bottomLeft" activeCell="A2" sqref="A2"/></sheetView></sheetViews>' % (' rightToLeft="1"' if s.book.rtl else '', ' tabSelected="1"' if s.book.sheets[0] is s else '')
        return HEAD + '<worksheet xmlns="%s" xmlns:r="%s"><dimension ref="A1:%s"/>%s<sheetFormatPr defaultRowHeight="15"/>%s<sheetData>%s</sheetData>%s</worksheet>' % (MAIN, REL, at(*last), view, cols, ''.join(out), ''.join(s.after.get(k, '') for k in order))

# Which program saved the file last: lastEdited, rupBuild, calcId. On Windows rupBuild is 10,000 + the build: 30625 is build 20625 (version 2611, December 2026).
NEW, OLD = ('7', '30625', '191029'), ('6', '14420', '162913')       # OLD is what the first Excel 2016 writes: it keeps no index for lookups

SAVED = {False: '2026-12-31T08:00:00Z', True: '2026-12-31T09:00:00Z'}       # the repaired copy was saved an hour later: two versions of one file are put into this order

class Book:
    def __init__(s, lang, after=False): s.after = after; s.lang, s.rtl, s.sheets, s.strings, s.names, s.parts, s.links, s.caches, s.by, s.calc = lang, lang == 'ar', [], {}, [], {}, [], [], NEW, ''
    def text(s, t): return s.strings.setdefault(t, len(s.strings))
    def sheet(s, name, widths=()): x = Sheet(s, name, widths); s.sheets.append(x); return x
    def part(s, name, kind, body): s.parts[name] = (kind, body)
    def save(s, path):
        files = {}; types = {}
        for i, x in enumerate(s.sheets, 1):
            files['xl/worksheets/sheet%d.xml' % i] = x.xml(); types['xl/worksheets/sheet%d.xml' % i] = CT + 'spreadsheetml.worksheet+xml'
            if x.rels: files['xl/worksheets/_rels/sheet%d.xml.rels' % i] = rels(x.rels)
        rel = [('worksheet', 'worksheets/sheet%d.xml' % i) for i in range(1, len(s.sheets) + 1)] + [('styles', 'styles.xml'), ('sharedStrings', 'sharedStrings.xml')]
        ext = ''.join('<externalReference r:id="rId%d"/>' % (len(rel) + i) for i in range(1, len(s.links) + 1)); rel += [('externalLink', x) for x in s.links]
        piv = ''.join('<pivotCache cacheId="%d" r:id="rId%d"/>' % (i, len(rel) + i) for i in range(1, len(s.caches) + 1)); rel += [('pivotCacheDefinition', x) for x in s.caches]
        names = ''.join('<definedName name="%s"%s>%s</definedName>' % (n, ' hidden="1"' if h else '', escape(v)) for n, h, v in s.names)
        files['xl/workbook.xml'] = HEAD + '<workbook xmlns="%s" xmlns:r="%s"><fileVersion appName="xl" lastEdited="%s" lowestEdited="%s" rupBuild="%s"/><workbookPr/><bookViews><workbookView xWindow="0" yWindow="0" windowWidth="24000" windowHeight="12000"/></bookViews><sheets>%s</sheets>%s%s<calcPr calcId="%s"%s/>%s</workbook>' % (MAIN, REL, s.by[0], s.by[0], s.by[1], ''.join('<sheet name="%s" sheetId="%d" r:id="rId%d"/>' % (escape(x.name), i, i) for i, x in enumerate(s.sheets, 1)),
            '<externalReferences>%s</externalReferences>' % ext if ext else '', '<definedNames>%s</definedNames>' % names if names else '', s.by[2], s.calc, '<pivotCaches>%s</pivotCaches>' % piv if piv else '')
        types['xl/workbook.xml'] = CT + 'spreadsheetml.sheet.main+xml'
        files['xl/_rels/workbook.xml.rels'] = rels(rel); files['xl/styles.xml'] = STYLES; types['xl/styles.xml'] = CT + 'spreadsheetml.styles+xml'
        files['xl/sharedStrings.xml'] = HEAD + '<sst xmlns="%s" uniqueCount="%d">%s</sst>' % (MAIN, len(s.strings), ''.join('<si><t xml:space="preserve">%s</t></si>' % escape(t) for t in s.strings)); types['xl/sharedStrings.xml'] = CT + 'spreadsheetml.sharedStrings+xml'
        for n, (k, b) in s.parts.items():
            files[n] = b
            if k: types[n] = k
        files['docProps/app.xml'] = HEAD + '<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>Microsoft Excel</Application><AppVersion>16.0300</AppVersion></Properties>'; types['docProps/app.xml'] = CT + 'extended-properties+xml'
        files['docProps/core.xml'] = HEAD + '<cp:coreProperties xmlns:cp="%smetadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dcterms:created xsi:type="dcterms:W3CDTF">%s</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">%s</dcterms:modified></cp:coreProperties>' % (PKG, SAVED[False], SAVED[s.after]); types['docProps/core.xml'] = 'application/vnd.openxmlformats-package.core-properties+xml'
        files['_rels/.rels'] = rels([('officeDocument', 'xl/workbook.xml'), ('extended-properties', 'docProps/app.xml'), ('core-properties', 'docProps/core.xml')])
        files['[Content_Types].xml'] = HEAD + '<Types xmlns="%scontent-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>%s</Types>' % (PKG, ''.join('<Override PartName="/%s" ContentType="%s"/>' % x for x in sorted(types.items())))
        with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for n in sorted(files, key=lambda n: (n != '[Content_Types].xml', n != '_rels/.rels', n)):
                i = zipfile.ZipInfo(n, (2026, 1, 1, 0, 0, 0)); i.compress_type = zipfile.ZIP_DEFLATED; i.external_attr = 0o644 << 16; z.writestr(i, files[n])
def rels(x): return HEAD + '<Relationships xmlns="%srelationships">%s</Relationships>' % (PKG, ''.join('<Relationship Id="rId%d" Type="%s/%s" Target="%s"%s/>' % (i, PKG + 'relationships/metadata' if k == 'core-properties' else REL, k, escape(t), ' TargetMode="External"' if k in ('externalLinkPath', 'hyperlink') else '') for i, (k, t) in enumerate(x, 1)))

# ------------------------------------------------------------------ words
W = {
 'en': dict(orders='Orders', prices='Price list', report='Report', invoices='Invoices', age='Open by age', tasks='Tasks', house='Household', budget='Budget', sales='Sales', byshop='By shop', byitem='By item', plan='Loan plan', stock='Stock',
   date='Date', shop='Shop', amount='Amount', total='Running total', item='Item', pieces='Pieces', name='Name', unit='Unit', price='Price', weight='Weight', shelf='Shelf', month='Month', invoice='Invoice', days='Age in days', olderthan='Days from', to='to', task='Task', due='Due', state='State', who='Person', open_='open', done='done', late='late', year='Year', rent='Rent', food='Food', car='Car', other='Other', line='Line', planned='Planned', real='Real', diff='Difference', sum='Sum', loan='Loan', rate='Rate per year', payment='Payment', rest='Rest', interest='Interest', months='Months', paid='Interest in all', what='What if', min='Lowest stock', have='In stock', order='To order', value='Value', piece='piece', box='box', overdue='Overdue', row='Row in the list', customer='Customer', C='Customer %03d', S='Shop %02d', I='Item %04d', P='Person %02d', T='Task %04d', L='Cost line %02d', source='taken from', none='no'),
 'ar': dict(orders='الطلبات', prices='قائمة الأسعار', report='التقرير', invoices='الفواتير', age='المفتوح حسب العمر', tasks='المهام', house='مصاريف البيت', budget='الميزانية', sales='المبيعات', byshop='حسب المتجر', byitem='حسب الصنف', plan='خطة القرض', stock='المخزون',
   date='التاريخ', shop='المتجر', amount='المبلغ', total='المجموع التراكمي', item='الصنف', pieces='العدد', name='الاسم', unit='الوحدة', price='السعر', weight='الوزن', shelf='الرف', month='الشهر', invoice='الفاتورة', days='العمر بالأيام', olderthan='من يوم', to='إلى', task='المهمة', due='الموعد', state='الحالة', who='المسؤول', open_='مفتوحة', done='منتهية', late='متأخرة', year='السنة', rent='الإيجار', food='الطعام', car='السيارة', other='أخرى', line='البند', planned='المخطط', real='الفعلي', diff='الفرق', sum='المجموع', loan='القرض', rate='النسبة في السنة', payment='القسط', rest='المتبقي', interest='الفائدة', months='الأشهر', paid='مجموع الفوائد', what='ماذا لو', min='أقل مخزون', have='الموجود', order='المطلوب', value='القيمة', piece='حبة', box='كرتون', overdue='المتأخرات', row='الصف في القائمة', customer='العميل', C='عميل %03d', S='متجر %02d', I='صنف %04d', P='شخص %02d', T='مهمة %04d', L='بند %02d', source='مأخوذ من', none='لا'),
}
TRUTH = {}
def truth(lang, name, **k):
    if lang == 'en' and not AFTER: TRUTH[name] = k

# ------------------------------------------------------------------ the twelve workbooks
def orders(b, w, R, n, items=300, shops=12):
    return [(day(2026, 1, 1) + i * 360 // n, R.randrange(1, shops + 1), R.randrange(1, items + 1), R.randrange(1, 40), R.randrange(12, 960)) for i in range(n)]

def s01_running_total(b, w, R, n=60000):
    s = b.sheet(w['orders'], (12, 12, 16)); s.line(1, [w['date'], w['amount'], w['total']], [1] * 3)
    rows = orders(b, w, R, n); t, run = 0, []
    for i, (d, sh, it, p, a) in enumerate(rows): s.line(i + 2, [d, a], [2, 3]); t += a; run.append(t)
    s.fill(3, 2, lambda r: 'SUM(OFFSET(C%d,-1,0),B%d)' % (r, r) if AFTER else 'SUM($B$2:B%d)' % r, run, 3)
    truth(b.lang, 'running-total', card='A1', says='column', cause='growing range', column='Orders!C', formulas=n, reads=n * (n + 1) // 2, better='SUM(OFFSET(C2,-1,0),B2)', simpler='SUM(C1,B2)', checks=['K10', 'K11', 'K12', 'K13'], reads_after=2 * n)

def s02_five_lookups(b, w, R, n=5000, m=12000, new=1500):
    b.by = OLD; s = b.sheet(w['orders'], (12, 10, 14, 10, 10, 10, 10)); p = b.sheet(w['prices'], (12, 14, 10, 10, 10, 10))
    s.line(1, [w['item'], w['pieces'], w['name'], w['unit'], w['price'], w['weight'], w['shelf']], [1] * 7); p.line(1, [w['item'], w['name'], w['unit'], w['price'], w['weight'], w['shelf']], [1] * 6)
    ids = sorted(R.sample(range(10000, 99999), m)); tab = {x: (w['I'] % (i + 1), w['box'] if i % 3 else w['piece'], R.randrange(3, 900), R.randrange(1, 60), 'R%02d' % R.randrange(1, 40)) for i, x in enumerate(ids)}
    R.shuffle(ids)
    for i, x in enumerate(ids): p.line(i + 2, [x, *tab[x]])
    want = [R.choice(ids[-new:]) for _ in range(n)]       # new items stand at the end of the list, and they are the ones that people order
    for i, x in enumerate(want): s.line(i + 2, [x, R.randrange(1, 40)])
    place = {x: i + 1 for i, x in enumerate(ids)}; P = q(w['prices'])
    for k in range(5): s.fill(3 + k, 2, lambda r, k=k: 'INDEX(%s!%s$2:%s$%d,$H%d)' % (P, col(k + 2), col(k + 2), m + 1, r) if AFTER else 'VLOOKUP($A%d,%s!$A$2:$F$%d,%d,FALSE)' % (r, P, m + 1, k + 2), [tab[x][k] for x in want])
    if AFTER: s.put(8, 1, w['row'], 1); s.fill(8, 2, lambda r: 'MATCH($A%d,%s!$A$2:$A$%d,0)' % (r, P, m + 1), [place[x] for x in want])
    truth(b.lang, 'five-lookups', card='A3', says='columns, but only in an old program', cause='same search for every column', column='Orders!C:G', formulas=5 * n, reads=5 * n * m, reads_until_found=5 * sum(place[x] for x in want), better="H2: MATCH($A2,'Price list'!$A$2:$A$%d,0) and C2: INDEX('Price list'!B$2:B$%d,$H2)" % (m + 1, m + 1), checks=['K10', 'K13'], reads_after=sum(place[x] for x in want) + 5 * n * 2)

def s03_whole_columns(b, w, R, n=3000, shops=60):
    s = b.sheet(w['report'], (14,) + (9,) * 12); o = b.sheet(w['orders'], (12, 10, 14, 12))
    o.line(1, [w['date'], w['month'], w['shop'], w['amount']], [1] * 4); rows = orders(b, w, R, n, shops=shops); g = {}
    for i, (d, sh, it, p, a) in enumerate(rows):
        m = min(12, 1 + (d - day(2026, 1, 1)) // 30); o.line(i + 2, [d, m, w['S'] % sh, a], [2, 0, 0, 3]); g[sh, m] = g.get((sh, m), 0) + a
    s.line(1, [w['shop']] + list(range(1, 13)), [1] * 13); O = q(w['orders'])
    for sh in range(1, shops + 1):
        s.put(1, sh + 1, w['S'] % sh)
        for m in range(1, 13):
            k = 'SUMIFS(%s!$D:$D,%s!$C:$C,$A%d,%s!$B:$B,%s$1)' % (O, O, sh + 1, O, col(m + 1)) if AFTER else 'SUMPRODUCT((%s!$C:$C=$A%d)*(%s!$B:$B=%s$1),%s!$D:$D)' % (O, sh + 1, O, col(m + 1), O)
            s.put(m + 1, sh + 1, F(k, g.get((sh, m), 0)), 3)
    k = 12 * shops; truth(b.lang, 'whole-columns', card='A8', says='columns', cause='SUMPRODUCT over whole columns', column='Report!B:M', formulas=k, reads=3 * k * LAST, better='SUMIFS(Orders!$D:$D,Orders!$C:$C,$A2,Orders!$B:$B,B$1)', checks=['K2', 'K3', 'K4', 'K5', 'K6', 'K10', 'K14', 'K16'], reads_after=3 * k * (n + 1))

def s04_always_again(b, w, R, n=3000, people=200, saved=day(2026, 12, 31)):
    a = b.sheet(w['overdue'], (16, 12)); s = b.sheet(w['invoices'], (12, 12, 16, 12)); s.line(1, [w['date'], w['invoice'], w['customer'], w['amount']], [1] * 4)
    rows = [(saved - 119 + i * 120 // n, R.randrange(1, people + 1), R.randrange(12, 9600)) for i in range(n)]; g = {}      # unpaid invoices of the last 120 days
    for i, (d, c, x) in enumerate(rows):
        s.line(i + 2, [d, 10001 + i, w['C'] % c, x], [2, 0, 0, 3])
        if d < saved - 30: g[c] = g.get(c, 0) + x
    a.line(1, [w['customer'], w['amount']], [1, 1]); O = q(w['invoices'])
    for c in range(1, people + 1): a.put(1, c + 1, w['C'] % c)
    a.fill(2, 2, lambda r: 'SUMIFS(%s!$D:$D,%s!$C:$C,$A%d,%s!$A:$A,"<"&TODAY()-30)' % (O, O, r, O) if AFTER else 'SUMPRODUCT((%s!$C:$C=$A%d)*(%s!$A:$A<TODAY()-30),%s!$D:$D)' % (O, r, O, O), [g.get(c, 0) for c in range(1, people + 1)], 3)
    truth(b.lang, 'always-again', card='A9', says='column, after every change', cause='volatile function in heavy formulas', column='Overdue!B', formulas=people, after_every_change=people, reads=3 * people * LAST, better='SUMIFS(Invoices!$D:$D,Invoices!$C:$C,$A2,Invoices!$A:$A,"<"&TODAY()-30)', checks=['K2', 'K3', 'K4', 'K5', 'K6', 'K10', 'K14', 'K16', 'K17'], reads_after=3 * people * (n + 1))

def s05_copied_rules(b, w, R, n=2000):
    s = b.sheet(w['tasks'], (14, 12, 14, 12, 12)); s.line(1, [w['task'], w['due'], w['who'], w['state'], w['days']], [1] * 5); st = [w['open_'], w['done'], w['late']]
    for i in range(n): s.line(i + 2, [w['T'] % (i + 1), day(2026, 1, 1) + R.randrange(360), w['P'] % R.randrange(1, 9), R.choice(st), R.randrange(1, 30)], [0, 2])
    rule = lambda ref, r, p: '<conditionalFormatting sqref="%s">%s</conditionalFormatting>' % (ref, ''.join('<cfRule type="expression" dxfId="%d" priority="%d"><formula>$D%d="%s"</formula></cfRule>' % (k, p + k + 1, r, st[(2, 0, 1)[k]]) for k in range(3)))
    s.after['conditionalFormatting'] = rule('A2:E%d' % (n + 1), 2, 0) if AFTER else ''.join(rule('A%d:E%d' % (r, r), r, 3 * (r - 2)) for r in range(2, n + 2))
    truth(b.lang, 'copied-rules', card='B1', says='file', cause='colour rules copied again and again', column='Tasks!A:E', formulas=0, rules=3 * n, different_rules=3)

def s06_empty_cells(b, w, R, n=400, m=30000, c=8):
    s = b.sheet(w['stock'], (14, 12, 12, 12, 10, 10, 10, 10)); s.line(1, [w['item'], w['have'], w['min'], w['order'], None, None, None, None], [1] * 4)
    for i in range(n):
        h, l = R.randrange(0, 90), R.randrange(10, 60); s.line(i + 2, [w['I'] % (i + 1), h, l, F('MAX(0,C%d-B%d)' % (i + 2, i + 2), max(0, l - h))], [4] * 4)
        for k in range(5, c + 1): s.put(k, i + 2, None, 4)
    for r in range(n + 2, n + 2 if AFTER else m + 2):
        for k in range(1, c + 1): s.put(k, r, None, 4)
    truth(b.lang, 'empty-cells', card='C1', says='file', cause='used range far too large', column='Stock!A:H', formulas=n, empty_formatted=(m - n) * c + n * 4, below_the_data=(m - n) * c, last_real_row=n + 1, last_used_row=m + 1)

def s07_invisible_drawings(b, w, R, n=8000):
    s = b.sheet(w['house'], (12, 10, 10, 10, 10, 12)); s.line(1, [w['month'], w['rent'], w['food'], w['car'], w['other'], w['sum']], [1] * 6)
    for m in range(1, 13):
        v = [2400, R.randrange(900, 1600), R.randrange(200, 700), R.randrange(50, 900)]; s.line(m + 1, [m] + v + [F('SUM(B%d:E%d)' % (m + 1, m + 1), sum(v))], [0] + [3] * 5)
    truth(b.lang, 'invisible-drawings', card='B3', says='file', cause='thousands of invisible drawings', column='Household', formulas=12, drawings=n, hidden=n)
    if AFTER: return
    A = 'http://schemas.openxmlformats.org/drawingml/2006/'
    b.part('xl/drawings/drawing1.xml', CT + 'drawing+xml', HEAD + '<xdr:wsDr xmlns:xdr="%sspreadsheetDrawing" xmlns:a="%smain">%s</xdr:wsDr>' % (A, A, ''.join('<xdr:twoCellAnchor editAs="oneCell"><xdr:from><xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>%d</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>1</xdr:col><xdr:colOff>9525</xdr:colOff><xdr:row>%d</xdr:row><xdr:rowOff>9525</xdr:rowOff></xdr:to><xdr:sp macro="" textlink=""><xdr:nvSpPr><xdr:cNvPr id="%d" name="Text Box %d" hidden="1"/><xdr:cNvSpPr txBox="1"/></xdr:nvSpPr><xdr:spPr><a:xfrm><a:off x="609600" y="%d"/><a:ext cx="9525" cy="9525"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></xdr:spPr><xdr:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang="en-US"/></a:p></xdr:txBody></xdr:sp><xdr:clientData/></xdr:twoCellAnchor>' % (1 + i % 12, 1 + i % 12, i + 2, i + 1, (1 + i % 12) * 190500) for i in range(n))))
    s.after['drawing'] = '<drawing r:id="%s"/>' % s.rel('drawing', '../drawings/drawing1.xml')

def s08_dead_names(b, w, R, n=5000):
    s = b.sheet(w['budget'], (16, 12, 12, 12)); s.line(1, [w['line'], w['planned'], w['real'], w['diff']], [1] * 4)
    for i in range(30):
        p, x = R.randrange(100, 9000), R.randrange(100, 9000); s.line(i + 2, [w['L'] % (i + 1), p, x, F('B%d-C%d' % (i + 2, i + 2), p - x)], [0, 3, 3, 3])
    s.line(32, [w['sum'], F('SUM(Planned)', sum(s.rows[r][2][0] for r in range(2, 32)))], [1, 3])
    names = {'_x%05d_%s' % (i, ''.join(R.choice('ABCDEFGHKLMNPRSTUVW') for _ in range(5))): '#REF!' for i in range(0 if AFTER else n)}
    b.names = sorted([(k, True, v) for k, v in names.items()] + [('Planned', False, '%s!$B$2:$B$31' % q(w['budget']))], key=lambda x: x[0].lower())
    truth(b.lang, 'dead-names', card='C3', says='file', cause='names that point nowhere', column='workbook', formulas=31, names=n + 1, broken=n, hidden=n, used=1)

def s09_stored_twice(b, w, R, n=4000):
    s = b.sheet(w['sales'], (12, 14, 14, 10, 12)); head = [w['date'], w['shop'], w['item'], w['pieces'], w['amount']]; s.line(1, head, [1] * 5)
    rows = [(d, sh, it, p, p * (7 + it)) for d, sh, it, p, _ in orders(b, w, R, n, items=40)]
    for i, (d, sh, it, p, a) in enumerate(rows): s.line(i + 2, [d, w['S'] % sh, w['I'] % it, p, a], [2, 0, 0, 3, 3])
    lo, hi = min(r[0] for r in rows), max(r[0] for r in rows); iso = lambda d: date.fromordinal(d + date(1899, 12, 30).toordinal()).isoformat() + 'T00:00:00'
    shops = ''.join('<s v="%s"/>' % (w['S'] % i) for i in range(1, 13)); items = ''.join('<s v="%s"/>' % (w['I'] % i) for i in range(1, 41))
    field = lambda i, x: '<cacheField name="%s" numFmtId="%d"><sharedItems%s</cacheField>' % (head[i], 14 if i == 0 else 0, x)
    num = lambda i: ' containsSemiMixedTypes="0" containsString="0" containsNumber="1" containsInteger="1" minValue="%d" maxValue="%d"/>' % (min(r[i] for r in rows), max(r[i] for r in rows))
    def store(k):
        b.part('xl/pivotCache/pivotCacheDefinition%d.xml' % k, CT + 'spreadsheetml.pivotCacheDefinition+xml', HEAD + '<pivotCacheDefinition xmlns="%s" xmlns:r="%s" r:id="rId1" refreshedBy="sample" refreshedDate="%d" createdVersion="6" refreshedVersion="6" minRefreshableVersion="3" recordCount="%d"><cacheSource type="worksheet"><worksheetSource ref="A1:E%d" sheet="%s"/></cacheSource><cacheFields count="5">%s</cacheFields></pivotCacheDefinition>' % (MAIN, REL, day(2026, 12, 31), n, n + 1, w['sales'],
            field(0, ' containsSemiMixedTypes="0" containsNonDate="0" containsDate="1" containsString="0" minDate="%s" maxDate="%s"/>' % (iso(lo), iso(hi + 1))) + field(1, ' count="12">%s</sharedItems>' % shops) + field(2, ' count="40">%s</sharedItems>' % items) + field(3, num(3)) + field(4, num(4))))
        b.part('xl/pivotCache/_rels/pivotCacheDefinition%d.xml.rels' % k, None, rels([('pivotCacheRecords', 'pivotCacheRecords%d.xml' % k)]))
        b.part('xl/pivotCache/pivotCacheRecords%d.xml' % k, CT + 'spreadsheetml.pivotCacheRecords+xml', HEAD + '<pivotCacheRecords xmlns="%s" xmlns:r="%s" count="%d">%s</pivotCacheRecords>' % (MAIN, REL, n, ''.join('<r><d v="%s"/><x v="%d"/><x v="%d"/><n v="%d"/><n v="%d"/></r>' % (iso(d), sh - 1, it - 1, p, a) for d, sh, it, p, a in rows)))
        b.caches.append('pivotCache/pivotCacheDefinition%d.xml' % k)
    for k, (title, f, count) in enumerate(((w['byshop'], 1, 12), (w['byitem'], 2, 40)), 1):
        c = 1 if AFTER else k               # the number of the stored data that this pivot table uses
        if c == k: store(k)
        t = b.sheet(title, (16, 14)); label = w['S'] if f == 1 else w['I']; sums = [sum(r[4] for r in rows if r[f] == i) for i in range(1, count + 1)]
        t.line(3, [head[f], '%s: %s' % (w['sum'], head[4])], [1, 1])
        for i in range(count): t.line(i + 4, [label % (i + 1), sums[i]], [0, 3])
        t.line(count + 4, [w['sum'], sum(sums)], [1, 3])
        axis = lambda i: '<pivotField axis="axisRow" showAll="0"><items count="%d">%s<item t="default"/></items></pivotField>' % (count + 1, ''.join('<item x="%d"/>' % j for j in range(count))) if i == f else '<pivotField%s showAll="0"/>' % (' dataField="1"' if i == 4 else ' numFmtId="14"' if i == 0 else '')
        b.part('xl/pivotTables/pivotTable%d.xml' % k, CT + 'spreadsheetml.pivotTable+xml', HEAD + '<pivotTableDefinition xmlns="%s" name="PivotTable%d" cacheId="%d" applyNumberFormats="0" applyBorderFormats="0" applyFontFormats="0" applyPatternFormats="0" applyAlignmentFormats="0" applyWidthHeightFormats="1" dataCaption="%s" grandTotalCaption="%s" rowHeaderCaption="%s" updatedVersion="6" minRefreshableVersion="3" useAutoFormatting="1" itemPrintTitles="1" createdVersion="6" indent="0" outline="1" outlineData="1" multipleFieldFilters="0"><location ref="A3:B%d" firstHeaderRow="1" firstDataRow="1" firstDataCol="1"/><pivotFields count="5">%s</pivotFields><rowFields count="1"><field x="%d"/></rowFields><rowItems count="%d">%s<i t="grand"><x/></i></rowItems><colItems count="1"><i/></colItems><dataFields count="1"><dataField name="%s: %s" fld="4" baseField="0" baseItem="0" numFmtId="3"/></dataFields><pivotTableStyleInfo name="PivotStyleLight16" showRowHeaders="1" showColHeaders="1" showRowStripes="0" showColStripes="0" showLastColumn="1"/></pivotTableDefinition>' % (MAIN, k, c, w['value'], w['sum'], head[f], count + 4, ''.join(axis(i) for i in range(5)), f, count + 1, ''.join('<i><x%s/></i>' % (' v="%d"' % j if j else '') for j in range(count)), w['sum'], head[4]))
        b.part('xl/pivotTables/_rels/pivotTable%d.xml.rels' % k, None, rels([('pivotCacheDefinition', '../pivotCache/pivotCacheDefinition%d.xml' % c)]))
        t.rel('pivotTable', '../pivotTables/pivotTable%d.xml' % k)
    truth(b.lang, 'stored-twice', card='C5', says='file', cause='pivot data stored twice', column='Sales!A:E', formulas=0, caches=2, records=2 * n, same_records=True)

def s10_other_files(b, w, R, n=300):
    s = b.sheet(w['prices'], (14, 12, 12, 12, 12)); s.line(1, [w['item'], '2024', '2025', '2026', w['diff']], [1] * 5)
    files = ['file:///\\\\files.example\\planning\\Prices%202024.xlsx', 'file:///\\\\files.example\\planning\\Prices%202025.xlsx', 'Prices%202026.xlsx']; v = [[R.randrange(5, 900) for _ in range(3)] for _ in range(n)]
    for i in range(n):
        r = i + 2; s.put(1, r, w['I'] % (i + 1))
        for k in range(3): s.put(k + 2, r, F('[%d]Prices!$B$%d' % (k + 1, r), v[i][k]), 3)
        s.put(5, r, F('D%d-C%d' % (r, r), v[i][2] - v[i][1]), 3)
    for k in range(3):
        b.part('xl/externalLinks/externalLink%d.xml' % (k + 1), CT + 'spreadsheetml.externalLink+xml', HEAD + '<externalLink xmlns="%s"><externalBook xmlns:r="%s" r:id="rId1"><sheetNames><sheetName val="Prices"/></sheetNames><sheetDataSet><sheetData sheetId="0">%s</sheetData></sheetDataSet></externalBook></externalLink>' % (MAIN, REL, ''.join('<row r="%d"><cell r="B%d"><v>%d</v></cell></row>' % (i + 2, i + 2, v[i][k]) for i in range(n))))
        b.part('xl/externalLinks/_rels/externalLink%d.xml.rels' % (k + 1), None, rels([('externalLinkPath', files[k])])); b.links.append('externalLinks/externalLink%d.xml' % (k + 1))
    truth(b.lang, 'other-files', card='A11', says='links', cause='links to other workbooks', column='Price list!B:D', formulas=4 * n, linked=3 * n, files=3, on_network=2)

def s11_what_if(b, w, R, n=360):
    b.calc = ' calcMode="autoNoTable"' if AFTER else ''; s = b.sheet(w['plan'], (18, 14, 12, 12, 4, 12) + (11,) * 40); pay = 5400
    def model(loan, rate):
        rest = loan; out = []; paid = 0.0 # added by hand: since version 3.12 the sum() of Python gives another last digit
        for _ in range(n): z = rest * rate / 12; rest = max(0.0, rest + z - pay); out.append((z, rest)); paid += z
        return out, paid
    loan, rate = 900000, 0.045; rows, paid = model(loan, rate)
    s.line(1, [w['loan'], loan, w['paid'], F('SUM(B6:B%d)' % (n + 5), paid)], [1, 3, 1, 3]); s.line(2, [w['rate'], rate], [1, 5]); s.line(3, [w['payment'], pay], [1, 3]); s.line(5, [w['month'], w['interest'], w['rest']], [1] * 3)
    for i, (z, rest) in enumerate(rows):
        r = i + 6; before = '$B$1' if i == 0 else 'C%d' % (r - 1); s.line(r, [i + 1, F('%s*$B$2/12' % before, z), F('MAX(0,%s+B%d-$B$3)' % (before, r), rest)], [0, 6, 6])
    s.put(6, 5, F('D1', paid), 1); loans = [500000 + 12500 * i for i in range(40)]; rates = [0.02 + 0.000625 * i for i in range(60)]
    for i, x in enumerate(loans): s.put(7 + i, 5, x, 3)
    for j, y in enumerate(rates):
        s.put(6, 6 + j, y, 5)
        for i, x in enumerate(loans): v = model(x, y)[1]; s.put(7 + i, 6 + j, F('TABLE(B1,B2)', v, '<f t="dataTable" ref="G6:AT65" dt2D="1" dtr="1" r1="B1" r2="B2"/>') if i == j == 0 else v, 3)
    truth(b.lang, 'what-if-table', card='A12', says='column, after every change', cause='data table calculates the whole model again', column='Loan plan!G:AT', formulas=2 * n + 2, cells=2400, formulas_each_time=2400 * (2 * n + 1))

def s12_healthy(b, w, R, n=3000):
    r_ = b.sheet(w['report'], (14, 14)); s = b.sheet(w['orders'], (12, 14, 12, 10, 10, 12)); s.line(1, [w['date'], w['shop'], w['item'], w['pieces'], w['price'], w['value']], [1] * 6); rows = orders(b, w, R, n); g = {}
    for i, (d, sh, it, p, a) in enumerate(rows): s.line(i + 2, [d, w['S'] % sh, w['I'] % it, p, a], [2, 0, 0, 3, 3]); g[sh] = g.get(sh, 0) + p * a
    s.fill(6, 2, lambda r: 'D%d*E%d' % (r, r), [p * a for *_, p, a in rows], 3); O = q(w['orders'])
    r_.line(1, [w['shop'], w['value']], [1, 1])
    for sh in range(1, 13): r_.line(sh + 1, [w['S'] % sh, F('SUMIFS(%s!$F$2:$F$%d,%s!$B$2:$B$%d,$A%d)' % (O, n + 1, O, n + 1, sh + 1), g.get(sh, 0))], [0, 3])
    truth(b.lang, 'healthy', card='D', says='not this file', cause='nothing: it is not your file', column='-', formulas=n + 12, reads=2 * n + 12 * (2 * n + 1))

ALL = [('01-running-total', s01_running_total), ('02-five-lookups', s02_five_lookups), ('03-whole-columns', s03_whole_columns), ('04-always-again', s04_always_again), ('05-copied-rules', s05_copied_rules), ('06-empty-cells', s06_empty_cells),
       ('07-invisible-drawings', s07_invisible_drawings), ('08-dead-names', s08_dead_names), ('09-stored-twice', s09_stored_twice), ('10-other-files', s10_other_files), ('11-what-if-table', s11_what_if), ('12-healthy', s12_healthy)]
if __name__ == '__main__':
    folder = sys.argv[1]
    for AFTER in (False, True):
        out = os.path.join(folder, 'after') if AFTER else folder; os.makedirs(out, exist_ok=True)
        for name, make in ALL:
            for lang in ('en', 'ar'):
                if AFTER and name[:2] in ('10', '12'): continue
                b = Book(lang, AFTER); make(b, W[lang], random.Random(2026)); p = os.path.join(out, '%s.%s.xlsx' % (name, lang)); b.save(p); print('%8d bytes  %s%s' % (os.path.getsize(p), 'after/' if AFTER else '', os.path.basename(p)))
    with open(os.path.join(folder, 'truth.json'), 'w') as f: json.dump(TRUTH, f, indent=1)
