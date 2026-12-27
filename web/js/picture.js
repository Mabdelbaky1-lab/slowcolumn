/* The picture: a workbook as a sheet whose columns are as wide as the time they make you wait.
   Needs only look.css. Works from left to right and from right to left, with 3 columns and with 3,000. */
(function (root) {
  'use strict'
  const SHOW = 3 // a column that would be narrower than this (px) is put together with its neighbours
  const FULL = 96 // a group that is this wide (px) takes no more neighbours, so that a group can be opened step by step
  const size = small => small ? { gap: 4, strip: 36, tab: 26, low: 9, pad: 6, row: 26 } : { gap: 6, strip: 26, tab: 34, low: 10, pad: 9, row: 28 }

  /* What is marked. In the tool the engine has decided it: `said` stands at each column. The rule below that is only for the design pages, whose data are invented. */
  function marks(result, view) {
    const all = result.sheets.flatMap(s => s.columns), time = c => c[view] || 0
    const total = all.reduce((a, c) => a + time(c), 0), most = Math.max(...all.map(time))
    if (all.some(c => c.said)) { for (const c of all) c.mark = c.said?.[view] ?? ''; return total }
    for (const c of all) c.mark = c.unknown ? 'unknown' : ''
    if (view === 'edit') { for (const c of all) c.mark = c.starts ? 'worst' : c.repeated && time(c) >= total * .05 ? 'slow' : c.mark; return total }
    if (total < 1 || most < total * .1) return total
    for (const c of all) if (!c.unknown && time(c) >= .3) c.mark = time(c) >= most * .8 ? 'worst' : time(c) >= total * .05 ? 'slow' : ''
    return total
  }

  const number = l => [...l].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0)
  const wide = c => number(c.to) - number(c.from) + 1 // how many real columns stand in one block
  const block = c => ['', '.block.pair'][wide(c) - 1] ?? '.block' // which form of a text fits. Arabic has a form of its own for two

  /* Pure arithmetic, no page needed: which boxes, in which order, how wide. The widths always add up to `width`.
     only: a Set of columns when just a part is shown. even: all columns equally wide. */
  function layout(result, width, { view = 'full', only = null, small = false, even = false } = {}) {
    const S = size(small), time = c => (even ? wide(c) : c[view] || 0)
    const sheets = result.sheets.map((s, i) => ({ sheet: s, i, items: s.columns.filter(c => !only || only.has(c)).map(c => ({ columns: [c], time: time(c), count: wide(c), mark: c.mark, unknown: !!c.unknown && !even })) })).filter(s => s.items.length)
    const total = sheets.reduce((a, s) => a + s.items.reduce((b, x) => b + x.time, 0), 0) || 1
    const join = (a, b) => ({ columns: a.columns.concat(b.columns), time: a.time + b.time, count: a.count + b.count, mark: '', unknown: false, group: true })
    const px = x => x.time / total * width, quiet = x => !x.unknown && !x.mark

    // 1. Small sheets that stand next to each other become one box
    const parts = []
    for (const s of sheets) {
      const w = s.items.reduce((a, x) => a + px(x), 0), before = parts.at(-1)
      const tiny = sheets.length > 1 && w < S.tab && s.items.every(quiet)
      if (tiny) { const one = s.items.reduce(join); if (before && before.tiny && px(before.items[0]) < FULL) { before.sheets.push(s); before.items = [join(before.items[0], one)] } else parts.push({ tiny, sheets: [s], items: [{ ...one, group: true }] }) }
      else {
        // 2. Narrow columns that stand next to each other become one box
        const items = []
        for (const x of s.items) { const last = items.at(-1); if (quiet(x) && px(x) < SHOW && last && last.low && px(last) < FULL) items[items.length - 1] = { ...join(last, x), low: true }; else items.push({ ...x, low: quiet(x) && px(x) < SHOW }) }
        parts.push({ tiny, sheets: [s], items })
      }
    }
    // 3. Widths. What is too narrow to be seen gets a smallest width, the rest shares what is left
    const boxes = parts.flatMap(p => p.items), space = width - S.gap * (parts.length - 1)
    const lows = boxes.filter(x => quiet(x) && px(x) < S.low).length, low = Math.min(S.low, space * .16 / Math.max(1, lows))
    const seen = Math.min(S.strip, space * .5 / Math.max(1, boxes.filter(x => !quiet(x)).length)) // marked and unknown columns take at most half of the picture for being seen
    let fixed = 0, free = 0
    for (const x of boxes) {
      x.least = quiet(x) ? low : seen
      x.w = 0
    }
    for (let again = true, round = 0; again && round < 9; round++) { // whoever falls below the smallest width is taken out of the sharing
      again = false; fixed = 0; free = 0
      for (const x of boxes) if (x.held) fixed += x.least; else free += x.time
      for (const x of boxes) if (!x.held && (x.unknown || x.time / (free || 1) * (space - fixed) < x.least)) { x.held = true; again = true }
    }
    for (const x of boxes) x.w = x.held ? x.least : x.time / (free || 1) * (space - fixed)
    // 4. Whole pixels that add up exactly, and whole percents
    whole(boxes, 'w', 'px', Math.round(space)); if (!even) percents(boxes, total)
    for (const p of parts) p.percent = even ? 0 : p.tiny ? p.items[0].percent : Math.round(p.items.reduce((a, x) => a + x.time, 0) / total * 100) // the same number at every width
    return { parts, gap: S.gap, total: even ? 0 : total }
  }
  function whole(list, from, to, sum) {
    let left = sum
    for (const x of list) { x[to] = Math.floor(x[from]); left -= x[to] }
    for (const x of [...list].sort((a, b) => (b[from] - b[to]) - (a[from] - a[to]))) { if (left <= 0) break; x[to]++; left-- }
  }

  /* A single column shows the same percent everywhere: in the picture, in the advice, in the table, on the card and in the command line.
     Only the groups take a percent more or less, so that all together make 100 wherever that is possible. */
  function percents(boxes, total) {
    let left = 100; for (const x of boxes) { x.part = x.time / total * 100; x.percent = Math.round(x.part); left -= x.percent }
    const groups = boxes.filter(x => x.group && x.time > 0).sort((a, b) => (left > 0 ? 1 : -1) * ((b.part - b.percent) - (a.part - a.percent)))
    for (const x of groups) { if (!left) break; const by = Math.sign(left); if (x.percent + by < 0) continue; x.percent += by; left -= by }
  }

  /* Times are never shown more exactly than they are known */
  function round(s) { return s < 1 ? 0 : s < 9.5 ? Math.round(s) : s < 57.5 ? Math.round(s / 5) * 5 : s < 600 ? Math.round(s / 60) * 60 : 601 }

  /* The only door for everything that leaves the page: the card, the question for the IT team, the page for the manager without names.
     It copies what is allowed, field by field, and nothing else. A new field of the engine is therefore private until somebody writes it down here.
     names: 'none' (numbers, column letters, known words), 'names' (also names of sheets and headings). Formulas never pass. */
  function outside(result, t, { names = 'none' } = {}) {
    const n = x => typeof x === 'number' && Number.isFinite(x) ? x : 0, letter = x => /^[A-Z]{1,3}$/.test(x) ? x : 'A', one = (x, list) => list.includes(x) ? x : list[0], own = names === 'names'
    const calm = s => String(s ?? '').replace(/[\u0000-\u001F\u007F-\u009F\u200B-\u200F\u2028-\u202E\u2060-\u2069\uFEFF]/g, ' ').trim().slice(0, 80) // no sign that turns or breaks a line
    const column = c => ({ from: letter(c.from), to: letter(c.to), formulas: n(c.formulas), full: n(c.full), edit: n(c.edit), starts: !!c.starts, repeated: !!c.repeated, unknown: !!c.unknown, sure: one(c.sure, ['low', 'mid', 'high']), kind: Object.hasOwn(t, 'kind.' + c.kind) ? String(c.kind) : '', heading: own ? calm(c.heading) : '', ...(c.said ? { said: { full: one(c.said.full, ['', 'worst', 'slow', 'unknown']), edit: one(c.said.edit, ['', 'worst', 'slow', 'unknown']) } } : {}) })
    return { own, felt: one(result.felt, ['', 'perhaps']), prices: one(result.prices, ['', 'estimate']), spread: Array.isArray(result.spread) ? result.spread.map(n) : null, formulas: n(result.formulas), open: n(result.open), more: !!result.more, partly: n(result.partly), file: { bytes: n(result.file.bytes) },
      rules: result.rules ? { n: n(result.rules.n) } : null, empty: result.empty ? { open: n((result.big || []).find(b => b.kind === 'empty')?.open) } : null,
      sheets: result.sheets.map((s, i) => ({ name: own ? calm(s.name) : t['card.sheet'].replace('{i}', i + 1), rtl: !!s.rtl, columns: s.columns.map(column) })) }
  }

  const NB = '\u00A0', keep = s => s.replace(/ \{(col2?)\}/g, NB + '{$1}') // a space that does not break: "column I", "10 seconds"
  function speak(t, spread = null) { // t: the texts of one language. spread: [shortest, longest] as factors, when the time is not known better than that
    const lang = t['nav.other'] === 'English' ? 'ar' : 'en', rule = new Intl.PluralRules(lang), group = n => Math.round(n).toLocaleString('en-US')
    const plural = (key, n) => { const r = rule.select(n), k = [r, r === 'zero' ? 'other' : r, 'many', 'other', 'few'].map(x => `${key}.${x}`).find(x => x in t); return t[k].replace('{n} ', '{n}' + NB).replace('{n}', group(n)) }
    const fill = (key, holes = {}) => keep(t[key]).replace(/\{(\w+)\}/g, (m, h) => h in holes ? holes[h] : m)
    const known = s => { const r = round(s); return r === 0 ? t['time.under'] : r > 600 ? t['time.over'] : r < 60 ? plural('time.s', r) : plural('time.m', r / 60) }
    const bare = s => known(s).replace(/^(about|نحو) /, '') // "10 seconds", in Arabic in the form that stands after "from" and "to"
    // Six is half as long to three times as long: up to there one number with "about" is honest. Wider than that both ends are shown.
    const span = (least, most) => { const a = round(least), b = round(most); return a === b || most <= least * 6 ? known(Math.sqrt(least * most)) : !a ? fill('time.upto', { b: bare(most) }) : fill('time.range', { a: a < 60 && b < 60 ? group(a) : bare(least), b: bare(most) }) }
    const time = s => me.spread && round(s * me.spread[1]) > 0 ? span(s * me.spread[0], s * me.spread[1]) : known(s)
    const plain = s => { const r = Math.min(600, Math.max(1, round(s) || 1)); return r < 60 ? plural('plain.s', r) : plural('plain.m', r / 60) } // without "about"
    const range = (a, b) => a === b ? a : a + '\u2060–\u2060' + b // no line break inside B–M
    const where = (sheet, a, b) => fill(a === b ? 'say.column' : wide({ from: a, to: b }) === 2 ? 'say.columns.pair' : 'say.columns', { sheet, col: range(a, b) })
    const mark = s => lang === 'ar' ? s.replace(/\d+%/g, '\u200E$&\u200E') : s // 62% keeps its order inside an Arabic sentence
    const share = (n, sure) => mark(sure === 'low' && n < 90 ? (n < 1 ? t['share.more.little'] : fill('share.more', { share: fill('share.about', { n }) })) : n < 1 ? t['share.under'] : fill('share.about', { n }))
    const when = (s, sure) => sure !== 'low' || me.spread ? time(s) : round(s) < 1 ? t['time.more.little'] : fill('time.more', { time: time(s) }) // a column that we are not sure about: never less than this
    const mega = b => b >= 1e6 ? fill('size.mb', { n: (b / 1e6).toFixed(b < 1e8 ? 1 : 0).replace(/\.0$/, '') }) : fill('size.kb', { n: Math.max(1, Math.round(b / 1e3)) })
    const me = { spread, t, lang, group, plural, fill, time, span, when, plain, range, where, share, mega }
    return me
  }

  /* A long formula may only break behind , ; ( * + & = < > and never inside a reference, a name or a text */
  function pieces(f) {
    const out = ['']; let inside = ''
    for (let i = 0; i < f.length; i++) {
      const c = f[i]; out[out.length - 1] += c
      if (inside) { if (c === inside) inside = '' } else if (c === '"' || c === "'") inside = c
      else if (i && i < f.length - 1 && ',;(*+&=<>'.includes(c) && !'=<>'.includes(f[i + 1])) out.push('')
    }
    return out
  }
  /* A name or a text with Arabic or Hebrew letters stands in its own <bdi>. Without it the digits behind it jump to its other side */
  const RTL = /[\u0590-\u08FF\uFB1D-\uFDFF\uFE70-\uFEFC]/
  function runs(f) { // [text, own direction?]
    const out = [], put = (s, own) => { if (!s) return; if (!own && out.length && !out.at(-1)[1]) out.at(-1)[0] += s; else out.push([s, own]) }
    for (const [w] of f.matchAll(/'[^']*'|"[^"]*"|[\p{L}\p{N}_.]+|[^\p{L}\p{N}_.'"]+|./gsu)) {
      if (!RTL.test(w)) put(w, false)
      else if (/^(['"]).*\1$/s.test(w)) { put(w[0], false); put(w.slice(1, -1), true); put(w[0], false) }
      else put(w, true)
    }
    return out
  }
  const nodes = f => runs(f).map(([s, own]) => own ? element('bdi', '', s) : document.createTextNode(s))
  function write(host, f) { host.replaceChildren(...pieces(f).flatMap((p, i) => { const s = element('span', p.length > 32 ? 'long' : ''); s.append(...nodes(p)); return i ? [document.createElement('wbr'), s] : [s] })) }

  function element(tag, name, text) { const e = document.createElement(tag); if (name) e.className = name; if (text !== undefined) e.textContent = text; return e }

  function draw(host, result, texts, o = {}) {
    const say = speak(texts, o.scale ? null : result.spread), { t } = say, pen = document.createElement('canvas').getContext('2d')
    let small, now, buttons = []; const steps = [] // steps: the parts that were opened, the last one is shown
    const line = o.line, family = getComputedStyle(host).fontFamily
    const long = (text, font) => { pen.font = `${font} ${family}`; return pen.measureText(text).width }

    const letters = (x, part) => part.tiny ? '' : say.range(x.columns[0].from, x.columns.at(-1).to), fits = (x, part, size = 14) => long(letters(x, part), `600 ${size}px`) + (size < 14 ? 5 : 8) <= x.px
    function box(x, part, S, named) {
      const c = x.columns[0], end = x.columns.at(-1), sheet = part.sheets[0].sheet, room = x.px - 2 * S.pad
      const b = element('button', 'col' + (x.mark ? ' ' + x.mark : '') + (x.unknown ? ' unknown' : '') + (x.group && x.count > 1 ? ' group' : ''))
      b.type = 'button'; b.style.width = x.px + 'px'; b.style.setProperty('--n', Math.min(x.count, 60))
      const put = (name, text, font, more = 0) => { const fits = text && long(text, font) + more <= room; b.append(element('span', name, fits ? text : '')); return fits }
      const little = x.mark && !fits(x, part) && fits(x, part, 12); b.append(element('span', 'letter' + (little ? ' little' : ''), named && (little || fits(x, part)) ? letters(x, part) : ''))
      if (x.unknown) b.append(element('span', 'ask', '?'))
      else if (!x.group) {
        if (!o.quiet) put('heading', c.heading, '14px')
        const f = o.quiet ? [] : c.text || [], full = f.length && Math.max(...f.map(s => long(s, '14px'))) <= room
        for (let i = 0; i < 3; i++) { const s = element('span', 'formula'); s.append(...nodes(full ? f[i] : i === 0 && !o.quiet && c.short && long(c.short, '14px') <= room ? c.short : '')); s.dir = 'ltr'; b.append(s) }
      }
      if (!x.unknown && !o.quiet) {
        const big = small ? '600 24px' : '600 32px', p = x.percent + '%', foot = element('span', 'percent')
        if (x.percent > 0 && long(p, big) <= room) { foot.append(element('b', '', p)); const s = say.when((o.scale || 1) * x.time, c.sure); if (!small && x.mark && long(p, big) + 12 + long(s, '14px') <= room) foot.append(element('span', 'seconds', s)) }
        else if (x.percent > 0 && long(p, '600 14px') + 4 <= x.px) foot.append(element('b', 'low', p))
        b.append(foot)
      }
      const seconds = say.when((o.scale || 1) * x.time, x.group ? '' : c.sure), share = say.share(x.percent, x.group ? '' : c.sure), formulas = x.columns.reduce((a, k) => a + k.formulas, 0)
      const name = part.tiny ? say.plural('count.sheets', part.sheets.length) : say.where(sheet.name, c.from, end.to)
      const words = [name, !x.group && c.heading, x.unknown ? t['pic.unknown'] : o.quiet ? '' : say.fill('say.share', { share }), !x.unknown && x.time > 0 && !o.quiet ? seconds : '', formulas ? say.plural('say.formulas', formulas) : t['say.formulas.none'], x.mark === 'worst' ? t[o.view === 'edit' ? 'pic.starts' : 'pic.worst'] : ''].filter(Boolean)
      b.setAttribute('aria-label', words.join(', ').replace(/, /g, say.lang === 'ar' ? '، ' : ', '))
      b.data = { x, part, name, words, advice: !x.group && c.kind ? part.sheets[0].i + '-' + c.from : '' }
      return b
    }

    function show(first) {
      const w = host.clientWidth; if (!w) return
      small = w < 700; const S = size(small), side = small ? 0 : 40
      now = layout(result, w - side - (o.inset || 0), { view: o.view || 'full', only: steps.length ? steps.at(-1).columns : null, small, even: o.even || o.quiet })
      host.classList.toggle('small', small); host.replaceChildren(); buttons = []
      if (side) { const g = element('div', 'gutter'); g.setAttribute('aria-hidden', 'true'); for (const n of ['', 1, 2, 3, 4, '', '']) g.append(element('span', '', n)); host.append(g) }
      const named = !(o.quiet || o.even) || now.parts.every(p => p.items.every(x => fits(x, p))) // columns of one width: all letters or none
      for (const part of now.parts) {
        const s = element('div', 'sheet'), cols = element('div', 'cols'); s.style.width = part.items.reduce((a, x) => a + x.px, 0) + 'px'
        const rtl = part.sheets[0].sheet.rtl; cols.dir = rtl ? 'rtl' : 'ltr'
        for (const x of part.items) { const b = box(x, part, S, named); cols.append(b); buttons.push(b) }
        const wide = s.style.width.slice(0, -2) - 2 * S.pad, label = part.tiny ? (part.sheets.length > 1 ? say.plural('count.sheets', part.sheets.length) : part.sheets[0].sheet.name) : part.sheets[0].sheet.name
        const tab = element('button', 'tab'); tab.type = 'button'; tab.append(element('span', 'name', long(label, '600 14px') <= wide || (!part.tiny && wide >= 40) ? label : ''))
        if (!o.quiet && part.percent > 0 && long(label, '600 14px') + 10 + long(part.percent + '%', '14px') <= wide) tab.append(element('span', '', part.percent + '%'))
        tab.setAttribute('aria-label', label + (o.quiet ? '' : (say.lang === 'ar' ? '، ' : ', ') + say.share(part.percent)))
        tab.data = { part, name: label, words: [label, ...(o.quiet ? [] : [say.fill('say.share', { share: say.share(part.percent) }), say.time((o.scale || 1) * part.items.reduce((a, x) => a + x.time, 0))])], tab: true }
        s.append(cols, tab); host.append(s); buttons.push(tab)
      }
      const start = buttons.find(b => b.data.x && b.data.x.mark === 'worst') || buttons[0]
      buttons.forEach(b => { b.tabIndex = b === start ? 0 : -1; b.addEventListener('pointerenter', () => tell(b)); b.addEventListener('focus', () => tell(b)); b.addEventListener('click', () => act(b)) })
      if (first) grow()
    }

    /* The one movement of the page: from equal columns to their true width */
    function grow() {
      if (o.quiet || o.even || matchMedia('(prefers-reduced-motion: reduce)').matches) return
      const all = [...host.querySelectorAll('.col')], sum = all.reduce((a, b) => a + b.data.x.count, 0), width = all.reduce((a, b) => a + b.data.x.px, 0)
      host.classList.add('still')
      for (const s of host.querySelectorAll('.sheet')) { const w = [...s.querySelectorAll('.col')].map(b => b.data.x.count / sum * width); s.goal = s.style.width; s.style.width = w.reduce((a, b) => a + b, 0) + 'px'; [...s.querySelectorAll('.col')].forEach((b, i) => { b.goal = b.style.width; b.style.width = w[i] + 'px' }) }
      host.offsetWidth; host.classList.remove('still'); host.classList.add('moving')
      for (const e of host.querySelectorAll('.sheet, .col')) e.style.width = e.goal
      setTimeout(() => host.classList.remove('moving'), 750)
    }

    function tell(b) {
      if (!line) return
      line.replaceChildren(); const d = b.data, c = d.x && !d.x.group ? d.x.columns[0] : null
      const head = element('b'); head.append(element('bdi', '', d.words[0])); line.append(head)
      for (const w of d.words.slice(1)) line.append(element('bdi', '', w))
      if (c && c.unknown) line.append(element('bdi', '', say.fill('unknown.' + c.unknown, { name: c.name })))
      if (d.advice && document.getElementById('todo-' + d.advice)) { const a = element('a', '', t['pic.goto']); a.href = '#todo-' + d.advice; line.append(a) }
      for (const x of host.querySelectorAll('.here')) x.classList.remove('here'); b.classList.add('here')
    }
    function act(b) {
      tell(b)
      const d = b.data, columns = d.tab || d.part.tiny ? d.part.items.flatMap(x => x.columns) : d.x.group ? d.x.columns : null
      if (columns && columns.length > 1 && now.parts.flatMap(p => p.items).length > d.part.items.length * (d.tab ? 1 : 0) + (d.tab ? 0 : 1) && columns.some(c => c[o.view || 'full'] > 0)) { steps.push({ columns: new Set(columns), name: d.name }); zoomed() }
      else if (d.advice && !matchMedia('(pointer: coarse)').matches) { const a = document.getElementById('todo-' + d.advice); if (a) { a.open = true; a.scrollIntoView({ block: 'start', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }) } }
    }
    function zoomed() { show(); if (o.zoomed) o.zoomed(steps.map(s => s.name)); (buttons.find(b => b.tabIndex === 0) || buttons[0]).focus({ preventScroll: true }) }
    function back(all) { if (all) steps.length = 0; else steps.pop(); zoomed() }

    host.addEventListener('keydown', e => {
      const at = buttons.indexOf(document.activeElement); if (at < 0) return
      const rtl = getComputedStyle(host).direction === 'rtl', tabs = buttons.filter(b => b.data.tab), cols = buttons.filter(b => !b.data.tab), b = buttons[at]
      const row = b.data.tab ? tabs : [...cols].sort((x, y) => x.getBoundingClientRect().left - y.getBoundingClientRect().left)
      const seen = b.data.tab && rtl ? [...row].reverse() : row, k = seen.indexOf(b)
      const to = { ArrowRight: seen[k + 1], ArrowLeft: seen[k - 1], ArrowDown: b.data.tab ? null : tabs.find(x => x.data.part === b.data.part), ArrowUp: b.data.tab ? (cols.includes(b.from) ? b.from : cols.find(x => x.data.part === b.data.part)) : null, Home: rtl ? seen.at(-1) : seen[0], End: rtl ? seen[0] : seen.at(-1) }[e.key]
      if (e.key === 'Escape' && steps.length) { e.preventDefault(); back(); return }
      if (e.key === 'ArrowDown' && to) to.from = b // so that "up" leads back to the same column
      if (to) { e.preventDefault(); buttons.forEach(x => { x.tabIndex = -1 }); to.tabIndex = 0; to.focus() }
    })

    host.setAttribute('role', 'group')
    result.total = marks(result, o.view || 'full'); if (o.quiet) for (const s of result.sheets) for (const c of s.columns) c.mark = '' // nothing is blamed before the answer is there
    const n = result.sheets.reduce((a, s) => a + s.columns.reduce((b, c) => b + wide(c), 0), 0)
    host.setAttribute('aria-label', say.fill('pic.name', { columns: say.plural('count.columns', n), sheets: say.plural('in.sheets', result.sheets.length) }))
    show(true)
    let width = host.clientWidth
    new ResizeObserver(() => { if (host.clientWidth !== width) { width = host.clientWidth; show() } }).observe(host)
    return { back, show, setScale(s, own) { o.scale = s; say.spread = own ? null : result.spread || null; show() } }
  }

  /* The same as a table: every column with formulas, the slowest first */
  function table(result, texts, o = {}) {
    const say = speak(texts, o.own ? null : result.spread), { t } = say, view = o.view || 'full', total = marks(result, view), body = element('tbody'), rows = []
    for (const s of result.sheets) for (const c of s.columns) if (c.formulas) rows.push([s, c])
    rows.sort((a, b) => (b[1].unknown ? 1 : 0) - (a[1].unknown ? 1 : 0) || (b[1][view] || 0) - (a[1][view] || 0))
    const e = element('table', 'numbers'), head = element('tr')
    for (const h of ['sheet', 'column', 'heading', 'formulas', 'share', 'time', 'sure']) { const th = element('th', h === 'formulas' ? 'n' : '', t['th.' + h]); th.scope = 'col'; head.append(th) }
    const thead = element('thead'); thead.append(head)
    for (const [s, c] of rows.slice(0, o.most || 50)) {
      const tr = element('tr', c.mark), share = (c[view] || 0) / total * 100
      const cells = [s.name, say.range(c.from, c.to), c.heading, say.group(c.formulas), c.unknown ? '?' : say.share(Math.round(share), c.sure), c.unknown ? '?' : say.when((o.scale || 1) * (c[view] || 0), c.sure), t['sure.' + c.sure]]
      cells.forEach((x, i) => { const td = element(i === 1 ? 'th' : 'td', i === 3 ? 'n' : ''); if (i === 1) td.scope = 'row'; td.append(element('bdi', '', x)); tr.append(td) })
      body.append(tr)
    }
    e.append(thead, body); const all = element('div'); all.append(e)
    if (rows.length > (o.most || 50)) { const more = element('button', 'plain', say.fill('th.more', { n: say.group(rows.length) })); more.type = 'button'; more.addEventListener('click', () => { all.replaceWith(table(result, texts, { ...o, most: Infinity })) }); all.append(more) }
    all.append(element('p', 'small quiet', rows.length > (o.most || 50) ? say.fill('th.note.part', { n: say.group(o.most || 50), all: say.plural('count.columns', rows.length) }) : t['th.note'])); return all
  }

  root.Picture = { draw, table, outside, layout, marks, speak, round, wide, block, pieces, runs, write, keep, letters: number }
})(typeof window === 'undefined' ? globalThis : window)
if (typeof module !== 'undefined') module.exports = globalThis.Picture
