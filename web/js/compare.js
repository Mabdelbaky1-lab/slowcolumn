/* Two versions of one file: what is different? Works with the two reports only, the files themselves are not needed any more.
     Compare.alike(before, now)              part of the sheet names that both have, 0 to 1. Below a half these are hardly two versions of one file
     Compare.words(ctx, pair)               the times of both versions in words, the same on the page, on the card and on the page for the manager
     Compare.list(before, now, view, said)  { better: 'yes' | 'no' | 'same', rows: [{ what, where, before, now }], alike }
   before, now: { report, data }, data comes from Adapter.view. said: Compare.words. "Better" follows the words that people read: twice "about 10 seconds" is no difference.
   Sheets belong together by name, else by place when half of their headings are the same. Columns by heading, else by letter. What fits to nothing is new or gone, never guessed. */
(function (root) {
  'use strict'
  function alike(a, b) {
    const names = new Set(b.data.sheets.map(s => s.name)), same = a.data.sheets.filter(s => names.has(s.name)).length
    return same / Math.max(a.data.sheets.length, b.data.sheets.length, 1)
  }
  const headings = s => new Set(s.columns.map(c => c.heading).filter(Boolean))

  function sheets(a, b) {
    const pairs = [], left = new Map(b.map((s, i) => [i, s])), alone = []
    a.forEach((s, i) => { const k = [...left].find(([, o]) => o.name === s.name); if (k) { pairs.push([s, k[1], i, k[0]]); left.delete(k[0]) } else alone.push([s, i]) })
    for (const [s, i] of alone) {
      const o = left.get(i), mine = headings(s), other = o && headings(o), same = other ? [...mine].filter(h => other.has(h)).length : 0
      if (o && same && same * 2 >= Math.max(mine.size, other.size)) { pairs.push([s, o, i, i]); left.delete(i) } else pairs.push([s, null, i, -1])
    }
    for (const [i, s] of left) pairs.push([null, s, -1, i])
    return pairs
  }
  function columns(a, b) {
    const pairs = [], left = new Set(b), once = (list, h) => list.filter(c => c.heading === h).length === 1, alone = []
    for (const c of a) { const o = c.heading && once(a, c.heading) && once(b, c.heading) ? b.find(x => x.heading === c.heading) : null; if (o) { pairs.push([c, o]); left.delete(o) } else alone.push(c) }
    for (const c of alone) { const o = [...left].find(x => x.from === c.from); if (o) { pairs.push([c, o]); left.delete(o) } else pairs.push([c, null]) }
    for (const c of left) pairs.push([null, c])
    return pairs
  }

  /* The times of two versions in words. When both need less than a second here, one of them can still need several on an old computer. That is not the same as a file that is fast everywhere, so then the upper end stands there.
     value(x): for a hole of a text. shown(x): as words. rank(x): the number behind these words, to compare. gap(n): what is saved or lost, n times */
  function words(ctx, { before: a, after: b, view }) {
    const { words: { time, say }, own } = ctx, scale = own?.scale ?? 1, of = x => x.data.seconds[view], about = x => of(x).about ?? of(x).least, quick = s => Picture.round(s * scale) < 1
    const wide = x => !own && !x.data.spread && !x.data.calm[view] && of(x).most >= 1 && quick(about(a)) && quick(about(b)), value = x => wide(x) ? { upto: of(x).most } : of(x), upTo = s => say.fill('time.upto', { b: say.plain(s) }), least = Math.abs(about(a) - about(b))
    /* As long as prices are estimates a time has two ends. Then the number that people read decides which version is slower and how wide its picture is: one number in the middle, or the upper end (the rule of Picture.speak) */
    const ends = x => own || !x.data.spread ? null : [of(x).least, of(x).most], one = ([l, m]) => m <= l * 6
    const rank = x => { const e = ends(x); return wide(x) ? of(x).most : !e ? about(x) * scale : one(e) ? Math.sqrt(e[0] * e[1]) : e[1] }
    /* The difference is taken end from end. Never the ends of one file for the difference of both, or "1 minute less" would come out of 40 seconds */
    function gap(n = 1) {
      if ([a, b].some(wide) && quick(least)) return upTo(n * Math.abs(of(a).most - of(b).most))
      const more = rank(a) < rank(b) ? b : a, e = ends(more), f = ends(more === a ? b : a) ?? Array(2).fill(about(more === a ? b : a) * scale)
      if (!e || one(e)) return say.time(n * Math.abs(rank(a) - rank(b)))
      const [low, high] = [0, 1].map(i => Math.abs(e[i] - f[i])).sort((x, y) => x - y)
      return n > 1 && Picture.round(low) < 1 ? upTo(n * high) : say.span(n * low, n * high) // "up to 40 seconds" becomes "up to 27 minutes" a day, not "5 seconds to more than 10 minutes"
    }
    return { value, shown: x => wide(x) ? upTo(of(x).most) : time(of(x), x.data, own), rank, gap }
  }
  function list(before, now, view, { shown, rank }) {
    const a = before.report, b = now.report, rows = [], add = (what, where, x, y) => rows.push({ what, where, before: x, now: y })
    for (const [s, o, i, k] of sheets(before.data.sheets, now.data.sheets)) {
      const where = c => ({ sheet: (o ?? s).name, from: c.from, to: c.to, heading: c.heading })
      for (const [x, y] of columns(s?.columns ?? [], o?.columns ?? [])) {
        if (!x?.formulas && !y?.formulas) continue
        const more = Math.max(x?.formulas ?? 0, y?.formulas ?? 0), less = Math.min(x?.formulas ?? 0, y?.formulas ?? 0)
        const what = !x?.formulas ? 'new' : !y?.formulas ? 'gone' : x.key !== y.key ? 'formula' : less < more * .9 ? 'count' : ''
        if (what) add(what, where(y ?? x), x, y)
      }
      const m = s ? a.sheets[i].colour_rules : 0, n = o ? b.sheets[k].colour_rules : 0
      if (m !== n) add('rules', { sheet: (o ?? s).name }, m, n)
      const empty = (r, index) => index < 0 ? undefined : r.findings.find(f => f.id === 'empty_cells_at_the_end' && f.sheet === index + 1), e = empty(a, i), f = empty(b, k)
      if (e?.count !== f?.count) add('empty', { sheet: (o ?? s).name }, e?.unpacked ?? 0, f?.unpacked ?? 0)
    }
    const found = (r, id) => r.findings.find(f => f.id === id)
    for (const [what, id] of [['drawings', 'many_drawings'], ['names', 'dead_names'], ['styles', 'many_styles'], ['links', 'other_workbooks']]) if (found(a, id)?.count !== found(b, id)?.count) add(what, {}, found(a, id), found(b, id))
    const SETTINGS = [['manual', s => s.calculation === 'manual'], ['every', s => s.everything_at_every_change], ['circles', s => s.circles_allowed > 0], ['onecore', s => s.one_core_only], ['rounds', s => s.rounds_like_displayed]]
    for (const [name, on] of SETTINGS) if (on(a.settings) !== on(b.settings)) add(name, {}, on(a.settings), on(b.settings))
    const size = [a.file.bytes, b.file.bytes]; if (Math.min(...size) < Math.max(...size) * .9) add('size', {}, ...size)

    const cost = r => Math.max(r.before?.[view] || 0, r.now?.[view] || 0)
    rows.sort((x, y) => cost(y) - cost(x)) // the dearest first; everything without a time keeps its order behind them
    return { better: shown(before) === shown(now) ? 'same' : rank(now) < rank(before) ? 'yes' : 'no', rows, alike: alike(before, now) }
  }
  root.Compare = { list, alike, words }
})(typeof window === 'undefined' ? globalThis : window)
if (typeof module !== 'undefined') module.exports = globalThis.Compare
