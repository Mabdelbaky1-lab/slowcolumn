"""Workbooks for single sentences, what they must say, and the sentences that no file can reach."""
import random
from illnesses import OLD, table
from xlsx import Book, F, Sheet, name
ALL, WANT = {}, {}

NOT_HERE = {
    **dict.fromkeys(['ans.wait', 'ans.wait.maybe', 'ans.wait.likely', 'ans.wait.mine', 'ans.each', 'ans.each.maybe', 'ans.each.likely', 'ans.calculated.mine'], 'the words for {wait} and {each}: the page and the command line choose them, words.rs'),
    **dict.fromkeys(['ans.manual', 'ans.once'], 'only when a person switches to the view "after each change"'),
    'ans.fine.partly': 'an unread formula has no time, so the answer is ans.unknown today. The row stays for an engine that knows better',
    'ans.unsure': 'not used: ans.likely with but.unknown says the same and fits to every form',
    'card.head.after': 'two versions of one file: the page',
    'card.partly': 'the card of ans.fine.partly',
    'kind.datatable': 'the card has a line of its own for such a table, card.table',
    **dict.fromkeys(['unknown.' + x for x in ('addin', 'macro', 'link', 'own', 'web', 'pivot', 'python', 'place', 'read')], 'the command line says it in its text and the page from the marks: crates/cli/tests/words.py'),
    'break.some': 'a condition without a cell: the engine names one for each of them today',
    'note.many': 'needs more than 4 million formulas: proof/large_chain.py',
}


def book(**want):
    def keep(f):
        ALL[f.__name__] = f
        WANT.update({(f.__name__, way): text for way, text in want.items()})
        return f
    return keep


def shops(change=None, key='A%d', n=3000, rows=600, formula='SUMPRODUCT((Data!$A$2:$A$%d=%s)*Data!$C$2:$C$%d)', **more):
    """A list with shops and amounts, and a report that adds up each shop the slow way. `change` puts one stone in the way"""
    d = Sheet('Data').put('A', 1, 'Shop').put('B', 1, 'Day').put('C', 1, 'Amount')
    d.fill('A', 2, n + 1, lambda r: 'Shop x%s' % chr(97 + r % 20)).fill('B', 2, n + 1, lambda r: 46000 + r % 365).fill('C', 2, n + 1, lambda r: r % 97)
    s = Sheet('Report').put('A', 1, 'Shop').put('B', 1, 'Total').fill('A', 2, rows + 1, lambda r: 'Shop x%s' % chr(97 + r % 20))
    s.fill('B', 2, rows + 1, lambda r: F(formula % (n + 1, key % r, n + 1), 1))
    if change:
        change(s, d)
    return Book(s, d, **more)


SLOW = 'ans.one ans.time.all ans.change.most.sheet'


@book(slow=SLOW)
def nothing_in_the_way():
    return shops()


@book()
def pattern_in_a_key():
    return shops(lambda s, d: s.put('A', 5, 'Shop*'))


@book()
def sign_in_a_key():
    return shops(lambda s, d: s.put('A', 5, '>Shop'))


@book()
def empty_key():
    return shops(lambda s, d: s.rows[5].pop(1))


@book()
def error_among_the_amounts():
    return shops(lambda s, d: d.put('C', 9, '#N/A'))


@book()
def one_other_formula():
    return shops(lambda s, d: s.put('B', 9, F('SUMPRODUCT((Data!$A$2:$A$3001=A9)*Data!$C$2:$C$3001)+1', 1)))


@book()
def long_key():
    return shops(lambda s, d: s.put('A', 5, 'Shop ' + 'x' * 300))


@book()
def invisible_sign_in_a_key():
    return shops(lambda s, d: s.put('A', 5, 'Shop\u200bxb'))


@book()
def number_as_text():
    return shops(lambda s, d: d.put('A', 9, '12'))


@book()
def fraction_as_key():
    return shops(lambda s, d: s.put('A', 5, 0.1))


@book()
def nought_as_key():
    return shops(lambda s, d: s.put('A', 5, 0))


@book()
def two_spellings():
    return shops(lambda s, d: (s.put('A', 5, 'أحمد'), d.put('A', 9, 'احمد')))


def running(first=2, above=None, calc='<calcPr calcId="191029"/>', n=3000, **more):
    s = Sheet('Sales').fill('A', first, n, lambda r: r).fill('B', first, n, lambda r: F('SUM($A$%d:A%d)' % (first, r), 1))
    if above is not None:
        s.put('B', first - 1, above)
    return Book(s, calc=calc, **more)


@book(heavy='ans.one ans.time.all ans.change.most')
def number_above_the_total():
    return running(above=5)


@book()
def our_own_quick_form_of_the_total():
    """Nobody may be sent away from the formula that we have proposed"""
    s = Sheet('Sales').put('B', 1, 'Total').fill('A', 2, 3000, lambda r: r)
    return Book(s.fill('B', 2, 3000, lambda r: F('SUM(OFFSET(B%d,-1,0),A%d)' % (r, r), 1)))


@book()
def rounds_what_it_shows():
    return running(above='Total', calc='<calcPr calcId="191029" fullPrecision="0"/>')


@book()
def total_inside_a_table():
    b = running(above='Total', n=2001)
    b.sheets[0].put('A', 1, 'Amount')
    table(b.sheets[0], 1, 'A1:B2001', ['Amount', 'Total'])
    return b


def search(columns, build='<fileVersion appName="xl" lastEdited="7" lowestEdited="7" rupBuild="29029"/>', many=1000):
    """Columns that search the same list with another key each"""
    s = Sheet('Orders').fill('A', 2, many + 1, lambda r: 'P-%05d x' % (r + 1500))
    for c in columns:
        s.fill(c, 2, many + 1, lambda r, c=c: F('MATCH($A%d,List!$A$2:$A$3001,0)' % r, 1))
    return Book(s, Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)), build=build)


@book(faint='ans.old.block.pair ans.old.time', some='ans.old.maybe.block.pair ans.old.time')
def an_old_file_with_two_searches():
    return search('BC', OLD)


@book(faint='ans.old.block ans.old.time', some='ans.old.maybe.block ans.old.time')
def an_old_file_with_three_searches():
    return search('BCD', OLD)


@book()
def an_old_file_with_one_search():
    return search('B', OLD)


@book(old='ans.together ans.time.spread')
def one_search_on_two_sheets():
    b = Book(*[Sheet(n).fill('B', 2, 1001, lambda r: F('MATCH(Keys!$A%d,List!$A$2:$A$3001,0)' % r, 1)) for n in ('Orders', 'Returns')], Sheet('Keys').fill('A', 2, 1001, lambda r: 'P-%05d x' % (r + 1500)),
             Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)))
    return b


def wide(columns, more='', rows=300, n=3000):
    """Neighbours with one formula: every cell adds up the whole list with two conditions"""
    s = Sheet('Report').fill('A', 2, rows + 1, lambda r: r % 90)
    for c in columns:
        s.fill(c, 2, rows + 1, lambda r, c=c: F('SUMPRODUCT((Data!$A$2:$A$%d=$A%d)*(Data!$B$2:$B$%d>%s$1))%s' % (n + 1, r, n + 1, c, more), 1)).put(c, 1, 5)
    return s, Sheet('Data').fill('A', 2, n + 1, lambda r: r % 90).fill('B', 2, n + 1, lambda r: r % 12).fill('C', 2, n + 1, lambda r: r)


@book(slow='ans.block.pair ans.time.all.block.pair ans.change.most.sheet')
def two_neighbours():
    return Book(*wide('BC'))


@book()
def two_neighbours_and_a_smaller_one():
    s, d = wide('BC')
    s.fill('H', 2, 91, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=$A%d)*Data!$C$2:$C$3001)' % r, 1))
    return Book(s, d)


@book()
def four_neighbours_and_a_smaller_one():
    s, d = wide('BCDE')
    s.fill('H', 2, 250, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=$A%d)*Data!$C$2:$C$3001)' % r, 1))
    return Book(s, d)


@book()
def two_that_always_run():
    return Book(*wide('BC', '+0*TODAY()'))


@book()
def three_that_always_run():
    return Book(*wide('BCD', '+0*TODAY()'))


@book(slow='ans.volatile.alone ans.volatile.time.alone ans.again.perhaps')
def today_and_a_cell_that_may_always_run():
    s, d = wide('B', '+0*TODAY()')
    s.fill('K', 2, 40, lambda r: F('CELL("width",A%d)' % r, 1))
    return Book(s, d)


@book(slow='ans.table ans.time.spread')
def a_table_that_waits():
    s = Sheet('Loan').put('A', 1, 100000).put('A', 2, 0.05).put('A', 3, F('SUMPRODUCT(Data!$C$2:$C$3001*1)*A1*A2', 1)).put('C', 5, F('A3', 1))
    for i in range(12):
        s.put(4 + i, 5, 90000 + i * 1000)
    for j in range(10):
        s.put('C', 6 + j, 0.03 + j / 1000)
        for i in range(12):
            s.put(4 + i, 6 + j, F(None, 1, 't="dataTable" ref="D6:O15" dt2D="1" dtr="1" r1="A1" r2="A2"') if i == j == 0 else 1)
    return Book(s, Sheet('Data').fill('C', 2, 3001, lambda r: r), calc='<calcPr calcId="191029" calcMode="autoNoTable"/>')


@book(slow='ans.big size.text', today='ans.big size.text')
def a_big_picture():
    return Book(Sheet('Plan').put('A', 1, 1), parts={'xl/media/image1.png': random.Random(1).randbytes(10_500_000)})


@book()
def the_same_picture_and_file_twice():
    p, q = random.Random(1).randbytes(20000), random.Random(2).randbytes(30000)
    return Book(Sheet('Plan').put('A', 1, 1), Sheet('Secret', 'veryHidden').put('A', 1, 2), parts={'xl/media/image1.png': p, 'xl/media/image2.png': p, 'xl/embeddings/a.bin': q, 'xl/embeddings/b.bin': q})


def links(n):
    out, refs = {}, ''
    for i in range(1, n + 1):
        out['xl/externalLinks/externalLink%d.xml' % i] = ('<externalLink xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><externalBook r:id="rId1"><sheetNames><sheetName val="Prices"/></sheetNames></externalBook></externalLink>',
                                                          'http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink')
    for i in range(1, n + 1):
        out['xl/externalLinks/_rels/externalLink%d.xml.rels' % i] = ('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLinkPath" Target="file:///\\\\server\\share\\prices%d.xlsx" TargetMode="External"/></Relationships>' % i)
        refs += '<externalReference r:id="rIdX%d"/>' % (i - 1)
    return dict(parts=out, after='<externalReferences>%s</externalReferences>' % refs)


@book(today='ans.links also.links.test')
def three_files_on_the_network():
    return Book(Sheet('Report').fill('A', 1, 200, lambda r: F('[1]Prices!$A$%d' % r, 1)), **links(3))


@book(slow=SLOW + ' but.links')
def slow_and_on_the_network():
    return shops(**links(2))


@book(today='ans.fine.rest ans.fine.but', faint='ans.fine.rest ans.fine.but')
def macros_in_a_quick_file():
    return Book(Sheet('Plan').put('A', 1, 1).put('B', 1, F('A1+1', 2)), parts={'xl/vbaProject.bin': (b'nothing in it', 'http://schemas.microsoft.com/office/2006/relationships/vbaProject')})


# Something in the file can open slowly, and the page says so further down. Then "this file is not the reason" would be false.
def quick(after='', **more):
    s = Sheet('Plan').put('A', 1, 1).put('B', 1, F('A1+1', 2))
    s.after = after
    return Book(s, **more)


@book(today='ans.fine.rest ans.fine.but', faint='ans.fine.rest ans.fine.but')
def shared_in_the_old_way():
    r = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/'
    return quick(parts={'xl/revisions/revisionHeaders.xml': ('<headers xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" guid="{0}"/>', r + 'revisionHeaders')})


@book(today='ans.fine.rest ans.fine.but')
def a_password_on_the_structure():
    b = quick()
    b.build += '<workbookProtection lockStructure="1"/>'
    return b


@book(today='ans.fine.rest ans.fine.but')
def a_pivot_table_that_fetches_when_it_opens():
    return quick(parts={'xl/pivotCache/pivotCacheDefinition1.xml': '<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" refreshOnLoad="1"/>'})


@book(today='ans.fine.rest ans.fine.but')
def thousands_of_hyperlinks():
    return quick('<hyperlinks>%s</hyperlinks>' % ('<hyperlink ref="A1" location="x"/>' * 5200))


@book(today='ans.fine.rest ans.fine.but')
def thousands_of_lists():
    return quick('<dataValidations count="1500">%s</dataValidations>' % ('<dataValidation sqref="D1" type="list"/>' * 1500))


@book(today='ans.fine.rest ans.fine.but')
def thousands_of_comments_formats_and_pages():
    b = much_beside_the_formulas()
    s = quick().sheets[0]
    s.rels, s.parts = [x for x in b.sheets[0].rels if 'comments' in x], {k: v for k, v in b.sheets[0].parts.items() if 'comments' in k}
    s.before = '<sheetViews><sheetView view="pageLayout" workbookViewId="0"/></sheetViews>'
    return Book(s, styles=b.styles)


@book(slow=SLOW + ' ans.hidden')
def the_slow_column_stands_on_a_hidden_sheet():
    b = shops()
    b.sheets[0].state = 'hidden'
    return b


@book(slow=SLOW + ' ans.hidden.very')
def the_slow_column_stands_on_a_sheet_that_only_macros_show():
    b = shops()
    b.sheets[0].state = 'veryHidden'
    return b


@book(old='ans.together ans.time.spread ans.hidden.several')
def one_search_on_two_hidden_sheets():
    b = one_search_on_two_sheets()
    for s in b.sheets[:2]:
        s.state = 'hidden'
    return b


# "After every change" is false in a file that is calculated by hand.
def by_hand(formula):
    s, d = wide('B')
    s.fill('B', 2, 301, lambda r: F(formula % r, 1))
    return Book(s, d, calc='<calcPr calcId="191029" calcMode="manual"/>')


@book()
def offset_by_hand():
    return by_hand('SUM(OFFSET(Data!$A$1,1,0,3000,1))+A%d')


@book()
def dice_by_hand():
    return by_hand('SUMPRODUCT((Data!$A$2:$A$3001>A%d)*RAND())')


@book()
def today_by_hand():
    return by_hand('A%d+TODAY()')


@book()
def a_date_in_one_cell():
    """The dear column does not hold TODAY itself, it hangs on the cell that does"""
    s, d = wide('B', '+0*$F$1')
    return Book(s.put('F', 1, F('TODAY()', 1)), d)


@book(heavy='ans.one ans.time ans.change.sheet')
def two_lists_of_two_sizes():
    """A typed number starts only a part of the work"""
    s, d = wide('B', rows=300)
    e = Sheet('More').fill('A', 2, 3001, lambda r: r % 90).fill('B', 2, 3001, lambda r: r)
    s.fill('H', 2, 120, lambda r: F('SUMPRODUCT((More!$A$2:$A$3001=$C%d)*More!$B$2:$B$3001)' % r, 1)).fill('C', 2, 120, lambda r: r % 90)
    return Book(s, d, e)


@book(heavy='ans.one ans.time ans.change')
def two_lists_on_one_sheet():
    s = Sheet('Plan').fill('A', 2, 2001, lambda r: r).fill('D', 2, 2001, lambda r: r)
    s.fill('B', 2, 2001, lambda r: F('SUM($A$2:A%d)' % r, 1)).fill('E', 2, 1001, lambda r: F('SUM($D$2:D%d)*2' % r, 1))
    return Book(s)


@book(guess='ans.look.block ans.time.spread')
def three_totals_that_may_be_slow():
    s = Sheet('Plan')
    for c in 'ABC':
        s.fill(c, 2, 7001, lambda r: r)
    for a, c in zip('ABC', 'EFG'):
        s.fill(c, 2, 7001, lambda r, a=a: F('SUM(%s$2:%s%d)' % (a, a, r), 1))
    return Book(s)


@book()
def a_name_that_hides_an_offset():
    s = Sheet('Report').fill('A', 2, 301, lambda r: r).fill('B', 2, 301, lambda r: F('Sales+A%d' % r, 1))
    return Book(s, Sheet('Data').fill('A', 1, 6001, lambda r: r), names=name('Sales', 'SUMPRODUCT(OFFSET(Data!$A$1,0,0,6000,1)*1)'))


@book()
def offset_in_every_row():
    s, d = wide('B')
    s.fill('B', 2, 301, lambda r: F('SUM(OFFSET(Data!$A$1,1,0,3000,1))+A%d' % r, 1))
    return Book(s, d)


@book()
def dice_in_every_row():
    s, d = wide('B')
    s.fill('B', 2, 301, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001>A%d)*RAND())' % r, 1))
    return Book(s, d)


@book()
def whole_columns_without_a_condition():
    s, d = wide('B')
    s.fill('B', 2, 301, lambda r: F('SUMPRODUCT(Data!$A:$A*A%d)' % r, 1))
    return Book(s, d)


@book()
def a_sorted_list_in_every_row():
    s, d = wide('B')
    s.fill('B', 2, 301, lambda r: F('SUM(_xlfn._xlws.SORT(Data!$A$2:$A$3001,1,A%d))' % r, 1))
    return Book(s, d)


@book()
def found_by_trying():
    s = Sheet('Plan').fill('A', 1, 400, lambda r: r)
    return Book(s.fill('B', 1, 300, lambda r: F('IRR(A%d:A%d)' % (r, r + 50), 1)))


@book()
def every_error_is_caught_twice():
    s = Sheet('Orders').fill('A', 2, 1001, lambda r: 'P-%05d x' % (r + 1000))
    s.fill('B', 2, 1001, lambda r: F('IF(ISERROR(VLOOKUP(A%d,List!$A$2:$B$3001,2,FALSE)),0,VLOOKUP(A%d,List!$A$2:$B$3001,2,FALSE))' % (r, r), 1))
    return Book(s, Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)).fill('B', 2, 3001, lambda r: r), build=OLD)


def caught(search, ask):
    s = Sheet('Orders').fill('A', 2, 1001, lambda r: 'P-%05d x' % (r + 1000))
    s.fill('B', 2, 1001, lambda r: F('IF(%s(%s),0,%s)' % (ask, search % r, search % r), 1))
    return Book(s, Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)).fill('B', 2, 3001, lambda r: r if r % 9 else None), build=OLD)


@book()
def an_empty_cell_may_come_out_of_index():
    """IFNA may show nothing where IF showed 0. No line of the proof workbooks asks that, so no formula is offered: NO_FORMULA in rows.py"""
    return caught('INDEX(List!$B$2:$B$3001,MATCH(A%d,List!$A$2:$A$3001,0))', 'ISNA')


# Workbooks for which nobody may get a new formula, not even one that waits for the test in Excel
def words(key):
    return lambda: shops(lambda s, d: (s.put('A', 5, key), d.put('A', 9, key)))


for i, key in enumerate(('VRAI', 'Wahr', 'ИСТИНА')):
    ALL['true_in_another_language_%d' % (i + 1)] = words(key)


@book()
def a_word_that_was_copied_from_a_pdf():
    """The letters look the same and are others"""
    return shops(lambda s, d: (s.put('A', 5, 'شركة'), d.put('A', 9, '\ufeb7\ufeae\ufedb\ufe94')))


NO_FORMULA = ['an_empty_cell_may_come_out_of_index', 'a_word_that_was_copied_from_a_pdf', 'two_spellings', 'true_in_another_language_1', 'true_in_another_language_2', 'true_in_another_language_3']


RULES = ''.join('<conditionalFormatting sqref="A%d:C%d"><cfRule type="expression" dxfId="0" priority="%d"><formula>$A%d&gt;100</formula></cfRule></conditionalFormatting>' % (i, i + 1, i, i) for i in range(1, 501))


@book()
def much_beside_the_formulas():
    """A slow column, and a bit of everything that is only good to know"""
    b = shops(names=''.join(name('Old_%d' % i, '#REF!') for i in range(1200)))
    s = b.sheets[0]
    s.after = RULES + '<dataValidations count="1500">%s</dataValidations><hyperlinks>%s</hyperlinks><drawing r:id="rIdD"/>' % ('<dataValidation sqref="D1" type="list"/>' * 1500, '<hyperlink ref="A1" location="x"/>' * 5200)
    one = '<xdr:oneCellAnchor><xdr:from/><xdr:sp><xdr:nvSpPr><xdr:cNvPr id="%d" name="x"/></xdr:nvSpPr></xdr:sp></xdr:oneCellAnchor>'
    s.parts['xl/drawings/drawing1.xml'] = '<xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing">%s</xdr:wsDr>' % ''.join(one % i for i in range(1200))
    s.rels.append('<Relationship Id="rIdD" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="../drawings/drawing1.xml"/>')
    s.parts['xl/comments1.xml'] = '<comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><commentList>%s</commentList></comments>' % ('<comment ref="A1"><text/></comment>' * 5100)
    s.rels.append('<Relationship Id="rIdC" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments" Target="../comments1.xml"/>')
    b.build += '<workbookProtection lockStructure="1"/>'
    b.styles = ('<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font/></fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs>'
                '<cellXfs count="31000">%s</cellXfs></styleSheet>' % ('<xf numFmtId="0" fontId="0" fillId="0" borderId="0"/>' * 31000))
    b.parts['xl/connections.xml'] = ('<connections xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><connection id="1" name="x" type="5" refreshOnLoad="1"/></connections>', 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/connections')
    return b


@book()
def names_that_nobody_sees():
    return shops(names=''.join(name('Old_%d' % i, '#REF!', 'hidden="1"') for i in range(1200)))


@book()
def many_kinds_of_parts():
    """Nothing but parts of the same size, so that each one gets a line"""
    r = random.Random(3)
    s = Sheet('Plan').put('A', 1, 1).put('B', 1, F('A1+1', None))
    names = ['model/item.data', 'charts/chart1.xml', 'comments9.xml', 'vbaProject.bin', 'printerSettings/printerSettings1.bin', 'revisions/revisionLog1.xml', 'pivotCache/pivotCacheRecords1.xml', 'queryTables/queryTable1.xml']
    return Book(s, parts={'xl/' + n: r.randbytes(9000) for n in names})


@book(today='ans.fine.rest ans.fine.but')
def a_connection_in_a_quick_file():
    link = ('<connections xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><connection id="1" name="x" type="5"/></connections>', 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/connections')
    return Book(Sheet('Plan').put('A', 1, 1).put('B', 1, F('A1+1', 2)), parts={'xl/connections.xml': link})


def block(formula, rows=600):
    """The same formula in three columns side by side: 600 rows are 1,800 cells, and nobody may call them 1,800 rows"""
    d = Sheet('Data')
    for c, first in ((1, 'Shop'), (2, 'Amount'), (3, 'Tax'), (4, 'Total')):
        d.put(c, 1, first).fill(c, 2, 3001, (lambda r: 'Shop %d' % r) if c == 1 else (lambda r: r * 7 % 3001))
    s = Sheet('Report').fill('A', 2, rows + 1, lambda r: 'Shop %d' % (r * 5))
    for c, key in zip('BCD', 'FGH'):
        s.fill(c, 2, rows + 1, lambda r: F(formula.replace('KEY', key + str(r)) % ((r,) if '%d' in formula else ()), 1)).fill(key, 2, rows + 1, lambda r: 'Shop %d' % (r * 5))
    return Book(s, d)


@book()
def a_block_of_sums():
    return block('SUMIFS(Data!$B$2:$B$3001,Data!$A$2:$A$3001,$A%d)')


@book()
def a_block_of_searches():
    return block('INDEX(Data!$B$2:$B$3001,MATCH(KEY,Data!$A$2:$A$3001,0))')


@book()
def a_block_of_ranks():
    return block('RANK(ROW()+$E%d,Data!$B$2:$B$3001)')
