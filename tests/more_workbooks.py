#!/usr/bin/env python3
"""Fourteen more workbooks for card-agrees.mjs and for the fixtures: sizes at the borders of "you wait" and "you do not", and difficult cases of proof/blame.py.
macros.xlsm lies beside this file. And three nasty ones for nasty-files.mjs, whose names try to become HTML. All invented.
   python3 -I tests/more_workbooks.py samples/out   makes samples/out/more and samples/out/nasty"""
import os, random, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [os.path.join(HERE, '..', 'samples'), os.path.join(HERE, '..', 'proof')]
import blame, make_samples as m
from xlsx import Book, F, Sheet
out, nasty = (os.path.join(sys.argv[1], n) for n in ('more', 'nasty'))
os.makedirs(out, exist_ok=True)
os.makedirs(nasty, exist_ok=True)
for name, make, size in [('running-%d' % n, m.s01_running_total, dict(n=n)) for n in (10000, 14000, 20000)] + [('healthy-100000', m.s12_healthy, dict(n=100000)), ('whole-150', m.s03_whole_columns, dict(shops=150))]:
    b = m.Book('en')
    make(b, m.W['en'], random.Random(1), **size)
    b.save(os.path.join(out, name + '.xlsx'))
for t in ('only_a_dear_colour_rule', 'a_formula_that_nobody_can_read', 'stars_in_the_cells_of_a_search', 'the_macro_that_may_always_run', 'work_for_the_main_thread', 'two_that_start_it', 'the_name_that_hides_the_work', 'perhaps_after_every_change'):
    blame.ALL[t]()[0].save(os.path.join(out, t + '.xlsx'))
shutil.copy(os.path.join(HERE, 'macros.xlsm'), out)

s = Sheet('</script><b>x').put('A', 1, '<img src=x onerror=alert(1)>').put('B', 1, '\u202eabc{sheet}').fill('A', 2, 4001, lambda r: r)
s.fill('B', 2, 4001, lambda r: F('SUM($A$2:A%d)' % r, 1)).fill('C', 2, 4001, lambda r: F('SECRETMACRO(A%d,"<svg onload=alert(2)>")' % r, 1))
whole = os.path.join(nasty, 'nasty <b>{n}.xlsx')
Book(s).save(whole)
open(os.path.join(nasty, 'broken.xlsx'), 'wb').write(open(whole, 'rb').read()[:3000])
open(os.path.join(nasty, 'letter.xlsx'), 'w').write('hello')
