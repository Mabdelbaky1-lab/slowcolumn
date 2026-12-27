/* The only place that knows both sides: the report of the engine (sheet-cost-report/1) goes in, the data of the picture come out.
   It renames and fills gaps. It decides nothing: who is marked and which sentence is true comes from the engine. */
(function (root) {
  'use strict'
  const number = l => [...l].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0), letters = n => { let s = ''; for (; n; n = Math.floor((n - 1) / 26)) s = String.fromCharCode(65 + (n - 1) % 26) + s; return s }
  const SURE = { sure: 'high', fairly_sure: 'mid', not_sure: 'low' }
  /* What a verdict looks like in the picture. Nothing is marked when the engine says that nobody has to wait. */
  function look(verdict, answer) {
    const named = new Set(answer.columns), blames = !['not_the_formulas', 'no_formulas', 'nothing', 'only_when_asked'].includes(answer.code)
    return (v, id, share) => v === 'unknown' ? 'unknown' : !blames ? '' : named.has(id) && answer.code !== 'spread' ? 'worst' : v === 'candidate' && share >= .05 ? 'slow' : ''
  }
  function kind(c) {
    const has = id => c.patterns.some(p => p.id === id && Math.max(p.share_cheap, p.share_dear) >= .5), b = c.better?.kind ?? '', any = l => c.functions.some(f => l.includes(f))
    if (b.startsWith('running_total')) return b === 'running_total' ? 'grow' : 'simple'
    if (b.startsWith('conditional')) return 'product'
    if (b.startsWith('asked_twice')) return 'twice'
    if (has('growing_range')) return 'growany'
    if (has('growing_condition')) return 'count'
    if (has('same_search_in_columns')) return 'helper'
    if (has('same_in_every_row')) return 'once'
    if (has('whole_column_in_array')) return 'whole'
    if (has('exact_search')) return 'lookup'
    if (has('sorting')) return 'filter'
    if (has('trial_and_error')) return 'solve'
    if (c.why.code === 'place_unknown' || c.after_every_change.starts_it) return any(['OFFSET']) ? 'offset' : any(['INDIRECT']) ? 'indirect' : any(['RAND', 'RANDBETWEEN', 'RANDARRAY']) ? 'random' : any(['TODAY', 'NOW']) ? 'today' : 'other'
    return 'other'
  }
  function view(r, name) {
    if (r.format !== 'sheet-cost-report/1' || r.problem) throw new Error('not an answer')
    const all = r.answer.calculate_everything, again = r.answer.after_every_change, sum = (f) => r.columns.reduce((a, c) => a + (f(c) ?? 0), 0) || 1
    const time = c => c.seconds.about ?? c.seconds.least, more = c => c.after_every_change.seconds.about ?? 0, total = sum(time), totalAgain = sum(more), full = look('verdict', all), edit = look('verdict', again)
    const sheets = r.sheets.map(s => {
      const mine = r.columns.filter(c => c.sheet === s.sheet).sort((a, b) => number(a.column) - number(b.column)), heads = Object.fromEntries((s.headings ?? []).map(h => [h.column, h.heading])), last = Math.max(number(s.filled_to.replace(/\d+/, '')) || 1, ...mine.map(c => number(c.to_column)))
      const columns = []; let at = 1
      const plain = to => { for (; at <= to; at++) columns.push({ from: letters(at), to: letters(at), heading: heads[letters(at)] ?? '', formulas: 0, full: 0, edit: 0, said: { full: '', edit: '' } }) }
      for (const c of mine) {
        plain(number(c.column) - 1); at = number(c.to_column) + 1
        columns.push({ id: c.id, from: c.column, to: c.to_column, heading: c.heading ?? '', first: c.formula?.cell ?? c.column + c.first_row, last: c.to_column + c.last_row, formulas: c.formulas, full: time(c), edit: more(c), least: c.seconds.least, most: c.seconds.most,
          sure: SURE[c.sure], text: c.formula ? [c.formula.text, ...(c.formula.below ?? [])] : [], short: c.why.function ?? '', kind: kind(c), reads: c.cells_read.most, starts: c.after_every_change.starts_it > 0, repeated: c.after_every_change.formulas > 0,
          unknown: c.verdict === 'unknown' ? 'own' : undefined, name: c.unknown_function_names?.[0] ?? c.why.function ?? '', instead: c.better?.write, said: { full: full(c.verdict, c.id, time(c) / total), edit: edit(c.after_every_change.verdict, c.id, more(c) / totalAgain) } })
      }
      plain(last); return { name: s.name ?? String(s.sheet), rtl: s.right_to_left, columns }
    })
    return { file: { name, bytes: r.file.bytes }, formulas: r.file.formulas, open: r.file.unpacked, sheets, felt: all.felt === 'perhaps' ? 'perhaps' : '', none: r.prices.state === 'none', prices: r.prices.state === 'estimate' ? 'estimate' : '', state: r.prices.state,
      spread: r.prices.state === 'estimate' && all.seconds.about && all.seconds.most ? [all.seconds.least / all.seconds.about, all.seconds.most / all.seconds.about] : null }
  }
  root.Adapter = { view, kind, number, letters }
})(typeof window === 'undefined' ? globalThis : window)
if (typeof module !== 'undefined') module.exports = globalThis.Adapter
