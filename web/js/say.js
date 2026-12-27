/* The first sentence, for the first try only. In the product crates/say (Rust) chooses the sentences, so that page and command line cannot differ:
   SPEC.md, chapter 6, has the complete table. Here are the rows that the samples need.
   The same choice also gives the two lines of the card and the first line of the question for the IT team: whoever decides these a second time will contradict the page. */
(function (root) {
  'use strict'
  function first(r, sheetName) {
    const E = r.answer.calculate_everything, A = r.answer.after_every_change, by = id => r.columns.find(c => c.id === id), found = id => r.findings.find(f => f.id === id), S = c => sheetName(c.sheet), out = []
    const col = c => c.column === c.to_column ? c.column : c.column + '–' + c.to_column, width = c => Adapter.number(c.to_column) - Adapter.number(c.column) + 1, form = n => ['', '', '.block.pair'][n] ?? '.block'
    const add = (key, holes = {}) => out.push([key, holes]), wait = E.felt === 'yes' ? 'ans.wait' : 'ans.wait.maybe', each = A.felt === 'yes' ? 'ans.each' : 'ans.each.maybe'
    const time = s => ({ time: s.about ?? s.least, most: s.most })
    const SURE = { sure: 'high', fairly_sure: 'mid', not_sure: 'low' }, cost = (c, view) => (view === 'edit' ? c.after_every_change.seconds : c.seconds).about ?? (view === 'edit' ? c.after_every_change.seconds : c.seconds).least
    // The second line of the card: the slowest of the named columns, with its share of everything
    const share = (ids, view, together) => { const c = by(ids[0]); if (!c) return []; const mine = together ? ids.map(by) : [c], all = r.columns.reduce((a, x) => a + (cost(x, view) || 0), 0) || 1; return [['card.one' + form(mine.reduce((a, x) => a + width(x), 0)), { share: { percent: mine.reduce((a, x) => a + cost(x, view), 0) / all * 100, sure: SURE[c.sure] }, kind: Adapter.kind(c) === 'simple' ? 'grow' : Adapter.kind(c) }]] }
    // "Again each time" is only true for formulas that are surely repeated. A macro is only perhaps repeated (formulas_perhaps), so it never gets this sentence.
    const surely = A.code === 'what_if_table' || A.formulas > 0 && A.columns.every(id => by(id).after_every_change.formulas > 0)
    if (surely && A.felt !== 'no' && (A.felt === 'yes' || E.felt !== 'yes') && ['one_column', 'columns_together', 'what_if_table', 'one_of_these', 'spread'].includes(A.code)) {
      const c = by(A.columns[0]), start = A.starts.length === 1 ? by(A.starts[0].column) : null
      if (A.code === 'what_if_table') add(A.sure === 'sure' ? 'ans.volatile.table' : 'ans.again.table', { each, sheet: sheetName(r.beside.find(b => b.kind === 'what_if_table').sheet) })
      else if (A.columns.length === 1 && c === start && A.sure === 'sure') add('ans.volatile.alone', { each, col: col(c), sheet: S(c) })
      else if (A.columns.length === 1 && start && A.sure === 'sure') add('ans.volatile', { each, col: col(start), sheet: S(start) })
      else if (A.columns.length === 1) add('ans.again' + form(width(c)), { each, col: col(c), sheet: S(c) })
      else add('ans.again.many', { each, n: A.formulas })
      add('ans.time.spread', time(E.seconds)); return { view: 'edit', lines: out, ask: 'ask.start.slow', card: [[A.felt === 'yes' ? 'card.head.each' : 'card.head.each.maybe', { time: A.seconds.about ?? A.seconds.least }], ...(A.code === 'what_if_table' ? [['card.table']] : share(A.columns, 'edit', A.code === 'columns_together'))] }
    }
    if (E.felt === 'no' || E.felt === 'hardly' || E.code === 'no_formulas') {
      const rules = found('copied_colour_rules'), drawn = found('many_drawings'), names = found('dead_names'), far = found('other_workbooks_far_away'), empty = found('empty_cells_at_the_end'), links = found('other_workbooks'), dear = A.code === 'perhaps_the_colour_rules' && r.beside.find(b => b.kind === 'colour_rules' && b.verdict !== 'fine')
      const other = [...(r.file.macros ? ['has.macros'] : []), ...(r.outside.power_query || r.outside.connections ? ['has.queries'] : []), ...(r.size.parts.some(p => p.kind === 'data_model') ? ['has.model'] : [])]
      let card, ask = 'ask.start.heavy'; const heavy = (...l) => { card = [['card.head.fast'], l] }
      if (rules) { add('ans.heavy', { sheet: sheetName(rules.sheet), rules: rules.count }); add('ans.heavy.text'); heavy('card.heavy', { n: { rules: rules.count } }) }
      else if (dear) { add('ans.rules', { sheet: sheetName(dear.sheet) }); add('ans.rules.text'); heavy('card.rules') }
      else if (drawn) { add('ans.heavy.file', { drawings: drawn.count, hidden: drawn.hidden }); add('ans.heavy.text'); heavy('card.heavy.file', { n: { n: drawn.count, m: drawn.hidden } }) }
      else if (names) { add('ans.names', { n: names.count }); add('ans.heavy.text'); heavy('card.names', { n: names.count }) }
      else if (far) { add(links.count === 1 ? 'ans.links.one' : 'ans.links', { n: links.count }); add('also.links.test'); heavy('card.links') }
      else if (empty && empty.unpacked > r.file.unpacked / 2) { add('ans.empty'); add('ans.empty.text', { open: r.file.unpacked, part: empty.unpacked }); heavy('card.empty', { open: r.file.unpacked, part: empty.unpacked }) }
      else if (r.file.bytes > 1e7 || r.file.unpacked > 1e8) { add('ans.big'); heavy('card.big', { size: r.file.bytes }) }
      else if (r.not_known.includes('formulas_not_understood')) { add('ans.fine.partly'); heavy('card.partly'); ask = 'ask.start.unknown' }
      else if (E.felt === 'hardly' || other.length) {
        const h = E.felt === 'hardly'; add(h ? 'ans.hardly' : 'ans.fine.rest'); if (h) add('ans.hardly.text', { most: E.seconds.most }); if (other.length) add('ans.fine.but', { words: other })
        card = [[h ? 'card.head.hardly' : 'card.head.rest'], other.length ? ['card.rest', { list: other }] : ['card.hardly']]; ask = h ? 'ask.start.hardly' : 'ask.start.rest' }
      else { const none = E.code === 'no_formulas'; add(none ? 'ans.none' : 'ans.fine'); add(none ? 'ans.none.text' : 'ans.fine.text'); card = [['card.head.fine'], [none ? 'card.none' : 'card.fine']]; ask = none ? 'ask.start.none' : 'ask.start' }
      return { view: 'full', lines: out, fine: card[0][0] === 'card.head.fine', card, ask, calm: true }
    }
    const list = E.columns.map(by), c = list[0], likely = E.sure !== 'sure'
    if (E.code === 'one_column') add(likely ? 'ans.likely' : 'ans.one', { wait, col: col(c), sheet: S(c) })
    else if (E.code === 'columns_together' && list.every(x => x.sheet === c.sheet)) {
      const s = [...list].sort((a, b) => Adapter.number(a.column) - Adapter.number(b.column)), close = s.every((x, i) => !i || Adapter.number(x.column) === Adapter.number(s[i - 1].to_column) + 1), n = s.reduce((a, x) => a + width(x), 0)
      add((likely ? 'ans.likely' : 'ans') + (likely ? form(n) : form(n)), { wait, col: close ? s[0].column + '–' + s.at(-1).to_column : { list: s.map(col) }, sheet: S(c) })
    } else if (E.code === 'columns_together') add('ans.together', { wait, n: list.length })
    else if (E.code === 'one_of_these' && list.length === 1) add('ans.look' + form(width(c)), { col: col(c), sheet: S(c) })
    else if (E.code === 'one_of_these' && list.length === 2) { const d = list[1]; add(c.sheet === d.sheet ? 'ans.either.same' : 'ans.either', { wait, col: col(c), sheet: S(c), col2: col(d), sheet2: S(d) }); add('ans.either.why') }
    else if (E.code === 'one_of_these') { add('ans.several', { wait, n: list.length }); add('ans.several.why') }
    else if (E.code === 'not_known') add(r.columns.some(x => x.verdict === 'candidate') ? 'ans.unknown.perhaps' : 'ans.unknown', { columns: list.reduce((a, x) => a + width(x), 0) })
    else if (E.code === 'what_if_table') add('ans.table', { sheet: sheetName(r.beside.find(b => b.kind === 'what_if_table').sheet) })
    else add('ans.spread', { wait, columns: r.columns.reduce((a, x) => a + width(x), 0) })
    const known = E.code !== 'not_known'; if (known) add('ans.time.spread', time(E.seconds))
    return { view: 'full', lines: out, ask: known ? 'ask.start.slow' : 'ask.start.unknown', card: known ? [[E.felt === 'yes' ? 'card.head' : 'card.head.maybe', { time: E.seconds.about ?? E.seconds.least }], ...(E.code === 'what_if_table' ? [['card.table']] : E.code === 'one_column' || E.code === 'columns_together' ? share(E.columns, 'full', E.code === 'columns_together') : [])] : [['card.head.unknown']] }
  }
  root.Say = { first }
})(window)
