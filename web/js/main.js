/* The page. It keeps one `state`, and `render` draws the screen that belongs to it, in the language that is chosen: so another language never loses anything.
   Screens: home, answer, pair (two versions of one file), outside (the steps outside of the file), manager, mistake. While a file is read, `state.reading` stands above all of them.
   Nothing is stored, nothing is sent, and no word of a file reaches the title or the address: the one function that sets them (browser) takes only our own words. */
(function () {
  'use strict'
  if (window.tooOld) return
  const $ = (s, e = document) => e.querySelector(s), read = id => JSON.parse(document.getElementById(id).textContent), TEXTS = read('texts'), PAGES = read('pages'), { button } = Answer
  const { kind: KIND, lang: FIXED } = document.body.dataset // which page this is, and its language when the address says it
  const MAC = /Mac/.test(navigator.platform), WINDOWS = /Win/.test(navigator.platform), bytes64 = s => Uint8Array.from(atob(s), c => c.charCodeAt(0))
  const askEngine = engineWith(bytes64(MODULE), WORKER), asked = new URLSearchParams(location.search).get('lang')
  let lang = Object.hasOwn(PAGES, asked) ? asked : FIXED || (/^ar\b/i.test(navigator.language) ? 'ar' : 'en')
  const state = { screen: 'home', ready: false, answer: null, pair: null, problem: null, reading: null, typed: '', basis: null, separator: ',', chosen: Outside.fresh(), names: true, often: '' }
  let question = null, turn = 0

  /* Texts are measured, so the fonts must be there first. The Arabic ones too, because a workbook can have Arabic headings on an English page */
  const fonts = Promise.all(['400 14px Plex', '600 14px Plex'].map(f => document.fonts.load(f, 'aب'))).catch(() => {})
  const files = Object.assign(el('input'), { type: 'file', id: 'file', accept: '.xlsx,.xlsm', multiple: true, hidden: true }), status = el('p', 'said'); status.setAttribute('role', 'status'); document.body.append(files, status)
  for (const e of document.querySelectorAll('body > #file, body > .said, body > .hold, body > dialog')) if (e !== files && e !== status) e.remove() // left over in a page that was saved with an answer in it
  const choose = () => files.click(); files.onchange = () => { const list = [...files.files]; files.value = ''; if (list.length) run(list) }

  /* ---- One line for everything that just happened: read out, and shown when something did not work ---- */
  const tell = (text, shown) => { ($('dialog[open]') ?? document.body).append(status); status.classList.toggle('shown', !!shown && !!text); status.textContent = text }
  const own = new WeakMap() // the own words of each button, so that a second click within two seconds does not keep "Copied" for ever
  function flash(b, key) { if (!own.has(b)) own.set(b, { text: b.textContent }); const w = own.get(b); clearTimeout(w.timer); b.textContent = TEXTS[lang][key]; tell(TEXTS[lang][key]); w.timer = setTimeout(() => { b.textContent = w.text; own.delete(b) }, 2000) }
  const failed = () => tell(TEXTS[lang]['copy.failed'].replace('{keys}', MAC ? 'Command+C' : 'Ctrl+C'), true)
  /* true only when the text is really in the clipboard. The help field stands inside an open window, because outside of it nothing can be selected */
  async function copy(text) {
    try { await navigator.clipboard.writeText(text); return true } catch { /* the old way */ }
    const f = Object.assign(el('textarea', 'aside'), { value: text, readOnly: true }), was = document.activeElement, room = $('dialog[open]') ?? document.body; let ok = false
    room.append(f); f.select(); try { ok = document.execCommand('copy') } catch { /* stays false */ } f.remove(); was?.focus?.({ preventScroll: true }); return ok
  }
  /* In a part of the world the parts of a formula are separated with a semicolon. Commas inside a text, a sheet name or a list {1,2} stay */
  function separated(f) { if (state.separator === ',') return f; let inside = '', deep = 0; return [...f].map(c => { if (inside) { if (c === inside) inside = '' } else if (c === '"' || c === "'") inside = c; else if (c === '{') deep++; else if (c === '}') deep--; else if (c === ',' && !deep) return ';'; return c }).join('') }

  /* ---- What the parts of the page get ---- */
  function context() {
    const { answer, pair } = state, t = TEXTS[lang], lives = [], codes = [], mine = ++turn
    const typed = () => { if (!state.basis) return null; const is = Own.typed(state.typed, state.basis); return is.state === 'fits' ? is : null }
    const code = f => { const c = el('code', 'f'); c.dir = 'ltr'; Picture.write(c, separated(f)); codes.push([c, f]); return c }
    const ctx = { t, lang, mac: MAC, state, answer, view: answer && (pair && state.screen !== 'answer' ? pair.view : answer.view), own: typed(), again: [], code, copy, flash, failed, tell, status, words: Words(t, { code }), both: key => Answer.both(t, key),
      live(e, make) { const f = () => e.replaceChildren(...make()); lives.push(f); f(); return e },
      keys(windows, mac) { const e = el('span', 'keys', MAC ? mac : windows); e.dir = 'ltr'; return e },
      ready(f) { fonts.then(() => { if (mine === turn) f() }) }, // not when something else is on the page by now
      act: {
        typed(text) { state.typed = text; ctx.own = typed(); for (const f of [...lives, ...ctx.again]) f() },
        separator(v) { state.separator = v; for (const [c, f] of codes) Picture.write(c, separated(f)) },
        view(v) { answer.view = v; answer.ui.steps.length = 0; render({ grow: true }) },
        program(p) { run([answer.file], { again: true, program: p, ours: answer.ours, example: answer.example }) },
        outside() { go('outside') }, manager() { go('manager') }, back() { go(pair ? 'pair' : 'answer') },
        share() { const p = pair; Share.open(ctx, p && p.better !== 'same' ? { view: p.view, before: p.before.data, lines: [{ key: 'card.head.after', with: { time: Compare.words(ctx, p).value(p.after), before: Compare.words(ctx, p).value(p.before) } }] } : { view: answer.data.view, lines: answer.report.say.card }) },
        language: () => language(),
      } }
    return ctx
  }

  /* ---- The frame of every screen ---- */
  /* The only place that tells the browser something about this page. Both stand in its history, so only words of ours */
  function browser(address) { document.title = `${TEXTS[lang]['app.name']}: ${TEXTS[lang][KIND === 'practice' ? 'practice.head' : 'start.head']}`; if (address && location.protocol !== 'file:') history.replaceState(history.state, '', '?lang=' + lang) }
  function language() { lang = lang === 'ar' ? 'en' : 'ar'; browser(true); render() }
  function go(screen) { state.screen = screen; render(); step(); scrollTo(0, 0); $('h1')?.focus({ preventScroll: true }) }
  /* The Back button of the browser goes one screen back and never out of the page with an answer in it. The history gets the name of a screen, nothing else */
  function step() { if (history.state?.screen !== state.screen) try { history.pushState({ screen: state.screen }, '') } catch { /* a browser that allows no steps here: then Back leaves the page, as everywhere */ } }
  addEventListener('popstate', e => {
    question?.stop(); $('dialog[open]')?.close(); const to = e.state?.screen ?? 'home', there = to === 'home' || (to === 'mistake' ? state.problem : to === 'pair' ? state.pair : state.answer)
    state.screen = there ? to : state.answer ? state.pair ? 'pair' : 'answer' : 'home'; render(); scrollTo(0, 0)
  })
  function home() { question?.stop(); question = null; Object.assign(state, { screen: 'home', answer: null, pair: null, problem: null, reading: null, typed: '', basis: null, chosen: Outside.fresh() }); render(); step(); scrollTo(0, 0) }

  function render({ grow = false } = {}) {
    if (state.screen === 'home' && !state.reading && KIND === 'practice' && lang !== FIXED) { lang = FIXED; browser(true) } // the files inside this page are in this language
    const was = document.activeElement, same = was?.id ? '#' + was.id : was?.name ? `[name="${was.name}"][value="${was.value}"]` : '', { scrollY: y } = window, ctx = context(), screen = state.reading ? 'reading' : state.screen
    document.documentElement.lang = lang; document.documentElement.dir = lang === 'ar' ? 'rtl' : 'ltr'; document.documentElement.classList.toggle('paper', screen === 'manager'); browser()
    const inside = SCREENS[screen](ctx, { grow }), box = document.createElement('template'); box.innerHTML = PAGES[lang]; const frame = box.content // ours, made when the page was built. Nothing out of a file ever goes through innerHTML
    if (screen === 'manager') { frame.querySelector('main').replaceChildren(...inside); frame.querySelector('header').remove(); frame.querySelector('footer').remove() }
    else if (inside) frame.querySelector('main').replaceChildren(...inside)
    document.body.querySelectorAll('body > header, body > .tools, body > main, body > #far, body > footer').forEach(e => e.remove()); document.body.prepend(frame)
    for (const e of document.querySelectorAll('[data-grow]')) e.style.flexGrow = e.dataset.grow
    for (const e of MAC ? document.querySelectorAll('[data-mac]') : []) e.textContent = e.dataset.mac
    if (screen !== 'manager') header(screen)
    if (screen === 'home') (KIND === 'practice' ? practice : start)()
    if (same && !grow) { scrollTo(0, y); document.querySelector(same)?.focus({ preventScroll: true }) }
  }
  function header(screen) {
    const t = TEXTS[lang], at = screen === 'home', other = $('header .to-other'), how = $('header .to-how')
    if (KIND === 'tool' || !at) { $('header .name').onclick = e => { e.preventDefault(); home() }; other.onclick = e => { e.preventDefault(); language() } } // the list of the practice files has a page of its own for each language, because the files are others
    if (!at) $('header .name').after(Object.assign(el('a', 'to-open', t['nav.open']), { href: '#', onclick(e) { e.preventDefault(); choose() } }))
    if (how && !document.getElementById('how')) how.remove()
    else if (how) how.onclick = e => { e.preventDefault(); document.getElementById('how').scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }) }
  }

  /* ---- The first pages ---- */
  const inside = (id, name) => new File([bytes64(document.getElementById(id).textContent)], name)
  function start() {
    $('.drop .button.main').onclick = choose; $('#example').onclick = () => run([inside('sample-' + lang, lang === 'ar' ? 'مثال.xlsx' : 'example.xlsx')], { ours: true, example: true })
    if (!state.ready) { const p = $('.ways .offline p'), text = p.textContent, note = el('p', 'quiet small loading', TEXTS[lang]['start.loading']); p.textContent = TEXTS[lang]['start.loading']; $('.drop .row').after(note); askEngine.ready.then(() => { p.textContent = text; note.remove() }, () => {}) }
  }
  function practice() {
    for (const b of document.querySelectorAll('[data-open]')) b.onclick = () => run([inside('practice-' + b.dataset.open, `practice-${b.dataset.open}.xlsx`)], { ours: true })
    const b = $('#reasons'); b.onclick = () => { const on = b.getAttribute('aria-pressed') !== 'true', was = b.textContent; b.textContent = b.dataset.other; b.dataset.other = was; b.setAttribute('aria-pressed', on); for (const e of document.querySelectorAll('.reason')) e.hidden = !on }
  }

  /* ---- Reading ---- */
  function made(file, report, { ours = false, example = false, program = 'file' }) {
    const data = Adapter.view(report, file.name); return { file, name: file.name, report, data, ours, example, program, saved: report.program, view: data.view, ui: { table: false, open: {}, steps: [] } }
  }
  /* Which of two files was saved earlier: only the time inside the files says it. Without it, or with the same time, they stay in the order in which they came, and nobody says why */
  function earlier(a, b) { const [x, y] = [a, b].map(f => Date.parse(f.report.file.saved ?? '')); return x > y ? [b, a, 'again.order'] : [a, b, x < y ? 'again.order' : 'none'] }

  /* list: one file, or two versions of one. again: the same file once more, for another Excel. A mistake in our own page is said like one of the engine: nobody waits in front of a page that does nothing */
  const run = (...all) => work(...all).catch(e => { console.error(e); Object.assign(state, { answer: null, pair: null, reading: null }); wrong({ code: 'stopped', place: 'page' }) })
  async function work(list, { ours = false, example = false, again = false, program } = {}) {
    question?.stop(); question = null; const old = state.answer, me = work.now = {}; tell('')
    if (list.length > 2) { state.reading = null; return wrong({ code: 'many' }, '') }
    const chosen = program ?? (list.length === 1 && old && !old.example && !example ? old.program : 'file'), done = []
    const wait = setTimeout(() => { state.reading ??= { name: list[0].name, part: 0 }; render(); scrollTo(0, 0) }, 300) // most files are read before that
    const read = async (file, program) => {
      if (state.reading) { state.reading.name = file.name; render() }
      const mine = question = askEngine(file, { show: 'formulas', program }, part => { if (!state.reading) return; state.reading.part = part; const b = $('#bar'); if (b) { b.firstChild.style.width = part * 100 + '%'; b.setAttribute('aria-valuenow', Math.round(part * 100)) } })
      return (await mine.answer).report
    }
    const over = () => { clearTimeout(wait); question = null; state.reading = null }
    for (const file of list) {
      let program = chosen, report = await read(file, program); if (work.now !== me) return clearTimeout(wait)
      // Another file, no other version of the old one: what was chosen for the old file does not count for it
      if (report && !report.problem && !again && program !== 'file' && Compare.alike(old, { data: { sheets: report.sheets } }) < .5) { program = 'file'; report = await read(file, program); if (work.now !== me) return clearTimeout(wait) }
      if (!report) { over(); render(); return } // stopped: back to what was there before
      window.last = report; if (report.problem) { over(); if (done.length) one(done[0]); wrong(report.problem, file); break }
      done.push(made(file, report, { ours, example, program }))
    }
    if (state.problem && work.now === me && done.length < list.length) return seen()
    over(); state.problem = null
    if (list.length === 2) { two(...earlier(...done)) }
    else if (again) { const a = done[0]; a.saved = old.saved; a.ui.open = old.ui.open; a.view = a.data.view; Object.assign(state, { answer: a, basis: a.data.own, screen: 'answer', pair: null }); render(); return seen() }
    else if (old && !old.example && !example && Compare.alike(old, done[0]) >= .5) { const [a, b, why] = earlier(old, done[0]); if (a === old) two(old, done[0], ''); else two(a, b, why, true) }
    else one(done[0])
    render({ grow: true }); step(); scrollTo(0, 0); $('h1').focus({ preventScroll: true }); seen()
  }
  const seen = () => { window.seen = (window.seen ?? 0) + 1 } // only for the tests
  function one(a) { Object.assign(state, { screen: 'answer', answer: a, pair: null, typed: '', basis: a.data.own, chosen: Outside.fresh() }) }
  /* order: the sentence that says which file is taken as the one before, 'none' without a reason, '' when one file came after the other. A typed time belongs to the old file and stays with it, also when the second file turns out to be the older one (keep) */
  function two(before, after, order, keep = false) {
    if (order && !keep) Object.assign(state, { typed: '', basis: before.data.own }); after.view = after.data.view
    const pair = state.pair = { before, after, order, keep, view: 'full' }; Object.assign(state, { screen: 'pair', answer: after })
    // Compared is the time for everything. After each change only when that is the trouble of both files, or of one of them and everything together takes as long as before
    const views = [before, after].filter(a => a.data.view === 'edit').length, { shown } = views === 1 ? Compare.words(context(), pair) : {}; if (views === 2 || views === 1 && shown(before) === shown(after)) pair.view = 'edit'
  }

  /* ---- The screens ---- */
  function wrong(problem, file) { state.problem = { ...problem, name: file?.name ?? '', size: file?.size ?? 0 }; state.screen = 'mistake'; render(); step(); scrollTo(0, 0); $('h1').focus({ preventScroll: true }) }
  const WRONG = { password: 'password', cut_off: 'damaged', damaged: 'damaged', old_xls: 'old', binary_workbook: 'old', other_document: 'other', not_a_workbook: 'other', too_big: 'large', read_failed: 'moved', many: 'many', engine: 'engine' }
  function mistake(ctx) {
    const { t, words } = ctx, p = state.problem, file = el('bdi', '', p.name), far = (part, text) => { const a = document.importNode($(`#far`).content.querySelector('.' + part), true); a.textContent = text; return a } // fixed links, written when the page was built
    let kind = WRONG[p.code] ?? { memory: 'large', browser: 'browser' }[p.place] ?? 'ours', first = null, how = [], text = t[`no.${kind}.text`] ?? ''
    if (kind === 'moved' && WINDOWS && !p.size) kind = 'cloud'
    if (kind === 'other' && /\.(csv|txt|tsv)$/i.test(p.name)) kind = 'csv'
    const head = t[`no.${{ old: 'kind', other: 'kind', csv: 'kind' }[kind] ?? kind}.head`], again = button('button', t['no.again'], choose)
    if (['old', 'other', 'csv'].includes(kind)) text = words.fill('no.kind.' + kind, { file })
    else if (kind === 'large') { text = [words.say.fill('no.large.text', { size: words.say.mega(p.size) })]; first = far('releases', t['no.large.get']) }
    else if (kind === 'ours') { const c = el('code', '', [p.code, p.place, $('#far').content.querySelector('.version').textContent.match(/\d[\w.]*/)?.[0]].filter(Boolean).join('/')); c.dir = 'ltr'; how = words.fill('no.ours.code', { code: c }); first = far('mistake', t['no.ours.report']) }
    else if (kind === 'engine') first = button('button main', t['no.engine.again'], () => location.reload())
    else text = [t[`no.${kind}.text`] ?? '']
    if (['password', 'damaged'].includes(kind)) how = [t[`no.${kind}.how`]]
    if (typeof text === 'string') text = [text]
    if (!first) again.classList.add('main')
    const h = el('h1', '', head), back = state.answer ? [el('p', 'back', Object.assign(el('a', '', t['boss.back']), { href: '#', id: 'back', onclick(e) { e.preventDefault(); ctx.act.back() } }))] : []; h.tabIndex = -1
    return [el('section', 'no wide', h, ...(text[0] ? [el('p', '', ...text)] : []), ...(how.length ? [el('p', 'how', ...how)] : []), ...(['engine', 'browser', 'many'].includes(kind) ? [] : [el('p', 'kept', t['no.kept'])]), el('div', 'row', ...(first ? [first] : []), ...(['engine', 'browser'].includes(kind) ? [] : [again])), ...back)]
  }
  function reading({ words, t }) {
    const h = el('h1', '', ...words.fill('read.head', { file: el('bdi', '', state.reading.name) })), stop = button('button little', t['read.stop'], () => question?.stop()), bar = el('div', 'progress', el('i')); h.id = 'reading'; stop.id = 'stop'; bar.id = 'bar'
    for (const [k, v] of Object.entries({ role: 'progressbar', 'aria-labelledby': 'reading', 'aria-valuemin': 0, 'aria-valuemax': 100, 'aria-valuenow': Math.round(state.reading.part * 100) })) bar.setAttribute(k, v)
    bar.firstChild.style.width = state.reading.part * 100 + '%'; return [el('section', 'answer', el('div', 'wide', h, el('p', 'reads', stop))), bar]
  }
  function outside(ctx) {
    const { t, answer: { report: r, data }, words } = ctx, h = el('h1', '', t['out.page.head']), back = Object.assign(el('a', '', t['boss.back']), { href: '#', id: 'back', onclick(e) { e.preventDefault(); ctx.act.back() } }); h.tabIndex = -1
    return [el('section', 'answer', el('div', 'wide', h, el('p', '', ...(data.calm.full && data.view === 'full' ? [t['out.page.text.fast']] : words.fill('out.page.text', { time: words.time(data.seconds.full, data, ctx.own) }))), el('p', 'row', back))), ...Outside.steps(ctx, r.say.ask)]
  }
  const manager = ctx => Manager.page(ctx, state.pair)

  /* Two versions: two pictures in one scale, what is different, and what is left to do */
  function pair(ctx) {
    const { t, words, words: { say }, state: { pair: p } } = ctx, { before: a, after: b, view } = p, said = Compare.words(ctx, p), { shown, rank: time } = said, times = [shown(a), shown(b)]
    const list = Compare.list(a, b, view, said), how = { yes: '', no: '.worse', same: '.same' }[list.better], most = Math.max(time(a), time(b)), gap = said.gap(), calm = [a, b].every(x => x.data.calm[view]), more = p.order && list.alike < .5
    Object.assign(p, { better: list.better, rows: list.rows })
    const fast = calm && 'again.head.fast' in t, rest = list.better === 'same' && !list.rows.length ? t['again.text.nothing'] ?? '' : fast ? t['again.text.fast'] : say.fill('again.text' + how, { time: gap })
    const acts = [button('button little', t['share.open'], ctx.act.share), ...(list.better === 'yes' ? [button('button little', t['boss.open'], ctx.act.manager)] : [])]; acts[0].dataset.share = ''; if (acts[1]) acts[1].dataset.boss = ''
    const top = Answer.first(ctx, { head: () => words.fill(fast ? 'again.head.fast' : 'again.head' + how, { time: times[1], before: times[0] }), rest: () => [rest], acts, hurry: !b.data.asked && !b.data.calm.full })
    if (more) $('.wide', top).prepend(el('p', 'note', el('span', '', t['again.other'])))
    if (p.order) { const swap = button('plain', t['again.swap'], () => { two(b, a, p.back ?? 'again.order.swapped', p.keep); state.pair.back = p.back ? undefined : p.order; render({ grow: true }) }); swap.id = 'swap'; $('.first > div', top).append(el('p', 'small quiet swap', ...(p.order === 'none' ? [] : [t[p.order], ' ']), swap)) }
    const strip = (x, key) => {
      const host = el('div', 'picture'), part = most ? time(x) / most : 1, calm = x.data.calm[view], file = Answer.fileLine({ ...ctx, view }, x.data, { key: !calm, sample: x.ours, time: () => [shown(x)] }), out = [el('div', 'over wide', el('p', 'caption', say.fill(key, { time: shown(x) })), ...(view === 'edit' ? [el('p', 'small quiet', t['when.edit'])] : []))]
      ctx.ready(() => { if (host.clientWidth > 60) Picture.draw(host, x.data, t, { view, quiet: calm, even: calm, fixed: true, still: true, scale: ctx.own?.scale }) })
      if (part >= .995) return [...out, host, file]
      const less = el('div', 'less', host); less.style.width = part < .05 ? 0 : part * 100 + '%'
      return [...out, el('div', 'pair', less, list.better === 'yes' ? el('div', part < .05 ? 'saved alone' : 'saved', el('span', '', say.fill('again.saved', { time: gap }))) : el('div', 'blankside')), file]
    }
    const worst = b.data.calm[view] ? [] : b.data.sheets.flatMap((s, i) => s.columns.filter(c => c.said[view] === 'worst').map(c => [i + 1, c])), next = list.better === 'yes' && worst.length === 1 ? words.fill('again.next', { col: el('code', '', say.range(worst[0][1].from, worst[0][1].to)), sheet: words.named(words.sheetName(b.data, worst[0][0])) }) : undefined
    // Two empty pictures would say nothing
    return [top, ...(calm ? [] : [...strip(a, 'again.before.time'), ...strip(b, 'again.after.time'), Answer.times(ctx, { ask: false })]), ...(list.rows.length ? [different(ctx, list.rows, view)] : []), ...Answer.change(ctx, { head: t['again.left'], sub: next }), Answer.outside(ctx), Answer.how(ctx)]
  }
  /* The table "What is different in the file". A cell of it is a formula with its time, or a count */
  function different(ctx, rows, view) {
    const { t, words, words: { say }, state: { pair: p } } = ctx, none = '–', head = k => { const th = el('th', '', t[k]); th.scope = 'col'; return th }, file = t['pic.whole']
    const column = (c, x) => !c?.formulas ? [c ? t['say.formulas.none'] : none] : [ctx.code(c.text[0] ?? ''), el('p', '', say.plural('say.formulas', c.formulas) + (x.data.state === 'none' ? '' : (ctx.lang === 'ar' ? '، ' : ', ') + words.speak(x.data, ctx.own).time((c[view] || 0) * (ctx.own?.scale ?? 1))))]
    const counted = (key, f) => f ? [key === 'heavy.drawings' ? say.fill(f.hidden ? key : key + '.seen', { a: say.group(f.count), m: say.group(f.hidden) }) : say.fill(key, { n: say.group(f.count) })] : [none], setting = key => [file, on => [on ? t[key] : none]]
    const KINDS = { rules: [null, n => [say.plural('heavy.rules', n)]], empty: [null, n => [n ? say.mega(n) : none]], drawings: [file, f => counted('heavy.drawings', f)], names: [file, f => counted('also.names', f)], styles: [file, f => counted('also.styles', f)], links: [file, f => counted('also.links', f)],
      manual: setting('note.manual'), every: setting('also.every'), circles: setting('also.circles'), onecore: setting('also.onecore'), rounds: setting('also.rounds'), size: [file, n => [say.mega(n)]] }
    const row = r => {
      const th = el('th'), w = r.where; th.scope = 'row'; let cells
      if (w.from) { th.append(el('bdi', '', say.where(w.sheet, w.from, w.to)), el('br'), el('bdi', 'quiet', w.heading)); cells = [column(r.before, p.before), column(r.now, p.after)] }
      else { const [name, show] = KINDS[r.what]; th.append(...(r.what === 'empty' ? words.fill('size.empty', { sheet: words.named(w.sheet) }) : [name ?? el('bdi', '', w.sheet)])); cells = [show(r.before), show(r.now)] }
      return el('tr', '', th, ...cells.map((c, i) => { const td = el('td', '', ...c); td.dataset.name = t[i ? 'again.after' : 'again.before']; return td }))
    }
    const body = el('tbody', '', ...rows.slice(0, 20).map(row)), all = rows.length > 20 ? [button('plain', say.fill('th.more', { n: rows.length }), e => { body.replaceChildren(...rows.map(row)); e.target.remove() })] : []
    return Answer.part(t['again.new.head'], el('table', 'plainer diff', el('thead', '', el('tr', '', ...['again.new.where', 'again.before', 'again.after'].map(head))), body), ...all)
  }
  const SCREENS = { home: () => null, reading, answer: Answer.page, pair, outside, manager, mistake }

  /* ---- A file above the page: every place takes it, and nothing is ever opened by the browser in place of the page ---- */
  const hold = el('div', 'hold', el('div', 'ants', el('strong'))); let away = 0, ourselves = false
  const book = i => i.kind === 'file' && (!i.type || /sheet|excel|zip|octet/.test(i.type))
  function held(yes, fits) {
    const field = state.screen === 'home' && !state.reading ? $('.drop') : null, near = field && field.getBoundingClientRect(), seen = near && near.top >= 0 && near.bottom <= innerHeight, text = TEXTS[lang][fits ? 'drag.head' : 'drag.not']
    if (field) { field.classList.toggle('ants', yes && seen); let s = field.querySelector('.held'); if (yes && seen && !s) field.append(s = el('strong', 'held')); if (s) yes ? s.textContent = text : s.remove() }
    if (yes && !seen) { hold.querySelector('strong').textContent = text; if (!hold.isConnected) document.body.append(hold) } else hold.remove()
  }
  addEventListener('dragstart', () => { ourselves = true }); addEventListener('dragend', () => { ourselves = false })
  addEventListener('dragover', e => { if (ourselves) return; e.preventDefault(); const items = [...e.dataTransfer?.items ?? []]; held(true, !items.length || items.some(book)); clearTimeout(away); away = setTimeout(held, 200, false) })
  addEventListener('drop', e => { if (ourselves) return; e.preventDefault(); clearTimeout(away); held(false); const list = [...e.dataTransfer.files]; if (list.length) run(list) })

  /* ---- Begin. The buttons work at once, and a file waits until the engine has started ---- */
  window.started = true
  const late = setTimeout(() => { if (!state.ready) wrong({ code: 'engine' }) }, 20000)
  askEngine.ready.then(() => { state.ready = true; clearTimeout(late) }, () => { clearTimeout(late); wrong({ code: 'engine' }) })
  history.replaceState({ screen: 'home' }, ''); render()
})()
