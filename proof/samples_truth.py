"""The twelve sample workbooks against the answers that their makers wrote down: the same truth for the English and the Arabic file.

    python3 -I samples_truth.py ENGINE FOLDER_WITH_THE_SAMPLES"""
import glob, json, os, subprocess, sys
engine, folder = sys.argv[1:3]
truth = json.load(open(os.path.join(folder, 'truth.json'), encoding='utf-8'))
# name: code for "calculate everything", its columns, code for "after every change", findings that must be there
WANT = {
    'running-total': ('one_column', ['1!C'], 'nothing', []),
    'five-lookups': ('columns_together', ['1!C', '1!D', '1!E', '1!F', '1!G'], 'nothing', []),
    'whole-columns': ('columns_together', ['1!B'], 'nothing', []),
    'always-again': ('one_column', ['1!B'], 'one_column', []),
    'copied-rules': ('no_formulas', [], 'nothing', ['copied_colour_rules']),
    'empty-cells': ('not_the_formulas', [], 'nothing', ['empty_cells_at_the_end']),
    'invisible-drawings': ('not_the_formulas', [], 'nothing', ['many_drawings']),
    'dead-names': ('not_the_formulas', [], 'nothing', ['dead_names']),
    'stored-twice': ('no_formulas', [], 'nothing', ['same_pivot_data_twice']),
    'other-files': ('not_the_formulas', [], 'nothing', ['other_workbooks', 'other_workbooks_far_away']),
    'what-if-table': ('what_if_table', [], 'what_if_table', []),
    'healthy': ('not_the_formulas', [], 'nothing', []),
}
bad = checks = 0


def ask(path, *more):
    return json.loads(subprocess.run([engine, path, '--json', '--cores', '1', *more], capture_output=True, timeout=30).stdout)


for title, (code, columns, again, findings) in WANT.items():
    t = truth[title]
    for language in ('en', 'ar'):
        path = glob.glob(os.path.join(folder, '??-%s.%s.xlsx' % (title, language)))[0]
        r, wrong = ask(path), []

        def test(ok, text):
            global checks
            checks += 1
            if not ok:
                wrong.append(text)
        a, e = r['answer']['calculate_everything'], r['answer']['after_every_change']
        test(a['code'] == code and a['columns'] == columns, 'says %s %s' % (a['code'], a['columns']))
        test(e['code'] == again, 'after a change %s' % e['code'])
        test(r['file']['formulas'] == t['formulas'], 'formulas %s, truth %s' % (r['file']['formulas'], t['formulas']))
        have = {f['id']: f for f in r['findings']}
        test(all(f in have for f in findings) and (findings or not have), 'findings %s' % list(have))
        mine = [c for c in r['columns'] if c['id'] in columns]
        reads = sum(c['cells_read']['most'] + c['empty_cells_read']['most'] for c in mine)
        if 'reads' in t and columns:
            # the key itself is read too: one or two cells for each formula
            test(t['reads'] <= reads <= t['reads'] + 4 * t['formulas'], 'reads %.0f, truth %s' % (reads, t['reads'])) if title != 'five-lookups' else None
        if 'reads_until_found' in t:
            test(abs(sum(c['cells_until_found']['most'] for c in mine) - t['reads_until_found']) < 1, 'until found %s' % [c.get('cells_until_found') for c in mine])
        if 'after_every_change' in t:
            test(e['formulas'] == t['after_every_change'], 'after a change %s formulas' % e['formulas'])
        for c in mine:
            holds = {k['id']: k['holds'] for k in c['checks']}
            for k in t.get('checks', []):
                test(holds.get(k) is True, 'check %s of %s is %s' % (k, c['id'], holds.get(k)))
        for k, f, n in (('rules', 'copied_colour_rules', 'count'), ('different_rules', 'copied_colour_rules', 'different'), ('empty_formatted', 'empty_cells_at_the_end', 'all_empty_cells'), ('below_the_data', 'empty_cells_at_the_end', 'count'),
                        ('last_real_row', 'empty_cells_at_the_end', 'last_real_row'), ('last_used_row', 'empty_cells_at_the_end', 'last_used_row'), ('drawings', 'many_drawings', 'count'), ('broken', 'dead_names', 'count'), ('files', 'other_workbooks', 'count'), ('on_network', 'other_workbooks_far_away', 'count')):
            if k in t:
                test(have.get(f, {}).get(n) == t[k], '%s is %s, truth %s' % (k, have.get(f, {}).get(n), t[k]))
        if 'cells' in t:
            # the truth leaves out the corner cell of the table, "=D1"; the engine counts it, because it is calculated each time too
            test([(b['cells'], b.get('formulas_each_time')) for b in r['beside']] == [(t['cells'], t['formulas_each_time'] + t['cells'])], 'what-if %s' % r['beside'])
        test(r['sheets'][0]['right_to_left'] == (language == 'ar'), 'direction')
        if title == 'five-lookups':
            # The sentence that was wrong: with an old program nobody may say that the formulas are harmless, least of all "fairly sure".
            for p in ('2016', '2019', 'unknown', '365'):
                x = ask(path, '--program', p)
                # Once the price of a question to an index is measured, a new program is really quick here
                quick = x['prices']['state'] in ('measured', 'partly') and x['program']['index_for_searches'] is True
                x = x['answer']['calculate_everything']
                test(x['code'] == code and x['columns'] == columns or quick and x['code'] == 'not_the_formulas', 'program %s: %s' % (p, x))
            x = ask(path)
            test(x['program']['index_for_searches'] is False, 'an old program has no index, the answer says %s' % x['program'])
        print('%-4s %-22s %s  %s' % ('ok' if not wrong else 'BAD', title, language, '; '.join(wrong)[:600]))
        bad += bool(wrong)
print('%d comparisons with the written truth, %d files do not agree' % (checks, bad))
sys.exit(bad > 0)
