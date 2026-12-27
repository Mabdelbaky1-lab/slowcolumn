"""Prints the main numbers of one answer.   python3 -I show.py ENGINE FILE [more options]"""
import json, subprocess, sys
r = json.loads(subprocess.run([sys.argv[1], sys.argv[2], '--json', '--show', 'formulas'] + sys.argv[3:], capture_output=True).stdout)
if 'answer' not in r:
    print(r); sys.exit()
for k in ('calculate_everything', 'after_every_change', 'when_it_opens'):
    print(k, r['answer'][k])
print('program', r['program'])
for c in r['columns'][:12]:
    print(c['id'], c['to_column'], c['verdict'], c['sure'], c['proof'], 'share', c['share'], c.get('together_with', ''), c.get('share_together', ''))
    print('    ', c.get('formula', {}).get('text'), c['formulas'], 'cells', c['cells_read'], 'empty', c['empty_cells_read'], 'until', c.get('cells_until_found'), 's', c['seconds'], 'again', c['after_every_change']['formulas'])
    print('     patterns', [p['id'] for p in c['patterns']], 'checks', ' '.join(k['id'] + {True: '+', False: '-', None: '?'}[k['holds']] + (k['first']['cell'] if 'first' in k else '') for k in c['checks']))
print('beside', r['beside']); print('findings', r['findings']); print('not known', r['not_known'])
