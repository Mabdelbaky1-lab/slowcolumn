/* The only place that knows both sides: the report of the engine (sheet-cost-report/1) goes in, the data of the picture and of the page come out.
   It renames and fills gaps. It decides nothing: who is marked, which sentence is true and which advice stands where comes from the engine ("say"). */
(function (root) {
  'use strict'
  const number = l => [...l].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0), letters = n => { let s = ''; for (; n; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + (n - 1) % 26) + s; return s }
  const SURE = { sure: 'high', fairly_sure: 'mid', not_sure: 'low' }, MARK = { none: '', worst: 'worst', slow: 'slow', unknown: 'unknown' }, FELT = { yes: 'yes', perhaps: 'perhaps' }

  /* Why nobody knows the time of this column: which of the texts unknown.* */
  function reason(c, macros) {
    const other = c.unknown_function_names ?? []
    if (c.formulas_not_understood) return 'read'
    if (other.length) return /^_xll\./i.test(other[0]) ? 'addin' : macros ? 'macro' : 'own'
    if (c.functions.includes('PY')) return 'python'
    if (c.why.code === 'outside') return 'web'
    return { other_workbook: 'link', pivot_table: 'pivot' }[c.patterns.find(p => ['other_workbook', 'pivot_table'].includes(p.id))?.id] ?? 'place'
  }
  function view(r, name) {
    if (r.format !== 'sheet-cost-report/1' || r.problem) throw new Error('not an answer')
    const all = r.answer.calculate_everything, again = r.answer.after_every_change, ends = s => [s.least, s.most], time = s => s.about ?? s.least ?? 0
    const marks = Object.fromEntries(r.say.marks.map(m => [m.column, m])), advice = Object.fromEntries(r.say.advice.filter(a => a.column).map(a => [a.column, a.kind])), by = {}
    const sheets = r.sheets.map(s => {
      const mine = r.columns.filter(c => c.sheet === s.sheet).sort((a, b) => number(a.column) - number(b.column)), heads = Object.fromEntries((s.headings ?? []).map(h => [h.column, h.heading]))
      const last = Math.max(number(s.filled_to.replace(/\d+/, '')) || 1, ...mine.map(c => number(c.to_column))), columns = []; let at = 1
      const plain = to => { for (; at <= to; at++) columns.push({ id: `${s.sheet}!${letters(at)}`, from: letters(at), to: letters(at), heading: heads[letters(at)] ?? '', formulas: 0, full: 0, edit: 0, text: [], said: { full: '', edit: '' } }) }
      for (const c of mine) {
        plain(number(c.column) - 1); at = number(c.to_column) + 1
        const m = marks[c.id] ?? { everything: 'none', after_each_change: 'none' }
        columns.push(by[c.id] = { id: c.id, sheet: c.sheet, from: c.column, to: c.to_column, heading: c.heading ?? '', first: c.formula?.cell ?? c.column + c.first_row, last: c.to_column + c.last_row, formulas: c.formulas,
          full: time(c.seconds), edit: time(c.after_every_change.seconds), ends: { full: ends(c.seconds), edit: ends(c.after_every_change.seconds) }, sure: SURE[c.sure], text: c.formula ? [c.formula.text, ...(c.formula.below ?? [])] : [], key: c.formula?.key ?? c.formula?.text ?? '',
          short: c.why.function ?? '', kind: advice[c.id] ?? '', starts: c.after_every_change.starts_it > 0, repeated: c.after_every_change.formulas > 0,
          unknown: c.verdict === 'unknown' ? reason(c, r.file.macros) : undefined, name: c.unknown_function_names?.[0] ?? c.why.function ?? '', better: c.better?.write ? c.better : null, said: { full: MARK[m.everything], edit: MARK[m.after_each_change] } })
      }
      plain(last)
      // A what-if table stands in no column of formulas, but it can cost the most. Its cells become one block of the picture
      for (const b of r.beside.filter(b => b.kind === 'what_if_table' && b.sheet === s.sheet)) {
        const [from, to] = b.place.split(':').map(x => number(x.replace(/\d+/, ''))), free = columns.filter(c => !c.formulas && number(c.from) >= from && number(c.from) <= (to || from)), run = free.filter((c, i) => number(c.from) === number(free[0].from) + i); if (!run.length) continue
        const said = r.say.advice.some(a => a.sheet === s.sheet) ? 'worst' : '', block = { ...run[0], id: 'table-' + s.sheet, to: run.at(-1).to, heading: '', first: b.place.split(':')[0], last: b.place.split(':').at(-1), formulas: b.cells, full: time(b.seconds), edit: again.code === 'only_when_asked' ? 0 : time(b.seconds), ends: { full: ends(b.seconds), edit: ends(b.seconds) }, sure: SURE[b.sure], short: 'TABLE', kind: said && 'datatable', said: { full: said, edit: said } }
        columns.splice(columns.indexOf(run[0]), run.length, block); by[block.id] = block
      }
      return { name: s.name ?? String(s.sheet), rtl: s.right_to_left, columns }
    })
    return {
      file: { name, bytes: r.file.bytes }, formulas: r.file.formulas, open: r.file.unpacked, sheets, by, own: r.say.own, view: r.say.view === 'after_each_change' ? 'edit' : 'full',
      felt: { full: FELT[all.felt] ?? '', edit: FELT[again.felt] ?? '' }, state: r.prices.state, seconds: { full: all.seconds, edit: again.seconds },
      // Nobody has to wait: all columns are equally wide and none is marked
      calm: { full: all.code === 'no_formulas' || !FELT[all.felt], edit: ['nothing', 'only_when_asked'].includes(again.code) },
      asked: r.typing_calculates === 'when_asked', code: { full: all.code, edit: again.code },
      spread: r.prices.state === 'estimate' && all.seconds.about && all.seconds.most ? [all.seconds.least / all.seconds.about, all.seconds.most / all.seconds.about] : null,
    }
  }
  root.Adapter = { view, number, letters }
})(typeof window === 'undefined' ? globalThis : window)
if (typeof module !== 'undefined') module.exports = globalThis.Adapter
