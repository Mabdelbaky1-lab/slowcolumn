/* The answer, part by part. Each function makes one part of the page out of the report and gives back elements, or nothing when the file has nothing for it.
   Which sentence, which mark, which advice: all of that stands in "say" of the report. Here it only gets its form.
   ctx is made new by main.js each time the page is drawn:
     t, words, lang, mac     the texts, Words(t), the language, is this a Mac?
     answer                  { report, data, name, ours, ui }   ui: what the person has opened and chosen in this answer
     view                    'full' (everything is calculated) or 'edit' (after each change)
     own                     { scale, seconds, about } or null: the typed time. It can change without a new drawing, therefore:
     live(e, make)           fills e with make() now and again whenever the typed time changes
     code(formula)           a formula in the form that is chosen (comma or semicolon). It changes by itself
     copy, flash, failed, act   the clipboard, and what buttons do */
(function (root) {
  'use strict'
  const { el } = root
  const button = (cls, text, onclick) => Object.assign(el('button', cls, text), { type: 'button', onclick })
  const both = (t, key) => [el('span', 'mouse', t[key]), el('span', 'touch', t[key + '.touch'])] // other words where nothing can be dropped or pointed at
  const svg = (box, ...paths) => { const make = (tag, set) => { const e = document.createElementNS('http://www.w3.org/2000/svg', tag); for (const k in set) e.setAttribute(k, set[k]); return e }, s = make('svg', { viewBox: `0 0 ${box} ${box}`, 'aria-hidden': 'true' }); s.append(...paths.map(([tag, set]) => make(tag, set))); return s }
  const arrow = () => { const i = el('i', 'arrow'); i.setAttribute('aria-hidden', 'true'); return i }
  const nodes = (ctx, line, here) => ctx.words.nodes(line, ctx.answer.data, ctx.own, here)
  const spaced = lists => lists.flatMap((l, i) => i ? [' ', ...l] : l)
  const lively = (ctx, tag, cls, lines, here) => ctx.live(el(tag, cls), () => spaced(lines.map(l => nodes(ctx, l, here))))
  const part = (head, ...inside) => el('section', 'part', el('div', 'wide', el('h2', '', head), ...inside))

  /* ---- The first sentence ---- */
  function first(ctx, { head, rest, notes = ctx.answer.report.say.notes, acts = [], hurry = true }) {
    const h = ctx.live(el('h1'), () => ctx.words.sentences(head())), p = ctx.live(el('p'), rest), link = el('a', 'plain', ctx.t['hurry.head']); h.tabIndex = -1
    link.id = 'now'; link.href = '#hurry'; link.onclick = e => { e.preventDefault(); const to = document.getElementById('hurry'); to.scrollIntoView({ block: 'center' }); to.focus({ preventScroll: true }) }
    return el('section', 'answer', el('div', 'wide', ...notes.map(l => el('p', 'note', el('span', '', ...nodes(ctx, l)))), el('div', 'first', el('div', '', h, p, ...(hurry ? [el('p', 'now', link)] : [])), el('div', 'acts', ...acts))))
  }

  /* ---- The picture, and everything that belongs to it ---- */
  /* The time of the whole file in one of the two views */
  const whole = (ctx, data, view = ctx.view) => [ctx.words.time(data.seconds[view], data, ctx.own)]
  function fileLine(ctx, data, { key = true, sample = false, time = () => whole(ctx, data) } = {}) {
    const { t, words: { say }, view } = ctx, edit = view === 'edit', marked = m => data.sheets.flatMap(s => s.columns.filter(c => c.said[view] === m)), has = m => marked(m).length > 0, all = (m, f) => marked(m).every(f), keys = el('span', 'key')
    if (key) for (const [m, text] of [['worst', edit && all('worst', c => c.starts) ? 'pic.starts' : 'pic.worst'], ['slow', edit && all('slow', c => c.repeated && !c.starts) ? 'pic.repeated' : 'pic.slow'], ['unknown', 'pic.unknown']]) if (has(m)) keys.append(el('span', '', el('i', m === 'worst' ? '' : m), t[text]))
    return el('div', 'file', el('div', 'wide row-file', el('b', '', el('bdi', '', data.file.name)), el('span', '', data.formulas ? say.plural('say.formulas', data.formulas) : t['say.formulas.none']),
      ...(data.state === 'none' || edit && data.calm.edit ? [] : [ctx.live(el('span'), time)]), ...(sample ? [el('span', 'quiet', t['pic.sample'])] : []), keys))
  }
  function views(ctx) {
    const { t, answer: { data } } = ctx; if (data.calm.full && data.view === 'full') return []
    const one = v => el('label', '', Object.assign(el('input'), { type: 'radio', name: 'view', value: v, checked: ctx.view === v, autocomplete: 'off', onchange() { ctx.act.view(v) } }), el('b', '', t['when.' + v]), ...(data.calm.edit || data.calm.full ? [] : [ctx.live(el('span'), () => whole(ctx, data, v))]))
    return [el('fieldset', 'separator views', el('legend', '', t['when.head']), el('span', 'choice', one('full'), one('edit')))]
  }
  function picture(ctx, { grow }) {
    const { t, answer, view, words: { say } } = ctx, { data, ui } = answer, calm = data.calm[view], host = el('div', 'picture'), file = fileLine(ctx, data, { key: !calm, sample: answer.ours })
    const where = el('span', 'where'), up = button('plain', t['pic.back'], () => pen.back()), path = el('p', 'path', where, up, button('plain', t['pic.whole'], () => pen.back(true)))
    const zoomed = names => { path.hidden = !names.length; up.hidden = names.length < 2; if (names.length) where.replaceChildren(...ctx.words.fill('pic.part', { sheet: el('bdi', '', names.at(-1)) })) }
    const caption = el('p', 'caption', t[calm ? 'pic.caption.fine' : view === 'edit' ? 'pic.caption.edit' : 'pic.caption'])
    let pen = null
    // After a change nothing is repeated by itself, or only with F9: one sentence says so, and no column stands out
    const quiet = view === 'edit' && calm ? [el('p', 'quiet-view wide', ...ctx.words.fill(data.code.edit === 'only_when_asked' ? 'ans.manual' : 'ans.once', { time: ctx.live(el('span'), () => whole(ctx, data, 'full')) }))] : []
    const out = [el('div', 'over wide', ...(quiet.length ? [] : [caption]), path, ...views(ctx)), ...quiet, host, file], place = el('div', 'scroll'), hint = el('span', 'say'), line = el('div', 'line', hint)
    place.id = 'table'; path.hidden = true
    if (!calm) {
      const as = button('plain as-table', '', () => { ui.table = !ui.table; turn() }); line.append(as)
      const turn = () => {
        place.hidden = !ui.table; host.hidden = file.hidden = hint.hidden = ui.table; as.textContent = t[ui.table ? 'pic.as.picture' : 'pic.as.table']; as.setAttribute('aria-pressed', ui.table)
        fill(); if (!ui.table) pen?.show()
      }
      const fill = () => place.replaceChildren(...(ui.table ? [Picture.table(data, t, { view, scale: ctx.own?.scale, own: !!ctx.own })] : []))
      hint.append(...both(t, 'pic.hint')); ctx.again.push(() => fill()); turn(); out.push(el('div', 'wide', line, place))
    }
    ctx.ready(() => { pen = Picture.draw(host, data, t, { view, line: calm ? null : hint, quiet: calm, even: calm, steps: ui.steps, zoomed, still: !grow, scale: ctx.own?.scale }); ctx.again.push(() => pen.setScale(ctx.own?.scale ?? 1, !!ctx.own)) })
    return out
  }

  /* ---- Whose times these are, the own time, and for which Excel ---- */
  function times(ctx, { ask = true } = {}) {
    const { t, words, answer: { report: r, data } } = ctx, box = el('div', 'wide below')
    if (data.state !== 'none') { const p = ctx.live(el('p', 'calc small quiet'), () => ctx.own ? [t['ans.calculated.mine']] : r.say.times ? nodes(ctx, r.say.times) : []); p.id = 'calc'; box.append(p) }
    if (!ask || data.calm.full && data.view === 'full') return box
    if (data.own.about > 0) {
      const input = Object.assign(el('input'), { id: 'own', type: 'text', inputMode: 'decimal', autocomplete: 'off', maxLength: 9, value: ctx.state.typed }), label = Object.assign(el('label', '', t['mine.label']), { htmlFor: 'own' }), hint = el('span', 'quiet small'), how = el('span', 'small count-how', ...words.fill('mine.how', { keys: ctx.keys('Ctrl+Alt+F9', 'Control+Option+F9') }))
      hint.id = 'own-hint'; hint.setAttribute('role', 'status'); how.id = 'own-how'; input.setAttribute('aria-describedby', 'own-how own-hint')
      ctx.live(hint, () => {
        const is = Own.typed(ctx.state.typed, data.own), mine = words.exact(is.seconds); input.setAttribute('aria-invalid', is.state === 'bad')
        return [is.state === 'toolong' ? words.say.fill('mine.toolong', { most: words.say.plain(data.own.most), mine }) : is.state === 'fits' ? words.say.fill('mine.set', { time: mine }) : t[is.state === 'bad' ? 'mine.bad' : 'mine.hint']]
      })
      input.oninput = () => ctx.act.typed(input.value)
      box.append(el('div', 'mine', label, how, input, el('span', '', t['mine.unit']), hint))
    }
    /* The first choice is what the file says, and it always leads back */
    const says = ctx.answer.saved.index_for_searches, chosen = ctx.answer.program, select = Object.assign(el('select'), { id: 'program', autocomplete: 'off' })
    for (const [value, text] of [['file', says === null ? t['prog.file.unknown'] : words.say.fill('prog.file', { program: t[says ? 'prog.new' : 'prog.old'] })], ['365', t['prog.new']], ['2016', t['prog.old']], ['mac', t['prog.mac']]]) select.append(Object.assign(el('option', '', text), { value, selected: value === chosen }))
    const hint = el('span', 'quiet small', t[chosen === 'file' ? 'prog.hint' : 'prog.changed']); hint.id = 'program-hint'; hint.setAttribute('role', 'status'); select.setAttribute('aria-describedby', 'program-hint'); select.onchange = () => ctx.act.program(select.value)
    box.append(el('div', 'mine program', Object.assign(el('label', '', t['prog.label']), { htmlFor: 'program' }), select, hint)); return box
  }

  /* ---- What to change ---- */
  const CHECK = () => svg(16, ['path', { d: 'M2 8.5 6.2 13 14 3.5', fill: 'none', stroke: 'currentColor', 'stroke-width': '2.4' }])
  const ticks = lists => el('ul', 'checked', ...lists.map(l => el('li', '', CHECK(), ...l)))
  /* Small drawing: twelve rows of formulas, and which numbers each of them reads. [now, cells, then, cells] */
  const upTo = (r, k) => k <= r, all = () => true, DRAW = { grow: [upTo, 78, (r, k) => k === r || k === r - 1, 24], count: [upTo, 78], growany: [upTo, 78], rank: [all, 144], lookup: [(r, k) => k <= [7, 2, 10, 4, 11, 1, 8, 5, 9, 3, 6, 0][r], 78] }; DRAW.simple = DRAW.grow
  function drawing(ctx, reads, key, n) {
    const cells = Array.from({ length: 144 }, (_, i) => { const c = i % 12, r = Math.floor(i / 12); return ['rect', { class: reads(r, ctx.lang === 'ar' ? 11 - c : c) ? 'r' : 'e', x: c * 10, y: r * 10, width: 8, height: 8 }] })
    return el('figure', '', svg(118, ...cells), el('figcaption', '', ctx.words.say.fill(key, { n })))
  }
  function formula(ctx, place, text, copied) {
    const code = ctx.code(text), dd = el('dd', 'bar', el('span', 'place', place), code)
    if (copied) { const b = button('button', ctx.t['todo.copy'], async () => { if (await ctx.copy(code.textContent)) ctx.flash(b, 'todo.copied'); else { getSelection().selectAllChildren(code); ctx.failed() } }); b.dataset.copy = ''; dd.append(b) }
    return dd
  }
  const mini = (cls, letters, below) => el('span', 'mini' + (cls ? ' ' + cls : ''), el('b', '', letters), below)
  /* title, under: what stands in the closed line. rows: [label, ...what stands behind it], a label may be empty */
  function box(ctx, { id, open, sign, title, under, rows, side = [] }) {
    const list = el('dl'), d = el('details', 'todo', el('summary', '', sign, title, arrow(), under), el('div', 'body', list, ...(side.length ? [el('div', 'drawing', ...side)] : [])))
    for (const [label, ...inside] of rows) for (const dd of inside) { const dt = el('dt', dd.classList.contains('bar') ? 'bar-label' : '', dd === inside[0] ? label : ''); list.append(dt, dd) }
    d.id = id; d.open = open; return d
  }
  const say = (...inside) => el('dd', '', ...inside)

  /* Neighbours that make the same search get one box, not five with the same words */
  function together(ctx, list) {
    const { report: r, data } = ctx.answer, out = [], done = new Set(), nr = a => Adapter.number(data.by[a.column].from), next = (a, b) => nr(b) === Adapter.number(data.by[a.column].to) + 1
    for (const a of list) {
      if (done.has(a)) continue
      const same = a.kind === 'helper' ? r.columns.find(c => c.id === a.column).together_with ?? [] : [], all = [a, ...list.filter(b => b !== a && b.kind === a.kind && b.offer.is === a.offer.is && same.includes(b.column) && data.by[b.column].sheet === data.by[a.column].sheet)].sort((x, y) => nr(x) - nr(y))
      const group = all.length > 1 && all.every((b, i) => !i || next(all[i - 1], b)) ? all : [a]; group.forEach(b => done.add(b)); out.push(group)
    }
    return out
  }
  function sum(columns) {
    if (columns.length === 1) return columns[0]
    const add = f => columns.reduce((s, c) => s + f(c), 0), ends = v => [add(c => c.ends[v][0]), columns.some(c => c.ends[v][1] === null) ? null : add(c => c.ends[v][1])]
    return { ...columns[0], to: columns.at(-1).to, heading: '', full: add(c => c.full), edit: add(c => c.edit), ends: { full: ends('full'), edit: ends('edit') } }
  }
  /* A what-if table stands in no column of formulas: its place comes from `beside` */
  function advice(ctx, group, view, i) {
    const a = group[0]
    const { t, words, answer: { report, data, ui } } = ctx, table = a.column ? null : report.beside.find(b => b.kind === 'what_if_table' && b.sheet === a.sheet), id = a.column ?? 'table-' + a.sheet, sheet = table ? a.sheet : Words.place(a.column).sheet
    const c = data.by[id] ? sum(group.map(a => data.by[a.column ?? id])) : { from: table.place.split(':')[0].replace(/\d+/, ''), to: table.place.split(':').at(-1).replace(/\d+/, ''), text: [], said: { [view]: 'worst' } }, name = words.sheetName(data, sheet), total = Picture.marks(data, view), percent = Math.round((c[view] || 0) / (total || 1) * 100)
    const p = lines => lively(ctx, 'p', '', lines, sheet), rows = [[t['todo.why'], say(p(a.why))]], offer = a.offer.is === 'formula' && !c.better ? 'unproven' : a.offer.is, draw = DRAW[a.kind]
    if (c.text[0]) rows.push([t['todo.now'], formula(ctx, c.first, c.text[0])])
    if (offer === 'formula') {
      const { write, cell, fill_to: to } = c.better, ref = ctx.code(`${Words.quoted(name)}!${cell === to ? cell : cell + ':' + to}`), later = [...a.later]
      if (a.warn) rows.push([t['todo.later'], say(el('p', '', el('b', '', ...nodes(ctx, a.warn, sheet))))])
      const steps = el('ol', 'do', el('li', '', ...words.fill(cell === to ? 'todo.step.cell' : 'todo.step.go', { ref })), el('li', '', ...words.fill('todo.step.paste', { keys: ctx.keys('Ctrl+Enter', 'Control+Return') })))
      rows.push([t['todo.instead'], formula(ctx, cell, write, true)], ['', say(p(a.how), steps)])
      rows.push([t['todo.same'], say(el('p', '', t['todo.same.yes']), ticks(a.checked.map(l => nodes(ctx, l, sheet))))])
      if (later.length) rows.push([t['todo.later'], say(p(later))])
    } else if (offer === 'broken') rows.push([t['todo.same'], say(el('p', '', t['todo.same.no']), el('ul', 'checked stands', ...a.broken.map(l => el('li', '', ...nodes(ctx, l, sheet)))), el('p', '', el('b', '', t['todo.same.none'])))])
    else if (offer === 'unproven') rows.push(['', say(el('p', '', t['todo.unproven']))])
    else if (offer === 'help') rows.push([t['todo.helps'], say(p([a.offer.line]))])
    else rows.push(['', say(el('p', '', el('b', '', t['todo.same.none']), ' ', ...(a.offer.line ? nodes(ctx, a.offer.line, sheet) : [])))])
    if (a.sure.length) rows.push([t['todo.sure'], say(el('p', '', ...spaced(a.sure.map(l => /^sure\.(high|mid|low)$/.test(l.key) ? [el('b', '', t[l.key] + '.')] : nodes(ctx, l, sheet)))))])
    const under = ctx.live(el('p'), () => {
      const s = words.speak(data, ctx.own), about = c.heading ? words.fill('todo.for', { heading: el('bdi', '', c.heading), sheet: words.named(name) }) : [words.named(name)], comma = ctx.lang === 'ar' ? '، ' : ', '
      return !c.full && !c.edit ? about : [...about, comma, s.share(percent, c.sure), comma, s.when((c[view] || 0) * (ctx.own?.scale ?? 1), c.sure, c.ends?.[view])]
    })
    const number = el('span', '', !c.full && !c.edit ? '' : (percent < 1 ? '<1' : percent) + '%'); number.dir = 'ltr'
    const d = box(ctx, { id: `todo-${sheet - 1}-${c.from}`, open: ui.open[id] ?? i === 0, sign: mini(c.said[view] === 'worst' ? '' : 'slow', words.say.range(c.from, c.to), number), title: el('h3', '', ...nodes(ctx, a.title, sheet)), under, rows,
      side: draw ? [drawing(ctx, draw[0], 'draw.now', draw[1]), ...(draw[2] && offer === 'formula' ? [drawing(ctx, draw[2], 'draw.then', draw[3])] : [])] : [] })
    d.dataset.todo = table ? `${sheet - 1}-${c.from}` : group.map(a => `${sheet - 1}-${data.by[a.column].from}`).join(' '); d.ontoggle = () => { ui.open[id] = d.open }; return d
  }
  function separator(ctx) {
    const one = v => { const c = el('code', '', `=SUM(A1${v}B1)`); c.dir = 'ltr'; return el('label', '', Object.assign(el('input'), { type: 'radio', name: 'separator', value: v, checked: ctx.state.separator === v, autocomplete: 'off', onchange() { ctx.act.separator(v) } }), c) }
    return el('fieldset', 'separator', el('legend', '', ctx.t['sep.label']), el('span', 'choice', one(','), one(';')))
  }
  function hurry(ctx) { const h = el('h3', '', ctx.t['hurry.head']); h.id = 'hurry'; h.tabIndex = -1; return el('div', 'hurry', h, el('p', '', ctx.t['hurry.do']), el('p', '', ctx.t['hurry.back'])) }
  const again = ctx => el('p', 'again', ...both(ctx.t, 'again.hint'))

  function change(ctx, { head, sub } = {}) {
    const { t, answer: { report: { say: s }, data } } = ctx, view = data.calm[ctx.view] ? data.view : ctx.view, list = s.advice, offers = a => a.offer.is === 'formula', does = list.some(a => offers(a) || a.offer.is === 'help')
    const out = [], things = thing(ctx), quick = data.asked || data.calm.full && data.view === 'full' ? [] : [hurry(ctx)]
    if (s.first.key === 'ans.spread') out.push(part(t['spread.head'], el('div', 'two', el('div', 'hurry', el('h3', '', t['spread.values.head']), el('p', '', t['spread.values'])), ...quick.splice(0))))
    if (list.length || things.length) {
      const marked = list.filter(a => !a.column || data.by[a.column].said[view] === 'worst').length, under = sub ?? (does || things.length ? [t[list.length > 1 && marked === 1 && !things.length && offers(list[0]) ? 'todo.sub' : 'todo.sub.one']] : [])
      out.push(part(head ?? t[does || things.length ? 'todo.head' : 'todo.head.none'], ...(under.length ? [el('p', '', ...under)] : []), ...(list.some(offers) ? [separator(ctx)] : []), el('div', 'todos', ...things, ...together(ctx, list).map((g, i) => advice(ctx, g, view, things.length + i))), again(ctx), ...quick.splice(0)))
    }
    const unknown = data.sheets.flatMap((s, i) => s.columns.filter(c => c.said[view] === 'unknown' && !list.some(a => a.column === c.id)).map(c => [i + 1, s, c]))
    if (unknown.length) out.push(part(t['unknown.head'], el('p', '', t['unknown.text']), el('div', 'todos', ...unknown.slice(0, 12).map(([, s, c]) => el('div', 'todo', el('div', 'head', mini('unknown', ctx.words.say.range(c.from, c.to), el('span', '', '?')),
      el('div', '', el('h3', '', el('bdi', '', c.heading || ctx.words.say.where(s.name, c.from, c.to))), el('p', '', ...ctx.words.fill('unknown.' + c.unknown, { name: ctx.code(c.name) }))))))), el('p', 'again', t['unknown.test']), ...quick.splice(0)))
    if (quick.length) out.push(el('section', 'part', el('div', 'wide', ...quick)))
    return out
  }

  /* ---- The reason stands in the file, but in no column: what to do about it. Only counted, never a time ---- */
  function thing(ctx) {
    const { t, words, answer: { report: r, data } } = ctx, { say: s } = words, key = r.say.first.key, found = id => r.findings.find(f => f.id === id), p = (...inside) => el('p', '', ...inside), ref = (sheet, area) => ctx.code(`${Words.quoted(words.sheetName(data, sheet))}!${area}`)
    const one = (sign, title, under, rows, side) => [box(ctx, { id: 'todo-file', open: true, sign, title: el('h3', '', title), under: el('p', '', ...under), rows, side })]
    if (key === 'ans.heavy') {
      const f = found('copied_colour_rules'), n = s.plural('heavy.rules', f.count), m = s.group(f.different), different = r.colour_rules?.find(x => x.sheet === f.sheet)?.different ?? [], areas = new Set(different.map(x => x.area)), same = areas.size === 1 && different[0].area ? ref(f.sheet, different[0].area) : null, frame = (y, h) => ['rect', { class: 'f', x: 1, y, width: 116, height: h }]
      const rows = [[t['todo.why'], say(p(t['heavy.rules.why']))], [t['heavy.test'], say(p(t['heavy.rules.test']))]]
      if (different.length) rows.push([t['heavy.change'], say(p(s.fill('heavy.rules.keep', { m })), el('table', 'plainer', el('tbody', '', ...different.map(x => el('tr', '', el('td', '', rule(ctx, x)), el('td', '', x.area && !same ? ref(f.sheet, x.area) : ''))))),
        el('ol', 'do', el('li', '', t['heavy.rules.do.1']), el('li', '', ...(same ? words.fill('heavy.rules.do.2', { range: same }) : [t['heavy.rules.do.each'] ?? '']))))])
      rows.push([t['todo.same'], say(p(t['heavy.rules.same']))], [t['todo.sure'], say(p(t['heavy.rules.sure']))])
      const picture = (shapes, text) => el('figure', '', svg(118, ...shapes), el('figcaption', '', t[text])), lines = Array.from({ length: 11 }, (_, i) => ['path', { class: 'l', d: `M0 ${((i + 1) * 9.83).toFixed(2)}h118` }])
      const sign = el('span', 'mini rules', el('b', '', s.group(f.count)), ...Array.from({ length: 3 }, () => el('i')))
      return one(sign, t['heavy.rules.title'], words.fill('heavy.rules.for', { sheet: words.named(words.sheetName(data, f.sheet)), n, m }), rows, [picture(Array.from({ length: 12 }, (_, i) => frame((i * 9.83 + 1).toFixed(2), 7.8)), 'heavy.draw.now'), picture([...lines, frame(1, 116)], 'heavy.draw.then')])
    }
    if (key === 'ans.heavy.file') { const f = found('many_drawings'), sign = el('span', 'mini empty', el('b', '', s.group(f.count)), el('span')); return one(sign, s.fill(f.hidden ? 'heavy.drawings' : 'heavy.drawings.seen', { a: s.group(f.count), m: s.group(f.hidden) }), [], [...(f.hidden ? [[t['todo.why'], say(p(t['heavy.drawings.why']))]] : []), [t['heavy.change'], say(p(t['heavy.drawings.do']))]]) }
    if (key === 'ans.names') {
      const f = found('dead_names'), line = ctx.code('For Each n In ActiveWorkbook.Names: n.Visible = True: Next'), sign = el('span', 'mini empty', el('b', '', s.group(f.count)), el('span'))
      return one(sign, s.fill('also.names', { n: s.group(f.count) }), [], [[t['todo.why'], say(p(t['also.names.why']))], [t['heavy.change'], say(p(...(f.hidden ? words.fill('also.names.hidden', { line }) : [t['also.names.do']])))], [t['todo.same'], say(p(t['also.names.same']))]])
    }
    if (key.startsWith('ans.links')) {
      const f = found('other_workbooks'), far = found('other_workbooks_far_away'), sign = el('span', 'mini empty', el('b', '', s.group(f.count)), el('span')), read = r.columns.filter(c => c.why.code === 'other_workbook').slice(0, 5)
      return one(sign, s.fill('also.links', { n: s.group(f.count) }), [far ? s.fill('also.links.far', { n: s.group(far.count) }) : ''], [[t['todo.why'], say(p(t['also.links.do']), ...(read.length ? [p(...words.fill('also.links.where', { list: words.joined(read.map(c => el('bdi', '', s.where(words.sheetName(data, c.sheet), c.column, c.to_column)))) }))] : []))], [t['todo.helps'], say(p(t['also.links.quick']))]])
    }
    if (key === 'ans.empty') {
      const f = found('empty_cells_at_the_end'), [a, b] = [f.last_real_row, f.last_used_row], n = s.plural('count.rows', b - a), sign = mini('empty', s.group(a + 1), el('span'))
      return one(sign, t['size.empty.title'], words.fill('size.empty.for', { sheet: words.named(words.sheetName(data, f.sheet)), n, part: s.mega(f.unpacked) }), [[t['todo.why'], say(p(t['size.empty.why']))],
        [t['heavy.change'], say(p(...words.fill('size.empty.do', { rows: ref(f.sheet, `${a + 1}:${b}`) }), ' ', t['size.empty.key']), p(...words.fill('size.empty.points', { error: ctx.code('#REF!') })), p(s.fill('size.then', { a: s.mega(r.file.bytes - f.bytes), b: s.mega(r.file.bytes) })))],
        [t['todo.same'], say(p(s.fill('size.empty.same', { a: s.group(a) })))], [t['todo.sure'], say(p(t['size.sure']))]])
    }
    return []
  }
  /* What one colour rule asks. A rule about the value of the cell itself is only a border and a sign, a bar asks nothing */
  const SIGNS = { greaterThan: '>', lessThan: '<', equal: '=', notEqual: '<>', greaterThanOrEqual: '>=', lessThanOrEqual: '<=' }
  function rule(ctx, x) {
    if (!x.formula) return ''
    if (x.kind !== 'cellIs') return ctx.code(x.formula)
    const [a, b] = [x.formula, x.formula_to ?? ''].map(f => f.replace(/^=/, '')); return ctx.code(b ? `${x.operator === 'notBetween' ? '<> ' : ''}${a} – ${b}` : `${SIGNS[x.operator] ?? ''} ${a}`)
  }

  /* A sheet in its true height: the list on top, the coloured empty rows below */
  function tall(ctx) {
    const { t, words: { say: s }, answer: { report: r } } = ctx, f = r.findings.find(f => f.id === 'empty_cells_at_the_end'); if (r.say.first.key !== 'ans.empty' || !f) return null
    const rows = s.plural('count.rows', f.last_used_row - f.last_real_row), used = el('i', 'used'), side = el('div', 'gutter', ...['', 1, s.group(f.last_real_row), s.group(f.last_used_row)].map(x => el('span', '', x))), heads = el('div', 'heads', ...[...'ABCDEFGH'].map(x => el('span', '', x)))
    used.style.height = (f.last_real_row / f.last_used_row * 100).toFixed(2) + '%'; for (const e of [side, heads]) e.setAttribute('aria-hidden', 'true')
    const e = el('div', 'tall', side, el('div', 'sheet-tall', heads, used, el('p', 'ends', s.fill('size.draw.used', { a: s.group(f.last_real_row) })), el('p', 'void', el('b', '', s.fill('size.draw.empty', { n: rows })), el('span', '', s.mega(f.unpacked)))))
    e.setAttribute('role', 'img'); e.setAttribute('aria-label', `${s.fill('size.draw.used', { a: s.group(f.last_real_row) })}. ${s.fill('size.draw.empty', { n: rows })}`)
    return [e, fileLine(ctx, ctx.answer.data, { key: false, sample: ctx.answer.ours })]
  }

  /* ---- What makes the file big, who reads which sheet, what else is there ---- */
  /* A chapter of its own only when the size matters or something can be done about it. Else one closed row: nobody has to read about 100 kB */
  function big(ctx) {
    const { t, words: { say: s }, answer: { report: r } } = ctx, list = r.say.big, most = Math.max(1, ...list.map(b => b.bytes)); if (!list.length) return { chapter: [], rows: [] }
    const head = (key, cls) => { const th = el('th', cls, key ? t[key] : ''); if (key) th.scope = 'col'; return th }
    const first = r.say.first.key
    const rows = list.map(b => { const th = el('th', '', ...nodes(ctx, b.name)), bar = el('i'), open = el('td', 'open', s.mega(b.unpacked)); th.scope = 'row'; bar.style.width = Math.max(.5, b.bytes / most * 100) + '%'; open.dataset.name = t['size.open']; return el('tr', '', th, el('td', 'meter', el('div', '', bar, el('span', '', s.mega(b.bytes)))), open, el('td', 'do', ...(b.name.key === 'size.empty' && first === 'ans.empty' ? [t['size.above']] : b.todo ? nodes(ctx, b.todo) : []))) })
    const body = el('tbody', '', ...(rows.length > 9 ? [...rows.slice(0, 7), rows.at(-1)] : rows)), all = button('plain', s.fill('th.more', { n: rows.length }), () => { body.replaceChildren(...rows); all.remove() })
    const text = s.fill('size.text', { size: s.mega(r.file.bytes), open: s.mega(r.file.unpacked) }), table = [el('table', 'big', el('thead', '', el('tr', '', head('', ''), head('size.disk', 'meter'), head('size.open', 'open'), head('', ''))), body), ...(list.length > 9 ? [all] : []), el('p', 'small quiet', t['size.xlsb'])]
    const matters = r.file.bytes >= 5e6 || r.file.unpacked >= 5e7 || ['ans.empty', 'ans.big'].includes(first) || list.some(b => b.todo && b.todo.key !== 'size.data.do')
    return matters ? { chapter: [part(t['size.head'], el('p', '', text), ...table)], rows: [] } : { chapter: [], rows: [more(ctx, 'big', 'size.head', text.split('. ')[0] + '.', ...table)] }
  }
  function more(ctx, id, head, sub, ...inside) { const d = el('details', 'more', el('summary', '', el('h2', '', ctx.t[head]), el('p', '', ctx.t[sub] ?? sub), arrow()), el('div', 'body', ...inside)), { open } = ctx.answer.ui; d.open = !!open[id]; d.ontoggle = () => { open[id] = d.open }; return d }
  function rest(ctx) {
    const { t, answer: { report: r, data } } = ctx, n = r.sheets.length, size = big(ctx), out = size.rows, row = (a, ...b) => { const th = el('th', '', ...a); th.scope = 'row'; return el('tr', '', th, el('td', '', ...b)) }
    if (n > 1 && r.say.sheets.length >= n) {
      const heads = ['who.head.sheet', 'who.head.by'].map(k => { const th = el('th', '', t[k]); th.scope = 'col'; return th })
      out.push(more(ctx, 'who', 'who.head', 'who.sub', el('table', 'plainer', el('thead', '', el('tr', '', ...heads)), el('tbody', '', ...r.say.sheets.slice(0, n).map((l, i) => row([el('bdi', '', data.sheets[i].name)], ...nodes(ctx, l))))), ...r.say.sheets.slice(n).map(l => el('p', 'small quiet', ...nodes(ctx, l)))))
    }
    if (r.say.also.length) out.push(more(ctx, 'also', 'also.head', 'also.sub', el('table', 'plainer', el('tbody', '', ...r.say.also.map(a => row(nodes(ctx, a.title), ...nodes(ctx, a.text)))))))
    return [...size.chapter, ...(out.length ? [el('section', 'wide mores', ...out)] : [])]
  }
  function outside(ctx) { const b = button('button little', ctx.t['out.show'], ctx.act.outside); b.dataset.steps = ''; return part(ctx.t['out.head'], el('p', '', ctx.t['out.text']), el('p', 'row', b)) }
  function how(ctx) {
    const { t, answer: { data: { state } } } = ctx, one = (head, text) => el('div', '', el('h3', '', t[head]), el('p', '', t[text])), x = state === 'estimate' ? '.estimate' : ''
    const s = part(t['how.head'], el('div', 'how', one('how.count.head', 'how.count'), ...(state === 'none' ? [] : [one('how.price.head' + x, 'how.price' + x)]), one('how.not.head', 'how.not'))); s.id = 'how'; return s
  }

  /* ---- The whole page of one file ---- */
  const INSTEAD = ['ans.fine', 'ans.none', 'ans.hardly', 'ans.fine.rest', 'ans.fine.partly', 'ans.rules'] // the file is most probably not the reason: the steps outside of it stand here, not behind a button
  function page(ctx, { grow }) {
    const { t, answer: { report: { say: s }, data } } = ctx, calm = data.calm.full && data.view === 'full', steps = INSTEAD.includes(s.first.key)
    const acts = [button('button little', t['share.open'], ctx.act.share), ...(s.advice.some(a => a.offer.is === 'formula') ? [button('button little', t['boss.open'], ctx.act.manager)] : [])]; acts[0].dataset.share = ''; if (acts[1]) acts[1].dataset.boss = ''
    return [first(ctx, { head: () => nodes(ctx, s.first), rest: () => spaced(s.then.map(l => nodes(ctx, l))), acts, hurry: !calm && !data.asked }), ...(tall(ctx) ?? picture(ctx, { grow })), times(ctx),
      ...(steps ? Outside.steps(ctx, s.ask) : []), ...change(ctx), ...rest(ctx), ...(steps ? [] : [outside(ctx)]), how(ctx)]
  }
  root.Answer = { page, first, fileLine, times, change, outside, how, whole, button, both, svg, part, nodes }
})(window)
