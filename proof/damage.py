"""Damaged and hostile files. The engine must always end by itself, quickly, with an answer or with a clear reason, and never crash.

    python3 -I damage.py ENGINE FOLDER [number of random damages] [seed]
"""
import io, json, os, random, resource, struct, subprocess, sys, time, zipfile, zlib
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import illnesses
from memory import megabytes
from xlsx import Book, F, Sheet, name

engine, folder = sys.argv[1], sys.argv[2]
rounds, seed = int(sys.argv[3]) if len(sys.argv) > 3 else 1000, int(sys.argv[4]) if len(sys.argv) > 4 else 1
os.makedirs(folder, exist_ok=True)
path = os.path.join(folder, 'one.xlsx')
results, worst = {}, [0, 0, '', '']


def ask(data, title, want=None, limit=5.0):
    """want: the reason that must come out, 'answer', or None = anything that is not a crash"""
    open(path, 'wb').write(data)
    t = time.time()
    try:
        p = subprocess.run([engine, path, '--json'], capture_output=True, timeout=limit)
        used, code = time.time() - t, p.returncode
        r = json.loads(p.stdout) if p.stdout else {}
    except (subprocess.TimeoutExpired, ValueError) as e:
        used, code, r = time.time() - t, 'no end' if isinstance(e, subprocess.TimeoutExpired) else 'no JSON', {}
    word = r['problem']['code'] if 'problem' in r else 'answer' if 'answer' in r else 'nothing'
    results[word] = results.get(word, 0) + 1
    if used > worst[0]:
        worst[0], worst[2] = used, title
    ok = code in (0, 2) and word != 'nothing' and (want is None or word == want)
    if not ok:
        keep = os.path.join(folder, 'bad-%s.xlsx' % ''.join(c if c.isalnum() else '-' for c in title)[:60])
        os.replace(path, keep)
        print('BAD  %-50s end %s, %s, wanted %s, %.2f s  -> %s' % (title, code, word, want, used, os.path.basename(keep)))
    return ok


def book(b):
    p = os.path.join(folder, 'good.xlsx')
    b.save(p)
    return open(p, 'rb').read()


def parts(data):
    z = zipfile.ZipFile(io.BytesIO(data))
    return {n: z.read(n) for n in z.namelist()}


def pack(ps, level=6):
    b = io.BytesIO()
    with zipfile.ZipFile(b, 'w', zipfile.ZIP_DEFLATED, compresslevel=level) as z:
        for n, d in ps.items():
            z.writestr(n, d)
    return b.getvalue()


def sheet_with(text):
    """A workbook whose only sheet is this XML"""
    ps = parts(book(Book(Sheet('A').put('A', 1, 1))))
    ps['xl/worksheets/sheet1.xml'] = text.encode() if isinstance(text, str) else text
    return pack(ps)


HEAD = '<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
good = 0
total = 0


def case(*a, **k):
    global good, total
    total += 1
    good += ask(*a, **k)


# ---- 1. known traps -----------------------------------------------------------------------------------------------------------------
case(sheet_with(HEAD + '<sheetData/></worksheet>'), 'empty sheet', 'answer')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><f>' + '(' * 5000 + '1' + ')' * 5000 + '</f><v>1</v></c></row></sheetData></worksheet>'), 'brackets 5,000 deep', 'answer')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><f>' + 'IF(1,' * 3000 + '1' + ')' * 3000 + '</f><v>1</v></c></row></sheetData></worksheet>'), 'IF 3,000 deep', 'answer')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><f>' + '-' * 20000 + '1</f><v>1</v></c></row></sheetData></worksheet>'), '20,000 minus signs', 'answer')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><f>' + '1+' * 200000 + '1</f><v>1</v></c></row></sheetData></worksheet>'), 'formula of 400,000 letters')
case(sheet_with(HEAD + '<x>' * 200000 + '</x>' * 200000 + '<sheetData/></worksheet>'), 'tags 200,000 deep')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1" ' + ' '.join('a%d="1"' % i for i in range(100000)) + '><v>1</v></c></row></sheetData></worksheet>'), 'cell with 100,000 attributes')
case(sheet_with('<!DOCTYPE x [<!ENTITY a "aaaaaaaaaa"><!ENTITY b "&a;&a;&a;&a;&a;&a;&a;&a;&a;&a;">]>' + HEAD + '<sheetData/></worksheet>'), 'nested entities', 'damaged')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><v>1</v></c></row>'), 'sheet without an end', 'damaged')
case(sheet_with(HEAD + '<sheetData><row r="0"><c r="A0"><v>1</v></c></row></sheetData></worksheet>'), 'row 0', 'damaged')
case(sheet_with(HEAD + '<sheetData><row r="1048577"><c r="A1048577"><v>1</v></c></row></sheetData></worksheet>'), 'row behind the last one', 'damaged')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="XFE1"><v>1</v></c></row></sheetData></worksheet>'), 'column behind the last one', 'damaged')
case(sheet_with(HEAD + '<sheetData><row r="5"><c r="B5"><v>1</v></c></row><row r="2"><c r="A2"><v>1</v></c><c r="A2"><v>2</v></c></row></sheetData></worksheet>'), 'rows in the wrong order', 'answer')
case(sheet_with(HEAD + '<sheetData><row><c><v>1</v></c><c><f>A1</f><v>1</v></c></row><row><c><v>1</v></c></row></sheetData></worksheet>'), 'cells without a place', 'answer')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><f t="shared" si="0"/><v>1</v></c><c r="B1"><f t="shared" si="4294967295" ref="B1:B9">A1</f></c><c r="C1"><f t="shared" si="99999999999999999999">A1</f></c></row></sheetData></worksheet>'), 'copies of a formula that is missing', 'answer')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><f t="array" ref="A1:XFD1048576">ROW(1:1048576)*COLUMN(A:XFD)</f><v>1</v></c></row></sheetData></worksheet>'), 'array formula over the whole sheet', 'answer')
case(sheet_with(HEAD + '<sheetData><row r="1"><c r="A1"><f t="dataTable" ref="A1:XFD1048576" dt2D="1" r1="A1" r2="ZZZ99"/><v>1</v></c></row></sheetData></worksheet>'), 'what-if table over the whole sheet')
case(sheet_with(HEAD + '<sheetData/>' + ''.join('<conditionalFormatting sqref="A1:XFD1048576"><cfRule type="expression" priority="%d"><formula>SUM($1:$1048576)&gt;1</formula></cfRule></conditionalFormatting>' % i for i in range(3000)) + '</worksheet>'), '3,000 rules over the whole sheet', 'answer')
case(sheet_with(HEAD + '<sheetData/><conditionalFormatting sqref="' + ' '.join('A%d' % i for i in range(1, 200000)) + '"><cfRule type="expression" priority="1"><formula>A1&gt;1</formula></cfRule></conditionalFormatting></worksheet>'), 'rule with 200,000 areas')
case(sheet_with((HEAD + '<sheetData><row r="1"><c r="A1"><v>1</v></c></row></sheetData></worksheet>').encode('utf-16')), 'sheet in UTF-16', 'damaged')
case(sheet_with(b'\xef\xbb\xbf' + (HEAD + '<sheetData><row r="1"><c r="A1"><v>1</v></c></row></sheetData></worksheet>').encode()), 'byte order mark', 'answer')
loops = name('A_', 'B_+1') + name('B_', 'A_+1') + ''.join(name('N%d_' % i, 'N%d_+N%d_' % (i + 1, i + 1)) for i in range(60)) + name('N60_', 'Sheet!$A$1')
case(book(Book(Sheet('A').put('A', 1, F('A_', 1)).put('B', 1, F('N0_', 1)), names=loops)), 'names that call each other', 'answer')
cross = Sheet('A')
for r in range(1, 3001):
    cross.put('A', r, F('SUM(A1:A3000)', 1)).put('B', r, F('SUM(A:B)', 1))
case(book(Book(cross)), 'everything hangs on everything', 'answer')

# bombs
small = book(Book(Sheet('A').put('A', 1, 1)))


def bomb(claim, real):
    """A part that unpacks to `real` bytes and says it has `claim`"""
    c = zlib.compressobj(9, zlib.DEFLATED, -15)
    block = c.compress(HEAD.encode() + b'<sheetData>') + b''.join(c.compress(b' ' * (1 << 20)) for _ in range(real >> 20)) + c.flush()
    ps = parts(small)
    out, central, at = b'', b'', 0
    for n, d in ps.items():
        packed, size, crc, how = d, len(d), zlib.crc32(d), 0
        if n.endswith('sheet1.xml'):
            packed, size, crc, how = block, claim, 0, 8
        head = struct.pack('<4s5H3I2H', b'PK\3\4', 20, 0, how, 0, 0, crc, len(packed), size, len(n), 0) + n.encode()
        central += struct.pack('<4s6H3I5H2I', b'PK\1\2', 20, 20, 0, how, 0, 0, crc, len(packed), size, len(n), 0, 0, 0, 0, 0, at) + n.encode()
        out += head + packed
        at = len(out)
    return out + central + struct.pack('<4s4H2IH', b'PK\5\6', 0, 0, len(ps), len(ps), len(central), at, 0)


case(bomb(200, 30 << 20), 'part that is much longer than it says')
case(bomb(0xFFFFFFF0, 1 << 20), 'part that says it has 4 GB')
if os.environ.get('BOMB'):
    b = bomb(200, 6 << 30)
    case(b, 'sheet of 6 GB in %.1f MB' % (len(b) / 1e6), limit=30)
    print('after the bomb: slowest %.2f s, most memory %.0f MB' % (worst[0], megabytes(resource.getrusage(resource.RUSAGE_CHILDREN))))
    b = bomb((6 << 30) & 0xFFFFFFFF, 6 << 30)
    case(b, 'sheet of 6 GB that says it is one of 2 GB', limit=30)
many = parts(small)
many.update({'x/%d.xml' % i: b'' for i in range(30000)})
case(pack(many), '30,000 parts')
twice = io.BytesIO()
with zipfile.ZipFile(twice, 'w') as z:
    for n, d in parts(small).items():
        z.writestr(n, d)
    import warnings
    warnings.simplefilter('ignore')
    z.writestr('xl/worksheets/sheet1.xml', b'<x/>')
case(twice.getvalue(), 'two parts with one name', 'damaged')
case(b'PK\5\6' + bytes(18), 'archive without parts')
case(b'PK\3\4' + bytes(100), 'only the beginning of an archive', 'cut_off')


def container(names, before, shift=9, short=0):
    """The container of old workbooks and of files with a password. The list of streams stands behind `before` other sectors,
    so that its place in the table of sectors is far back; the names are spread over as many sectors as they need."""
    size = 1 << shift
    each = size // 4
    per = size // 128
    lists = [names[i:i + per] for i in range(0, len(names), per)]
    total = before + len(lists)
    # table of sectors, and the chain that says where its pieces lie behind the first 109
    pieces = 1
    while pieces * each < total + pieces + max(0, -(-(pieces - 109) // (each - 1))):
        pieces += 1
    more = max(0, -(-(pieces - 109) // (each - 1)))
    table = [0xFFFFFFFE] * (total + pieces + more)
    for i in range(before):
        table[i] = i + 1 if i + 1 < before else 0xFFFFFFFE
    # the list goes backwards, so that nobody can read it in one piece
    order = list(range(before, total))[::-1]
    for a, b in zip(order, order[1:]):
        table[a] = b
    where = list(range(total, total + pieces))
    chain = list(range(total + pieces, total + pieces + more))
    head = b'\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1' + bytes(16) + struct.pack('<5H', 0x3E, 3 if shift == 9 else 4, 0xFFFE, shift, 6) + bytes(6) + struct.pack('<9I', 0, pieces, order[0], 0, 4096, 0xFFFFFFFE, 0, chain[0] if chain else 0xFFFFFFFE, more)
    head += b''.join(struct.pack('<I', x) for x in (where[:109] + [0xFFFFFFFF] * 109)[:109])
    out = [head.ljust(size, b'\0')] + [bytes(size)] * before
    body = {}
    for sector, some in zip(order, lists):
        d = b''
        for n in some:
            raw = n.encode('utf-16-le') + b'\0\0'
            d += raw.ljust(64, b'\0') + struct.pack('<H', len(raw)) + bytes(62)
        body[sector] = d.ljust(size, b'\0')
    out += [body[i] for i in range(before, total)]
    table += [0xFFFFFFFF] * (pieces * each - len(table))
    out += [struct.pack('<%dI' % each, *table[i * each:(i + 1) * each]) for i in range(pieces)]
    rest = where[109:]
    for i in range(more):
        some = rest[i * (each - 1):(i + 1) * (each - 1)]
        some += [0xFFFFFFFF] * (each - 1 - len(some)) + [chain[i + 1] if i + 1 < more else 0xFFFFFFFE]
        out.append(struct.pack('<%dI' % each, *some))
    data = b''.join(out)
    return data[:len(data) - short] if short else data


OTHERS = ['Root Entry'] + ['Stream %d' % i for i in range(20)]
for shift in (9, 12):
    for before in (3, 200, 20000, 80000 if shift == 9 else 120000 // 8):
        mb = before * (1 << shift) / 1e6
        case(container(OTHERS + ['EncryptedPackage'], before, shift), 'password, %.1f MB, sectors of %d bytes' % (mb, 1 << shift), 'password')
        case(container(OTHERS + ['Workbook'], before, shift), 'old workbook, %.1f MB, sectors of %d bytes' % (mb, 1 << shift), 'old_xls')
case(container(OTHERS + ['WordDocument'], 20000), 'old text document', 'other_document')
good_one = bytearray(container(OTHERS + ['Workbook'], 20000))
for i in range(300):
    d = bytearray(good_one)
    for _ in range(3):
        a = random.Random(i).choice([48, 68, 72, 76, 500, 30]) + _
        d[a:a + 4] = struct.pack('<I', random.Random(i * 7 + _).choice([0, 1, 5, 20000, 20010, 0xFFFFFFF9, 0xFFFFFFFE, 0x7FFFFFFF, 1 << 20]))
    case(bytes(d[:random.Random(i).choice([len(d), 512, 600, 5000, len(d) // 2])]), 'broken container %d' % i)
traps, traps_good = total, good

# ---- 1b. every number that a file can hold ------------------------------------------------------------------------------------------------
# Each attribute with digits, in each part, once with numbers that no healthy file has. A sum that runs over must never end the program.
if not engine.endswith('.sh') or os.environ.get('NUMBERS'):
    import re
    full = Sheet('Sales').put('A', 1, 'Amount').put('B', 1, 'Total').fill('A', 2, 9, lambda r: r).fill('B', 2, 9, F('SUM(Sales[[#Headers],[Amount]]:Sales[[#This Row],[Amount]])+SUM(Sales[#All])+SUM(Sales[#Totals])+SUM(Here)', 1)).shared('C', 2, 9, 'A2*2', 0)
    full.put('D', 2, F(None, 1, 't="dataTable" ref="D2:D9" dt2D="1" dtr="1" r1="A2" r2="A3"')).put('E', 2, F('ROW(A2:A9)', 1, 't="array" ref="E2:E9"', cm=True)).put('F', 2, 5, 1)
    illnesses.table(full, 1, 'A1:B9', ['Amount', 'Total'], True)
    full.parts['xl/tables/table1.xml'] = full.parts['xl/tables/table1.xml'].replace('totalsRowCount="1"', 'headerRowCount="1" totalsRowCount="1"')
    full.before = '<sheetPr/><dimension ref="A1:F9"/><sheetViews><sheetView tabSelected="1" workbookViewId="0"/></sheetViews><cols><col min="1" max="3" width="9"/></cols>'
    full.after = '<conditionalFormatting sqref="A1:A9"><cfRule type="expression" dxfId="0" priority="1"><formula>$A1&gt;100</formula></cfRule></conditionalFormatting><dataValidations count="1"><dataValidation sqref="A1" type="whole"/></dataValidations>' + full.after
    everything = Book(full, names=name('Here', 'Sales!$A$2:$A$9', 'localSheetId="0"'), calc='<calcPr calcId="191029" iterate="1" iterateCount="100" iterateDelta="0.001" concurrentManualCount="4" fullCalcOnLoad="1"/>', dynamic=True)
    ps = parts(book(everything))
    before = total
    for n, d in ps.items():
        for m in {m.group(1): m for m in re.finditer(rb'[ :]([A-Za-z0-9]+)="\$?[A-Z]*\$?\d+[^"]*"', d)}.values():
            for value in (b'0', b'4294967295', b'4294967296', b'18446744073709551615', b'18446744073709551619', b'99999999999999999999999', b'-1'):
                x = dict(ps)
                x[n] = d[:m.start()] + re.sub(rb'\d+', value, m.group(0)) + d[m.end():]
                case(pack(x, 1), 'attribute %s=%s in %s' % (m.group(1).decode(), value.decode(), n))
    print('%d times a number of the file replaced by an impossible one: %d right' % (total - before, good - traps_good))
    traps, traps_good = total, good

# ---- 2. random damage ---------------------------------------------------------------------------------------------------------------
q = random.Random(seed)
sources = []
for title in ('running_total_in_a_table', 'five_columns_one_search', 'names_of_all_kinds', 'other_workbook', 'spilling_formulas', 'what_if_table', 'copied_colour_rules', 'invisible_drawings', 'google_sheets', 'texts_in_the_cells'):
    sources.append(book(illnesses.ALL[title]()[0]))
NUMBERS = [b'0', b'-1', b'1048576', b'1048577', b'4294967295', b'18446744073709551616', b'1e308', b'NaN', b'']
for i in range(rounds):
    data = bytearray(q.choice(sources))
    kind = q.randrange(5)
    if kind == 0:
        for _ in range(q.choice([1, 1, 2, 8, 100])):
            data[q.randrange(len(data))] = q.randrange(256)
        title = 'bytes changed'
    elif kind == 1:
        del data[q.randrange(len(data)):]
        title = 'cut off'
    elif kind == 2:
        a = q.randrange(len(data))
        b = min(len(data), a + q.randrange(1, 2000))
        data[a:b] = data[a:b][::-1] if q.random() < 0.5 else bytes(b - a)
        title = 'piece turned round or empty'
    else:
        # inside the parts: the archive itself stays correct, so the damage reaches the reader of the cells
        ps = parts(bytes(data))
        n = q.choice([n for n in ps if ps[n]])
        d = bytearray(ps[n])
        for _ in range(q.choice([1, 2, 5])):
            a = q.randrange(len(d) + 1)
            b = min(len(d), a + q.choice([1, 3, 20, 500]))
            how = q.randrange(5)
            if how == 0:
                del d[a:b]
            elif how == 1:
                d[a:a] = d[a:b] * q.choice([1, 50])
            elif how == 2:
                d[a:b] = bytes(q.randrange(256) for _ in range(b - a))
            elif how == 3:
                import re
                found = [m.span() for m in re.finditer(rb'\d+', bytes(d[:200000]))]
                if found:
                    x, y = q.choice(found)
                    d[x:y] = q.choice(NUMBERS)
            else:
                d[a:a] = q.choice([b'<', b'>', b'&', b'&#0;', b'&#x110000;', b'"', b"'", b'</c>', b'<c r="A1">', b'<f>', b'</sheetData>', b'<!--', b'<![CDATA[', b']]>', b'<?', b'$', b'(', b'"&'])
            if not d:
                break
        ps[n] = bytes(d)
        data = pack(ps, 1)
        title = 'damage in ' + n
    case(bytes(data), '%s, round %d' % (title, i))
print('%d known traps: %d right' % (traps, traps_good))
print('%d random damages: %d right' % (total - traps, good - traps_good))
print('what came out:', dict(sorted(results.items(), key=lambda x: -x[1])))
print('slowest: %.2f s (%s); most memory of one run: %.0f MB' % (worst[0], worst[2], megabytes(resource.getrusage(resource.RUSAGE_CHILDREN))))
sys.exit(good != total)
