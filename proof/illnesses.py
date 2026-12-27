"""Small workbooks with one known illness each, and the answer that must come out.

The numbers are worked out by hand from the formulas (written as a calculation, so that a reader can follow them), not copied from the engine.
Each function gives back a workbook and what is expected:
  code, main, typing, again, reads {column: (least, most)}, empties, until, patterns, findings, settings, chain, circle, not_known, beside, checks, opens, size, problem
  healthy: columns that must never be called "the reason", whatever the prices are
"""
from xlsx import Book, F, Sheet, letters, name, PKG

ROWS = 1048576
OLD = '<fileVersion appName="xl" lastEdited="5" lowestEdited="5" rupBuild="9303"/>'
ALL = {}


def ill(f):
    ALL[f.__name__] = f
    return f


def table(sheet, n, ref, columns, totals=False):
    """A table on a sheet"""
    path = 'xl/tables/table%d.xml' % n
    cols = ''.join('<tableColumn id="%d" name="%s"/>' % (i, c) for i, c in enumerate(columns, 1))
    sheet.parts[path] = '<table xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" id="%d" name="Sales" displayName="Sales" ref="%s"%s><autoFilter ref="%s"/><tableColumns count="%d">%s</tableColumns></table>' % (
        n, ref, ' totalsRowCount="1"' if totals else '', ref, len(columns), cols)
    sheet.rels.append('<Relationship Id="rIdT%d" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/table" Target="../tables/table%d.xml"/>' % (n, n))
    sheet.after += '<tableParts count="1"><tablePart r:id="rIdT%d"/></tableParts>' % n


def data(n=3000):
    """Shop, day, amount: one heading and n rows"""
    s = Sheet('Data').put('A', 1, 'Shop').put('B', 1, 'Day').put('C', 1, 'Amount')
    for r in range(2, n + 2):
        s.put('A', r, 'Shop %03d' % (r % 50)).put('B', r, 46000 + r % 365).put('C', r, r % 97)
    return s


# ---- 1. sums that grow ----------------------------------------------------------------------------------------------------------
@ill
def running_total():
    """Microsoft's own example: 2,000 rows, 2,001,000 cells read"""
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: r).fill('B', 1, 2000, lambda r: F('SUM($A$1:A%d)' % r, r * (r + 1) // 2))
    return Book(s), dict(code='one_column', main=['1!B'], reads={'1!B': (2001000, 2001000)}, patterns={'1!B': ['growing_range']}, typing='nothing', again=0, checks={'1!B': dict(K1=True, K10=True, K11=True)})


@ill
def running_total_fast():
    """The fast form on the same page: 3,999 cells read"""
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: r).put('B', 1, F('A1', 1)).fill('B', 2, 2000, lambda r: F('B%d+A%d' % (r - 1, r), r * (r + 1) // 2))
    return Book(s), dict(reads={'1!B': (3999, 3999)}, healthy=['1!B'], chain=2000)


@ill
def running_total_shared():
    """One text for all rows, as the program itself writes it"""
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: r).shared('B', 1, 2000, 'SUM($A$1:A1)', 0)
    return Book(s), dict(code='one_column', main=['1!B'], reads={'1!B': (2001000, 2001000)}, patterns={'1!B': ['growing_range']})


@ill
def running_total_in_a_table():
    s = Sheet('Sales').put('A', 1, 'Amount').put('B', 1, 'Total').fill('A', 2, 2001, lambda r: r).fill('B', 2, 2001, F('SUM(INDEX(Sales[Amount],1):Sales[[#This Row],[Amount]])', 1))
    table(s, 1, 'A1:B2001', ['Amount', 'Total'])
    return Book(s), dict(code='one_column', main=['1!B'], reads={'1!B': (2001000, 2001000)}, patterns={'1!B': ['growing_range']}, checks={'1!B': dict(K1=True, K12=False)})


@ill
def running_total_from_the_heading():
    s = Sheet('Sales').put('A', 1, 'Amount').put('B', 1, 'Total').fill('A', 2, 2001, lambda r: r).fill('B', 2, 2001, F('SUM(Sales[[#Headers],[Amount]]:Sales[[#This Row],[Amount]])', 1))
    table(s, 1, 'A1:B2001', ['Amount', 'Total'])
    # the heading is one cell more in every row
    return Book(s), dict(code='one_column', main=['1!B'], reads={'1!B': (2001000 + 2000, 2001000 + 2000)}, patterns={'1!B': ['growing_range']})


@ill
def running_total_with_index():
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: r).fill('B', 1, 2000, lambda r: F('SUM($A$1:INDEX($A:$A,ROW()))', 1))
    return Book(s), dict(code='one_column', main=['1!B'], reads={'1!B': (2001000, 2001000)}, patterns={'1!B': ['growing_range']})


@ill
def running_total_with_offset():
    """The same work, and all of it after every single change"""
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: r).fill('B', 1, 2000, lambda r: F('SUM(OFFSET($A$1,0,0,ROW(),1))', 1))
    return Book(s), dict(code='one_column', main=['1!B'], typing='one_column', again=2000, patterns={'1!B': ['growing_range']}, reads={'1!B': (2001000, 2001000)})


@ill
def running_total_of_visible_rows():
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: r).fill('B', 1, 2000, lambda r: F('SUBTOTAL(9,$A$1:A%d)' % r, 1)).fill('C', 1, 2000, lambda r: F('AGGREGATE(9,7,$A$1:A%d)' % r, 1))
    return Book(s), dict(reads={'1!B': (2001000, 2001000), '1!C': (2001000, 2001000)}, patterns={'1!B': ['growing_range'], '1!C': ['growing_range']}, ill=['1!B', '1!C'])


@ill
def growing_countif():
    """Is this the first time that the name comes? No program is known to keep an index for a list that grows"""
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: 'P-%04d x' % (r % 900)).fill('B', 1, 2000, lambda r: F('COUNTIF($A$1:A%d,A%d)' % (r, r), 1))
    return Book(s), dict(code='one_column', main=['1!B'], patterns={'1!B': ['growing_condition']}, reads={'1!B': (2001000 + 2000, 2001000 + 2000)})


@ill
def sliding_sum():
    """Twelve cells for each row: this is not a growing range"""
    s = Sheet('Sales').fill('A', 1, 3000, lambda r: r).fill('B', 12, 3000, lambda r: F('SUM(A%d:A%d)' % (r - 11, r), 1))
    return Book(s), dict(reads={'1!B': (2989 * 12, 2989 * 12)}, healthy=['1!B'], patterns={'1!B': []})


# ---- 2. searches and conditions -------------------------------------------------------------------------------------------------
@ill
def search_in_an_old_program():
    """Keys at the places 3, 6, 9 ...: 3 + 6 + ... + 3,000 cells until found"""
    s = Sheet('Orders').put('A', 1, 'Key').put('B', 1, 'Price').fill('A', 2, 1001, lambda r: 'P-%05d x' % (3 * (r - 1))).fill('B', 2, 1001, lambda r: F('VLOOKUP(A%d,List!$A$2:$B$3001,2,FALSE)' % r, 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)).fill('B', 2, 3001, lambda r: r)
    until = 3 * 1000 * 1001 // 2
    return Book(s, t, build=OLD), dict(code='one_column', main=['1!B'], until={'1!B': until}, reads={'1!B': (until + 1000, until + 2000)}, patterns={'1!B': ['exact_search']}, checks={'1!B': dict(K8=True)})


@ill
def search_in_a_new_program():
    """With the index the same column can be quick or slow: the file does not say it"""
    b, e = search_in_an_old_program()
    b.build = '<fileVersion appName="xl" lastEdited="7" lowestEdited="7" rupBuild="29029"/>'
    return b, dict(healthy=['1!B'])


@ill
def nearest_search():
    """A sorted list is halved: at most 12 steps for 3,000 rows"""
    s = Sheet('Orders').fill('A', 2, 1001, lambda r: r).fill('B', 2, 1001, lambda r: F('VLOOKUP(A%d,List!$A$2:$B$3001,2,TRUE)' % r, 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: r - 1).fill('B', 2, 3001, lambda r: r)
    return Book(s, t, build=OLD), dict(healthy=['1!B'], patterns={'1!B': []})


@ill
def two_nearest_searches():
    """The quick form for sorted lists"""
    s = Sheet('Orders').fill('A', 2, 1001, lambda r: r).fill('B', 2, 1001, lambda r: F('IF(LOOKUP(A%d,List!$A$2:$A$3001)=A%d,VLOOKUP(A%d,List!$A$2:$B$3001,2,TRUE),NA())' % (r, r, r), 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: r - 1).fill('B', 2, 3001, lambda r: r)
    return Book(s, t, build=OLD), dict(healthy=['1!B'])


@ill
def every_search_twice():
    s = Sheet('Orders').fill('A', 2, 1001, lambda r: 'P-%05d x' % (r + 1000)).fill('B', 2, 1001, lambda r: F('IF(ISNA(VLOOKUP(A%d,List!$A$2:$B$3001,2,FALSE)),0,VLOOKUP(A%d,List!$A$2:$B$3001,2,FALSE))' % (r, r), 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)).fill('B', 2, 3001, lambda r: r)
    return Book(s, t, build=OLD), dict(code='one_column', main=['1!B'], patterns={'1!B': ['exact_search', 'same_work_twice']})


@ill
def five_columns_one_search():
    s = Sheet('Orders').fill('A', 2, 601, lambda r: 'P-%05d x' % (r + 1000))
    for i, c in enumerate('CDEFG'):
        s.fill(c, 2, 601, lambda r, i=i: F('INDEX(List!$%s$2:$%s$3001,MATCH($A%d,List!$A$2:$A$3001,0))' % ('BCDEF'[i], 'BCDEF'[i], r), 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1))
    for c in 'BCDEF':
        t.fill(c, 2, 3001, lambda r: r)
    # row r looks for the number r + 1000, which stands at the place r + 1000
    return Book(s, t, build=OLD), dict(code='columns_together', main=['1!' + c for c in 'CDEFG'], together=5, until={'1!C': sum(r + 1000 for r in range(2, 602))}, patterns={'1!C': ['exact_search', 'same_search_in_columns']})


@ill
def whole_column_in_sumifs():
    """Whole columns do no harm here: the program stops at the last used row"""
    s = Sheet('Report').fill('A', 2, 501, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 501, lambda r: F('SUMIFS(Data!$C:$C,Data!$A:$A,A%d)' % r, 1))
    return Book(s, data(), build=OLD), dict(code='one_column', main=['1!B'], reads={'1!B': (None, 500 * (2 * 3001 + 1))}, empties={'1!B': 0}, patterns={'1!B': ['many_conditions']}, no_pattern=['whole_column_in_array'])


@ill
def whole_column_in_sumproduct():
    """Here they do: all 1,048,576 rows of both columns are calculated in each formula"""
    s = Sheet('Report').fill('A', 2, 101, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 101, lambda r: F('SUMPRODUCT((Data!$A:$A=A%d)*(Data!$B:$B>46100),Data!$C:$C)' % r, 1))
    return Book(s, data()), dict(code='one_column', main=['1!B'], reads={'1!B': (100 * (3 * 3001 + 1),) * 2}, empties={'1!B': 100 * 3 * (ROWS - 3001)}, patterns={'1!B': ['whole_column_in_array']}, checks={'1!B': dict(K2=True, K3=True, K6=True)})


@ill
def whole_column_in_an_array_formula():
    s = Sheet('Report').fill('A', 2, 51, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 51, lambda r: F('SUM(IF(Data!$A:$A=A%d,Data!$C:$C))' % r, 1, 't="array" ref="B%d"' % r))
    return Book(s, data()), dict(code='one_column', main=['1!B'], patterns={'1!B': ['whole_column_in_array']}, empties={'1!B': 50 * 2 * (ROWS - 3001)})


@ill
def ranking():
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: (r * 7919) % 2003).fill('B', 1, 2000, lambda r: F('RANK(A%d,$A$1:$A$2000)' % r, 1)).fill('C', 1, 2000, lambda r: F('A%d*2' % r, 1))
    return Book(s), dict(code='one_column', main=['1!B'], reads={'1!B': (2000 * 2001,) * 2, '1!C': (2000, 2000)}, healthy=['1!C'])


@ill
def count_unique():
    """Microsoft's slow example: each value is counted once for every row, inside one formula"""
    s = Sheet('Sales').fill('A', 1, 1000, lambda r: r % 300).put('C', 1, F('SUM(1/COUNTIF(A1:A1000,A1:A1000))', 300, 't="array" ref="C1"'))
    return Book(s), dict(code='one_column', main=['1!C'])


# ---- 3. again after every change ------------------------------------------------------------------------------------------------
@ill
def today_in_every_row():
    s = Sheet('Report').fill('A', 2, 201, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 201, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=A%d)*(Data!$B$2:$B$3001<TODAY()-30)*Data!$C$2:$C$3001)' % r, 1))
    return Book(s, data()), dict(code='one_column', main=['1!B'], typing='one_column', again=200, reads={'1!B': (200 * 9001,) * 2})


@ill
def everything_hangs_on_today():
    """One cell with TODAY, and 200 dear formulas that use it"""
    s = Sheet('Report').put('E', 1, F('TODAY()', 46381)).fill('A', 2, 201, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 201, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=A%d)*(Data!$B$2:$B$3001<$E$1)*Data!$C$2:$C$3001)' % r, 1))
    return Book(s, data()), dict(code='one_column', main=['1!B'], typing='one_column', again=201, reads={'1!B': (200 * 9002,) * 2})


@ill
def today_that_does_no_harm():
    """The same dear column, but nothing hangs on the date"""
    s = Sheet('Report').put('E', 1, F('TODAY()', 46381)).fill('A', 2, 201, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 201, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=A%d)*Data!$C$2:$C$3001)' % r, 1))
    return Book(s, data()), dict(code='one_column', main=['1!B'], typing='not_the_formulas', again=1, healthy=['1!E'])


@ill
def offset_in_a_name():
    s = Sheet('Report').fill('B', 2, 501, F('SUM(Moving)', 1))
    return Book(s, data(), names=name('Moving', 'OFFSET(Data!$C$2,0,0,COUNTA(Data!$A:$A)-1,1)')), dict(code='one_column', main=['1!B'], typing='one_column', again=500)


@ill
def sheet_names_in_a_text():
    s = Sheet('Report').fill('A', 2, 101, 'Data').fill('B', 2, 101, lambda r: F('SUMPRODUCT(INDIRECT("\'"&A%d&"\'!C2:C3001")*1)' % r, 1))
    return Book(s, data()), dict(typing='any', again=100, not_known=['cells_known_only_when_calculating'])


@ill
def far_away_from_typing():
    """Typing into column A calculates one formula again, typing into the list all of them"""
    s = Sheet('Report').fill('A', 2, 101, lambda r: 'Shop %03d' % (r % 50)).fill('B', 2, 101, lambda r: F('SUMPRODUCT((Data!$A$2:$A$3001=A%d)*Data!$C$2:$C$3001)' % r, 1))
    return Book(s, data()), dict(main=['1!B'], typing_into={'1!A': 1, '2!A': 100, '2!C': 100})


# ---- 4. shapes of formulas ------------------------------------------------------------------------------------------------------
@ill
def tables_and_structured_references():
    s = data(1000)
    s.name = 'Sales'
    s.put('D', 1, 'Share').put('C', 1002, F('SUBTOTAL(109,Sales[Amount])', 1)).fill('D', 2, 1001, F('Sales[[#This Row],[Amount]]/SUMIFS(Sales[Amount],Sales[Shop],Sales[[#This Row],[Shop]])', 1))
    s.put('F', 1, F('SUM(Sales[#All])', 1)).put('G', 1, F('COUNTA(Sales[[#Headers],[Shop]:[Amount]])', 3)).put('H', 1, F('Sales[[#Totals],[Amount]]', 1))
    table(s, 1, 'A1:D1002', ['Shop', 'Day', 'Amount', 'Share'], True)
    # F: four headings, 1,000 rows of four columns, one total; the three empty cells beside the total are "at most". H: one cell
    return Book(s, build=OLD), dict(main=['1!D'], reads={'1!D': (None, 1000 * (2 * 1000 + 2)), '1!F': (4 + 4000 + 1, 4 * 1002), '1!G': (3, 3), '1!H': (1, 1), '1!C': (1000, 1000)})


@ill
def names_of_all_kinds():
    s = Sheet('Report').put('A', 1, F('SUM(Amounts)', 1)).put('B', 1, F('SUM(Twice)', 1)).put('C', 1, F('SUM(Here)', 1)).put('D', 1, F('Rate*2', 1)).put('E', 1, F('SUM(Data!Here)', 1)).fill('F', 2, 11, lambda r: r)
    names = (name('Amounts', 'Data!$C$2:$C$3001') + name('Twice', 'Amounts') + name('Rate', '0.15') + name('Here', 'Report!$F$2:$F$11', 'localSheetId="0"') + name('Here', 'Data!$B$2:$B$101', 'localSheetId="1"'))
    return Book(s, data(), names=names), dict(reads={'1!A': (3000, 3000), '1!B': (3000, 3000), '1!C': (10, 10), '1!D': (0, 0), '1!E': (100, 100)}, healthy=['1!A', '1!B'])


@ill
def through_many_sheets():
    months = [Sheet(m).fill('B', 2, 101, lambda r: r) for m in ('Jan', 'Feb', 'Mar')]
    s = Sheet('Year').put('A', 1, F('SUM(Jan:Mar!B2:B101)', 1)).put('B', 1, F('SUM(Jan:Mar!B:B)', 1)).put('C', 1, F("SUM('Jan:Feb'!$B$2:$B$51)", 1))
    return Book(*months, s), dict(reads={'4!A': (300, 300), '4!B': (300, 3 * 101), '4!C': (100, 100)}, healthy=['4!A', '4!B', '4!C'])


@ill
def other_workbook():
    s = Sheet('Report').fill('A', 1, 200, lambda r: F("[1]Prices!$A$%d" % r, 1))
    link = '<externalLink xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><externalBook r:id="rId1"><sheetNames><sheetName val="Prices"/></sheetNames></externalBook></externalLink>'
    parts = {'xl/externalLinks/externalLink1.xml': (link, 'http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink'),
             'xl/externalLinks/_rels/externalLink1.xml.rels': '<Relationships xmlns="%s"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLinkPath" Target="file:///\\\\server\\share\\prices.xlsx" TargetMode="External"/></Relationships>' % PKG}
    return Book(s, parts=parts, after='<externalReferences><externalReference r:id="rIdX0"/></externalReferences>'), dict(findings={'other_workbooks': 1, 'other_workbooks_far_away': 1}, not_known=['other_workbooks'], patterns={'1!A': ['other_workbook']}, healthy=['1!A'])


@ill
def spilling_formulas():
    """One cell each: the values around them are only results"""
    s = Sheet('Report').put('A', 1, F('_xlfn.UNIQUE(Data!$A$2:$A$3001)', 'Shop 001', 't="array" ref="A1:A50"', cm=True))
    for r in range(2, 51):
        s.put('A', r, 'Shop %03d' % r)
    s.put('C', 1, F('SUM(_xlfn.ANCHORARRAY(A1))', 0)).put('D', 1, F('_xlfn._xlws.SORT(_xlfn._xlws.FILTER(Data!$C$2:$C$3001,Data!$C$2:$C$3001>50))', 51, 't="array" ref="D1:D1400"', cm=True))
    return Book(s, data(), dynamic=True), dict(reads={'1!A': (3000, 3000), '1!D': (6000, 6000)}, healthy=['1!C'])


@ill
def new_functions():
    s = Sheet('Report').fill('A', 1, 50, lambda r: 'Shop %03d' % (r % 50))
    s.fill('B', 1, 50, lambda r: F('_xlfn.LET(_xlpm.x,Data!$C$2:$C$3001,SUM(_xlpm.x)/COUNT(_xlpm.x))', 1))
    s.fill('C', 1, 50, lambda r: F('SUM(_xlfn.BYROW(Data!$B$2:$C$3001,_xlfn.LAMBDA(_xlpm.r,SUM(_xlpm.r))))', 1, 't="array" ref="C%d"' % r, cm=True))
    # LET: the name stands for the area, and both functions read it
    return Book(s, data(), dynamic=True), dict(reads={'1!B': (50 * 6000, 50 * 6000), '1!C': (50 * 6000, None)}, readable=True)


@ill
def xlookup_in_three_ways():
    s = Sheet('Orders').fill('A', 2, 601, lambda r: 'P-%05d x' % (r + 1000))
    s.fill('B', 2, 601, lambda r: F('_xlfn.XLOOKUP(A%d,List!$A$2:$A$3001,List!$B$2:$B$3001)' % r, 1))
    s.fill('C', 2, 601, lambda r: F('_xlfn.XLOOKUP(A%d,List!$A$2:$A$3001,List!$B$2:$B$3001,0,0,2)' % r, 1))
    s.fill('D', 2, 601, lambda r: F('_xlfn.XLOOKUP(A%d,List!$A$2:$A$3001,List!$B$2:$B$3001,0,0,-1)' % r, 1))
    t = Sheet('List').fill('A', 2, 3001, lambda r: 'P-%05d x' % (r - 1)).fill('B', 2, 3001, lambda r: r)
    return Book(s, t, build=OLD), dict(until={'1!B': sum(r + 1000 for r in range(2, 602))}, patterns={'1!B': ['exact_search'], '1!C': [], '1!D': ['exact_search']}, healthy=['1!C'])


@ill
def different_formulas_in_one_column():
    """Every second row is another formula: two groups, one column"""
    s = Sheet('Sales').fill('A', 1, 1000, lambda r: r).fill('B', 1, 1000, lambda r: F('SUM($A$1:A%d)' % r, 1) if r % 2 else F('A%d*2' % r, 1))
    return Book(s), dict(code='one_column', main=['1!B'], reads={'1!B': (500 * 500 + 500,) * 2}, different={'1!B': 2}, checks={'1!B': dict(K10=False)})


# ---- 5. order, cores, settings --------------------------------------------------------------------------------------------------
@ill
def long_chain():
    s = Sheet('Plan').put('A', 1, 100).fill('A', 2, 5001, lambda r: F('A%d*1.01' % (r - 1), 1))
    return Book(s), dict(chain=5000, healthy=['1!A'], findings={'long_chain': 5000}, typing_into={'1!A': 5000})


@ill
def many_cheap_formulas():
    s = Sheet('Plan')
    for c in range(1, 21):
        s.fill(c, 1, 500, lambda r, c=c: F('%s%d+1' % (letters(c + 20), r), 1))
        s.fill(c + 20, 1, 500, lambda r: r)
    return Book(s), dict(formulas=10000, healthy=['1!A'], chain=1)


@ill
def fifty_equal_columns():
    """No single column is the reason: the work is spread, and the list of suspects must not be empty words"""
    s = Sheet('Plan')
    for c in range(1, 51):
        s.fill(c, 1, 60, lambda r: r % 13).fill(c, 61, 120, lambda r, c=c: F('COUNTIF($%s$1:$%s$60,">"&%s%d)' % (letters(c), letters(c), letters(c), r - 60), 1))
    return Book(s), dict(code='spread', main=[], reads={'1!A': (None, 60 * 61), '1!AX': (None, 60 * 61)})


@ill
def circle():
    s = Sheet('Plan').put('A', 1, F('B1+1', 0, 'ca="1"')).put('B', 1, F('A1+1', 0, 'ca="1"')).put('C', 1, F('A1*2', 0))
    return Book(s, calc='<calcPr calcId="191029" iterate="1" iterateCount="500"/>'), dict(circle=1, findings={'circles_are_allowed': None, 'circles': 1}, settings=dict(circles_allowed=500))


@ill
def calculation_by_hand():
    s = Sheet('Plan').put('A', 1, 1).put('B', 1, F('A1+1', 2))
    return Book(s, calc='<calcPr calcId="191029" calcMode="manual"/>'), dict(settings=dict(calculation='manual'), findings={'calculation_is_manual': None})


@ill
def everything_when_it_opens():
    s = Sheet('Plan').put('A', 1, 1).put('B', 1, F('A1+1', 2))
    return Book(s, calc='<calcPr calcId="191029" fullCalcOnLoad="1"/>'), dict(opens='everything')


@ill
def everything_at_every_change():
    s = Sheet('Sales').fill('A', 1, 2000, lambda r: r).fill('B', 1, 2000, lambda r: F('SUM($A$1:A%d)' % r, 1))
    return Book(s, calc='<calcPr calcId="191029" forceFullCalc="1"/>'), dict(code='one_column', main=['1!B'], typing='one_column', again=2000, findings={'calculates_everything_at_every_change': None})


@ill
def one_core_only():
    s = Sheet('Plan').put('A', 1, 1).put('B', 1, F('A1+1', 2))
    return Book(s, calc='<calcPr calcId="191029" concurrentCalc="0"/>'), dict(settings=dict(one_core_only=True), findings={'one_core_only': None})


@ill
def what_if_table():
    """10 x 12 cells, and each one calculates the formula behind it again"""
    s = Sheet('Loan').put('A', 1, 100000).put('A', 2, 0.05).put('A', 3, F('SUMPRODUCT(Data!$C$2:$C$3001*1)*A1*A2', 1)).put('C', 5, F('A3', 1))
    for i in range(12):
        s.put(4 + i, 5, 90000 + i * 1000)
    for j in range(10):
        s.put('C', 6 + j, 0.03 + j / 1000)
        for i in range(12):
            s.put(4 + i, 6 + j, F(None, 1, 't="dataTable" ref="D6:O15" dt2D="1" dtr="1" r1="A1" r2="A2"') if i == j == 0 else 1)
    return Book(s, data()), dict(code='what_if_table', beside=['what_if_table'], each_time=120)


# ---- 6. what makes the file big or the screen slow -------------------------------------------------------------------------------
@ill
def empty_cells_with_a_format():
    s = Sheet('Old').fill('A', 1, 50, lambda r: r)
    for r in range(51, 2051):
        for c in range(1, 11):
            s.put(c, r, None, 1)
    return Book(s), dict(findings={'empty_cells_at_the_end': 20000}, code='no_formulas')


@ill
def one_coloured_cell_far_below():
    """One cell with a colour in the last row makes the used range huge, although the file stays small"""
    s = Sheet('Old').fill('A', 1, 50, lambda r: r).put('C', ROWS, None, 1).put('E', 1, F('COUNTA(A1:A50)', 50))
    return Book(s), dict(findings={'used_range_too_large': ROWS - 50}, healthy=['1!E'])


@ill
def copied_colour_rules():
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r)
    s.after = ''.join('<conditionalFormatting sqref="A%d:C%d"><cfRule type="expression" dxfId="0" priority="%d"><formula>$A%d&gt;100</formula></cfRule></conditionalFormatting>' % (i, i + 1, i, i) for i in range(1, 2001))
    return Book(s), dict(findings={'copied_colour_rules': 2000}, code='no_formulas', typing='perhaps_the_colour_rules')


@ill
def many_styles():
    xf = ''.join('<xf numFmtId="0" fontId="%d" fillId="0" borderId="0"/>' % (i % 50) for i in range(20000))
    names = ''.join('<cellStyle name="Copy %d" xfId="0"/>' % i for i in range(5000))
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r)
    st = ('<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="50">%s</fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs>'
          '<cellXfs count="20000">%s</cellXfs><cellStyles count="5000">%s</cellStyles></styleSheet>') % ('<font/>' * 50, xf, names)
    return Book(s, styles=st), dict(findings={'many_styles': None})


@ill
def dead_names():
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r).put('B', 1, F('SUM(Good)', 1))
    n = name('Good', 'Plan!$A$1:$A$50') + ''.join(name('Old_%d' % i, '#REF!', 'hidden="1"' if i % 2 else '') for i in range(1500))
    return Book(s, names=n), dict(findings={'dead_names': 1500}, reads={'1!B': (50, 50)})


@ill
def big_picture():
    import random
    r = random.Random(7)
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r)
    return Book(s, parts={'xl/media/image1.png': bytes(r.getrandbits(8) for _ in range(400000))}), dict(size='pictures', code='no_formulas')


@ill
def pivot_data_twice():
    records = '<pivotCacheRecords xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="3000">%s</pivotCacheRecords>' % ''.join('<r><s v="Shop %d"/><n v="%d"/></r>' % (i * 7919 % 977, i * 104729 % 9973) for i in range(3000))
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r)
    return Book(s, parts={'xl/pivotCache/pivotCacheRecords1.xml': records, 'xl/pivotCache/pivotCacheRecords2.xml': records}), dict(findings={'same_pivot_data_twice': None}, size='pivot_data')


@ill
def invisible_drawings():
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r)
    one = '<xdr:oneCellAnchor><xdr:from/><xdr:sp><xdr:nvSpPr><xdr:cNvPr id="%d" name="x"%s/></xdr:nvSpPr></xdr:sp></xdr:oneCellAnchor>'
    s.parts['xl/drawings/drawing1.xml'] = '<xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing">%s</xdr:wsDr>' % ''.join(one % (i, ' hidden="1"' if i % 3 else '') for i in range(1200))
    s.rels.append('<Relationship Id="rIdD" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="../drawings/drawing1.xml"/>')
    s.after = '<drawing r:id="rIdD"/>'
    return Book(s), dict(findings={'many_drawings': 1200})


@ill
def page_view_and_shared_workbook():
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r)
    s.before = '<sheetViews><sheetView view="pageBreakPreview" workbookViewId="0"/></sheetViews>'
    return Book(s, parts={'xl/revisions/revisionHeaders.xml': '<headers/>'}), dict(findings={'page_view': None, 'shared_workbook': None})


# ---- 7. what nobody can know from the file --------------------------------------------------------------------------------------
@ill
def own_functions():
    """A macro can need a microsecond or a minute: say so and blame nobody"""
    s = Sheet('Plan').fill('A', 1, 500, lambda r: r).fill('B', 1, 500, lambda r: F('MYPRICE(A%d,3)' % r, 1)).fill('C', 1, 500, lambda r: F('A%d*2' % r, 1))
    return Book(s), dict(healthy=['1!B', '1!C'], not_known=['unknown_functions'], patterns={'1!B': ['unknown_function']}, unknown=['1!B'])


@ill
def python_and_the_web():
    s = Sheet('Plan').fill('A', 1, 50, lambda r: r).put('B', 1, F('_xlfn._xlws.PY(0,1,A1:A50)', 1, 't="array" ref="B1"', cm=True)).put('C', 1, F('_xlfn.WEBSERVICE("https://example.org/")', 'x')).put('D', 1, F('RTD("x.y",,"a")', 1))
    return Book(s, dynamic=True), dict(not_known=['functions_that_ask_outside'], healthy=['1!B', '1!C', '1!D'], unknown=['1!B', '1!C', '1!D'])


@ill
def healthy():
    s = Sheet('Plan')
    for r in range(1, 301):
        s.put('A', r, r).put('B', r, 2).put('C', r, F('A%d*B%d' % (r, r), 1))
    s.put('C', 301, F('SUM(C1:C300)', 1))
    return Book(s), dict(real_code='not_the_formulas', reads={'1!C': (300 * 2 + 300,) * 2}, healthy=['1!C'], no_findings=True, typing='nothing')


# ---- 8. writers -----------------------------------------------------------------------------------------------------------------
@ill
def strict_format():
    b, e = running_total()
    b.strict = True
    return b, dict(e, strict=True)


@ill
def google_sheets():
    """Its own functions come as a call that only holds the last value"""
    s = Sheet('Report').put('A', 1, F('IFERROR(__xludf.DUMMYFUNCTION("QUERY(Data!A1:C3001,""select A"")"),"Shop")', 'Shop')).put('B', 1, F('SUM(Data!C1:C1000)', 1))
    b = Book(s, data(), build='', calc='', app='', styles=None)
    b.parts['docProps/app.xml'] = ''
    b.parts.clear()
    return b, dict(reads={'1!B': (1000, 1000)}, healthy=['1!A', '1!B'], real_code='not_the_formulas')


@ill
def libreoffice():
    s = Sheet('Report').fill('A', 1, 2000, lambda r: r).fill('B', 1, 2000, lambda r: F('SUM($A$1:A%d)' % r, 1, 'aca="false"'))
    return Book(s, build='<fileVersion appName="Calc"/>', calc='<calcPr iterateCount="100" refMode="A1" iterate="false" iterateDelta="0.001"/>', app='LibreOffice/26.2.1.2$MacOSX_AARCH64 LibreOffice_project/0'), dict(code='one_column', main=['1!B'], reads={'1!B': (2001000, 2001000)}, writer='libreoffice')


@ill
def texts_in_the_cells():
    """Some writers put the text into the cell itself"""
    b, e = search_in_an_old_program()
    b.inline = True
    return b, e


# ---- 9. files that cannot be read -----------------------------------------------------------------------------------------------
def raw(data, problem):
    return data, dict(problem=problem)


def container(*names):
    """The old kind of file: a header, one block that says how the blocks hang together, one with the names of the parts"""
    from struct import pack
    head = b'\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1' + bytes(16) + pack('<HHHHH6xIIIIIIIII', 0x3E, 3, 0xFFFE, 9, 6, 0, 1, 1, 0, 4096, 0xFFFFFFFE, 0, 0xFFFFFFFE, 0) + pack('<109I', 0, *[0xFFFFFFFF] * 108)
    chain = pack('<128I', 0xFFFFFFFD, 0xFFFFFFFE, *[0xFFFFFFFF] * 126)
    entry = lambda n, kind: n.encode('utf-16-le').ljust(64, b'\0') + pack('<HBBIII', 2 * len(n) + 2, kind, 1, 0xFFFFFFFF, 0xFFFFFFFF, 1 if kind == 5 else 0xFFFFFFFF) + bytes(36) + pack('<IQ', 0xFFFFFFFE, 0)
    return head + chain + b''.join([entry('Root Entry', 5)] + [entry(n, 2) for n in names]).ljust(512, b'\0') + bytes(4096)


@ill
def with_a_password():
    return raw(container('EncryptionInfo', 'EncryptedPackage'), 'password')


@ill
def old_xls():
    return raw(container('Workbook'), 'old_xls')


@ill
def old_container_that_is_broken():
    return raw(b'\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1' + bytes(4000), 'damaged')


@ill
def binary_workbook():
    import io, zipfile
    b = io.BytesIO()
    with zipfile.ZipFile(b, 'w') as z:
        z.writestr('[Content_Types].xml', '<Types/>')
        z.writestr('xl/workbook.bin', b'\x83\x01\x00')
        z.writestr('xl/worksheets/sheet1.bin', b'\x81\x01\x00')
    return raw(b.getvalue(), 'binary_workbook')


@ill
def another_document():
    import io, zipfile
    b = io.BytesIO()
    with zipfile.ZipFile(b, 'w') as z:
        z.writestr('mimetype', 'application/vnd.oasis.opendocument.spreadsheet')
        z.writestr('content.xml', '<x/>')
    return raw(b.getvalue(), 'other_document')


@ill
def plain_text():
    return raw(b'Shop;Amount\r\nA;1\r\n' * 50, 'not_a_workbook')


@ill
def nothing_at_all():
    return raw(b'', 'cut_off')
