"""Does the TOOL name the column that the real Excel calls the worst? The verdict of the trial (GO, PRICES, STOP) speaks about the calculation in forecast.py,
not about this engine. So after the trial this has to be asked too: gate G3 of PLAN.md.

    python3 -I against_excel.py ENGINE FOLDER_OF_THE_TRIAL RUN [RUN ...] --list PRICES.tsv

RUN: a folder runs/DATE-TIME of the trial with verdict.json. The engine is asked with exactly the list that is to be taken over, for the program in which the trial ran
(Excel for the Mac), and its answer about each of the six workbooks is compared with the shares that Excel itself showed ("excel" in verdict.json), never with our forecast.

  names the worst     Excel's worst column, or one that is at least 80 percent as bad, is among the columns of the first sentence ("spread" names nobody)
  false blame         the first sentence names ONE column or block, and in Excel it needs less than half as much as the worst one
  called harmless     "fine, sure" for a column with 20 percent or more of Excel's time, when Excel needs a fifth of a second or more
  quick               Excel itself needs less than a fifth of a second for everything, and the tool names nobody: that is right, there is no wait
Good: at least five of six workbooks name the worst, no false blame at all, nothing called harmless. The rules are written down before the trial."""
import json, os, subprocess, sys
NEEDED, AS_BAD, FALSE, MUCH, QUICK = 5, 0.8, 0.5, 0.2, 0.2


def ask(engine, trial, number, table):
    p = subprocess.run([engine, os.path.join(trial, 'books', 'calc-trial-%s.xlsx' % number), '--json', '--show', 'names', '--prices', table, '--cores', '6', '--program', 'mac'], capture_output=True, check=True)
    r = json.loads(p.stdout)
    names = {s['sheet']: s['name'] for s in r['sheets']}
    ids = {c['id']: '%s!%s' % (names[c['sheet']], c['column'] if c['column'] == c['to_column'] else c['column'] + ':' + c['to_column']) for c in r['columns']}
    return r, ids


def one_run(engine, trial, table, run):
    """-> (good?, lines)"""
    try:
        verdict = json.load(open(os.path.join(run, 'verdict.json'), encoding='utf-8'))
    except OSError:
        return False, ['no verdict in %s: NOT CLEAR' % run]
    named, bad, lines = 0, 0, []
    for number, b in sorted(verdict['books'].items()):
        excel = b.get('excel') or {}
        if not excel:
            lines.append('%s  Excel gave no times' % number)
            continue
        r, ids = ask(engine, trial, number, table)
        h = r['answer']['calculate_everything']
        worst = max(excel, key=excel.get)
        said = [ids[i] for i in h['columns']]
        share = lambda u: excel.get(u, 0.0)
        wrong = []
        seconds = (b.get('everything') or 0) / 1000
        quick = 0 < seconds < QUICK
        hit = any(share(u) >= AS_BAD * excel[worst] for u in said) or quick and not said
        named += hit
        if h['code'] in ('one_column', 'columns_together') and sum(map(share, said)) < FALSE * excel[worst]:
            wrong.append('FALSE BLAME: names %s (%s) with %.0f %% of the time in Excel' % (', '.join(said), h['sure'], 100 * sum(map(share, said))))
        wrong += ['CALLED HARMLESS: %s with %.0f %%' % (ids[c['id']], 100 * share(ids[c['id']])) for c in r['columns'] if c['verdict'] == 'fine' and c['sure'] == 'sure' and share(ids[c['id']]) >= MUCH and not quick]
        bad += len(wrong)
        lines.append('%s  %-3s %s, %s: %s. The worst in Excel: %s with %.0f %%%s' % (number, 'ok' if hit and not wrong else 'NO', h['code'], h['sure'], ', '.join('%s %.0f %%' % (u, 100 * share(u)) for u in said[:4]) or 'nobody', worst, 100 * excel[worst], ''.join('\n        ' + w for w in wrong)))
    good = named >= NEEDED and bad == 0
    return good, ['verdict of the trial about the calculation: %s' % verdict['verdict']] + lines + ['the tool: names the worst column in %d of %d workbooks, %d times something is wrong: %s' % (named, len(verdict['books']), bad, 'GOOD' if good else 'NOT GOOD ENOUGH')]


def main():
    if '--list' not in sys.argv[4:-1]:
        sys.exit(__doc__)
    at = sys.argv.index('--list')
    table = sys.argv.pop(at + 1)
    sys.argv.pop(at)
    engine, trial, runs = sys.argv[1], sys.argv[2], sys.argv[3:]
    all_good = True
    for run in runs:
        good, lines = one_run(engine, trial, table, run)
        all_good &= good
        print('\n'.join(['## ' + os.path.basename(run.rstrip('/'))] + lines))
    sys.exit(not all_good)


if __name__ == '__main__':
    main()
