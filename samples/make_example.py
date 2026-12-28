#!/usr/bin/env python3
"""The one example that stands inside the page, on the first page of GitHub, in the film and in the link picture: a report with three slow columns of different
size, so that everybody sees at once what "the wider, the longer" means. All shops, items and numbers are invented.
Small on purpose (it is part of the page): the work comes from whole columns inside SUMPRODUCT, not from many rows.
   use: make_example.py FOLDER   writes example.en.xlsx, example.ar.xlsx and after/ with the better formulas; check_example.py says whether it still fits"""
import os, random, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import make_samples as m
from make_samples import F, col, day, q

W = {'en': dict(report='Report', orders='Orders', items='Items', shop='Shop', sales='Paid this quarter', count='Orders', part='Share', rank='Rank', date='Date', item='Item', pieces='Pieces', amount='Amount', quarter='Quarter', state='State', paid='paid', open='open', S='Shop %03d', I='Item %03d'),
     'ar': dict(report='التقرير', orders='الطلبات', items='الأصناف', shop='الفرع', sales='المدفوع في الربع', count='عدد الطلبات', part='النسبة', rank='الترتيب', date='التاريخ', item='الصنف', pieces='القطع', amount='المبلغ', quarter='الربع', state='الحالة', paid='مدفوع', open='مفتوح', S='فرع %03d', I='صنف %03d')}
SHOPS, ITEMS, ROWS = 640, 210, 2400


def example(lang, after):
    w, R, b = W[lang], random.Random(27), m.Book(lang, after)
    s, t, o = b.sheet(w['report'], (12, 18, 12, 10, 10, 3, 9, 12)), b.sheet(w['items'], (12, 12)), b.sheet(w['orders'], (12, 12, 12, 9, 12, 9, 9))
    O = q(w['orders'])
    o.line(1, [w['date'], w['shop'], w['item'], w['pieces'], w['amount'], w['quarter'], w['state']], [1] * 7)
    sales, count, pieces = {}, {}, {}
    for i in range(ROWS):
        d, sh, it, p = day(2026, 1, 1) + i * 340 // ROWS, R.randrange(1, SHOPS + 1), R.randrange(1, ITEMS + 1), R.randrange(1, 20)
        a = p * (10 + it % 7 * 5)
        Q, paid = 1 + i * 340 // ROWS * 4 // 366, R.random() < .9
        o.line(i + 2, [d, w['S'] % sh, w['I'] % it, p, a, Q, w['paid'] if paid else w['open']], [2, 0, 0, 3, 3])
        count[sh] = count.get(sh, 0) + 1
        pieces[it] = pieces.get(it, 0) + p
        if Q == 3 and paid:
            sales[sh] = sales.get(sh, 0) + a
    s.line(1, [w['shop'], w['sales'], w['count'], w['part'], w['rank'], None, w['quarter'], 3], [1] * 7)
    s.line(2, [w['state'], w['paid']], [1], first=7)
    A = lambda c: '%s!$%s:$%s' % (O, c, c)
    LONG = '%s!$B$2:$B$400000' % O          # somebody typed a large number to be safe. It also keeps the first column far enough ahead for the word "sure"
    if after:
        f = [lambda r: 'SUMIFS(%s,%s,$A%d,%s,$H$1,%s,$H$2)' % (A('E'), A('B'), r, A('F'), A('G')), lambda r: 'COUNTIFS(%s,$A%d)' % (LONG, r)]
    else:
        f = [lambda r: 'SUMPRODUCT((%s=$A%d)*(%s=$H$1)*(%s=$H$2),%s)' % (A('B'), r, A('F'), A('G'), A('E')), lambda r: 'SUMPRODUCT((%s=$A%d)*1)' % (LONG, r)]
    all_, n = sum(sales.values()), SHOPS
    order = sorted(sales.values(), reverse=True)
    for k in range(1, n + 1):
        s.put(1, k + 1, w['S'] % k)
    v = [sales.get(k, 0) for k in range(1, n + 1)]
    s.fill(2, 2, f[0], v, 3)
    s.fill(3, 2, f[1], [count.get(k, 0) for k in range(1, n + 1)], 3)
    s.fill(4, 2, lambda r: 'B%d/SUM($B$2:$B$%d)' % (r, n + 1), [x / all_ for x in v], 5)
    s.fill(5, 2, lambda r: 'RANK(B%d,$B$2:$B$%d)' % (r, n + 1), [1 + sum(y > x for y in v) for x in v])
    t.line(1, [w['item'], w['pieces']], [1, 1])
    for k in range(1, ITEMS + 1):
        t.put(1, k + 1, w['I'] % k)
    t.fill(2, 2, (lambda r: 'SUMIFS(%s,%s,$A%d)' % (A('D'), A('C'), r)) if after else (lambda r: 'SUMPRODUCT(--(%s=$A%d),%s)' % (A('C'), r, A('D'))), [pieces.get(k, 0) for k in range(1, ITEMS + 1)], 3)
    return b


if __name__ == '__main__':
    for after in (False, True):
        out = os.path.join(sys.argv[1], 'after') if after else sys.argv[1]
        os.makedirs(out, exist_ok=True)
        for lang in ('en', 'ar'):
            p = os.path.join(out, 'example.%s.xlsx' % lang)
            example(lang, after).save(p)
            print('%8d bytes  %s' % (os.path.getsize(p), os.path.relpath(p, sys.argv[1])))
