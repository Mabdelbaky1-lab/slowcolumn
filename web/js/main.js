/* The page: choose or drop a file, stop, see the answer as sentence, picture and table, change the language, open the example or a practice file. */
'use strict'
const $ = s => document.querySelector(s), read = id => JSON.parse(document.getElementById(id).textContent), TEXTS = read('texts'), PAGES = read('pages')
const bytes64 = s => Uint8Array.from(atob(s), c => c.charCodeAt(0)), askEngine = engineWith(bytes64(MODULE), WORKER)
const { kind: KIND, lang: FIXED } = document.body.dataset // which page this is, and its language when the address says it
const asked = new URLSearchParams(location.search).get('lang')
let lang = asked in PAGES ? asked : FIXED || (/^ar\b/i.test(navigator.language) ? 'ar' : 'en'), now = null, question = null, sample = false, table = false
const fonts = Promise.all(['400 14px Plex', '600 14px Plex'].map(f => document.fonts.load(f, 'aب'))).catch(() => {})
const el = (tag, cls, ...inside) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...inside); return e }

function sentence(say, [key, holes]) { // the texts are ours, everything that goes into a hole is data and becomes text, never HTML
  const t = TEXTS[lang], q = lang === 'ar' ? ['«', '»'] : ['“', '”'], out = []
  const hole = h => {
    if (h === 'wait' || h === 'each') return [t[holes[h]]]
    if (h.startsWith('sheet')) return [el('bdi', '', q[0] + holes[h] + q[1])]
    if (h.startsWith('col')) { const v = holes[h], one = s => { const b = el('b', 'token', s); b.dir = 'ltr'; return b }; return typeof v === 'string' ? [one(v)] : new Intl.ListFormat(lang).formatToParts(v.list).map(p => p.type === 'element' ? one(p.value) : p.value) }
    if (h === 'time') return [say.time(holes.time)]
    if (h === 'most') return [say.plain(holes.most)]
    if (h === 'list') return [new Intl.ListFormat(lang).format(holes.words.map(k => t[k]))]
    if (h === 'open' || h === 'part') return [say.mega(holes[h])]
    if (h === 'n') return [holes.rules ? say.plural('heavy.rules', holes.rules) : holes.drawings ? say.fill('heavy.drawings', { n: say.group(holes.drawings), m: say.group(holes.hidden) }) : holes.columns ? say.plural('count.columns', holes.columns) : say.group(holes.n)]
    throw new Error('no value for ' + h + ' in ' + key)
  }
  Picture.keep(t[key]).split(/(\{\w+\})/).forEach(p => p && out.push(...(/^\{/.test(p) ? hole(p.slice(1, -1)) : [p])))
  return out
}
function shell(inside, answer) {
  document.documentElement.lang = lang; document.documentElement.dir = lang === 'ar' ? 'rtl' : 'ltr'
  document.title = `${TEXTS[lang]['app.name']}: ${TEXTS[lang][KIND === 'practice' ? 'practice.head' : 'start.head']}` // only words of ours: a title goes into the history of the browser
  const box = document.createElement('template'); box.innerHTML = PAGES[lang]; const page = box.content // ours, made when the page was built. Nothing from a file ever goes through innerHTML
  if (inside) page.querySelector('main').replaceChildren(...inside)
  document.body.querySelectorAll('header, main, footer').forEach(e => e.remove()); document.body.prepend(page)
  for (const e of document.querySelectorAll('[data-grow]')) e.style.flexGrow = e.dataset.grow
  const name = $('header .name'), other = $('header .to-other')
  if (/Mac/.test(navigator.platform)) for (const e of document.querySelectorAll('[data-mac]')) e.textContent = e.dataset.mac
  if (KIND === 'tool' || answer) name.onclick = e => { e.preventDefault(); now = null; home() } // on the page of the practice files the name first leads back to the list
  if (answer) { $('header .to-source')?.remove(); const open = Object.assign(el('a', '', TEXTS[lang]['nav.open']), { href: '#', onclick: e => { e.preventDefault(); pick.click() } }); $('header .to-how') ? $('header .to-how').replaceWith(open) : other.before(open) }
  // The other language: nothing is lost and nothing is loaded. Only the list of the practice files has a page of its own for each language, because the files are others
  if (KIND === 'tool' || answer) other.onclick = e => { e.preventDefault(); lang = lang === 'ar' ? 'en' : 'ar'; if (location.protocol !== 'file:') history.replaceState(null, '', '?lang=' + lang); now ? show() : home() }
}
function home() {
  if (KIND === 'practice' && lang !== FIXED) lang = FIXED // the files inside this page are in this language
  shell(); table = false
  if (KIND === 'practice') return practice()
  for (const e of document.querySelectorAll('.drop .quiet .mouse, .drop .quiet .touch')) e.remove() // two versions of one file: not ready yet, so the page does not offer it
  $('.drop .button.main').onclick = () => pick.click()
  $('#example').onclick = () => run(inside('sample-' + lang, lang === 'ar' ? 'مثال.xlsx' : 'example.xlsx'), true)
}
const inside = (id, name) => new File([bytes64(document.getElementById(id).textContent)], name)
function practice() {
  for (const b of document.querySelectorAll('[data-open]')) b.onclick = () => run(inside('practice-' + b.dataset.open, `practice-${b.dataset.open}.xlsx`), true)
  const b = $('#reasons'); b.onclick = () => { const on = b.getAttribute('aria-pressed') !== 'true', was = b.textContent; b.textContent = b.dataset.other; b.dataset.other = was; b.setAttribute('aria-pressed', on); for (const e of document.querySelectorAll('.reason')) e.hidden = !on }
}
const pick = Object.assign(el('input'), { type: 'file', id: 'file', accept: '.xlsx,.xlsm', hidden: true }); document.body.append(pick); pick.onchange = () => { const f = pick.files[0]; pick.value = ''; if (f) run(f) }

async function run(file, ours = false) {
  question?.stop(); const old = now, wait = setTimeout(() => {
    const t = TEXTS[lang], h = el('h1', '', ...t['read.head'].split(/(\{file\})/).map(p => p === '{file}' ? el('bdi', '', file.name) : p)), stop = el('button', 'button little', t['read.stop']), bar = el('div', 'progress', el('i')); stop.id = 'stop'; bar.id = 'bar'
    stop.onclick = () => question.stop(); shell([el('section', 'answer', el('div', 'wide', h, el('p', 'reads', stop))), bar], true) }, 300)
  const mine = question = askEngine(file, { show: 'formulas' }, part => { const b = $('#bar i'); if (b) b.style.width = part * 100 + '%' })
  const { report } = await mine.answer; clearTimeout(wait); if (mine !== question) return
  question = null
  if (!report) { now = old; return now ? show() : home() }
  sample = ours; table = false; now = { report, name: file.name, problem: report.problem }; show(true)
  window.last = report; window.seen = (window.seen ?? 0) + 1 // only for the tests
}
const WRONG = { password: 'password', cut_off: 'damaged', damaged: 'damaged', old_xls: 'kind', binary_workbook: 'kind', other_document: 'kind', not_a_workbook: 'kind', too_big: 'large', read_failed: 'moved' }
function show(fresh) {
  const t = TEXTS[lang], { report: r, name } = now
  if (now.problem) {
    const k = WRONG[now.problem.code] ?? ({ memory: 'large', browser: 'browser' }[now.problem.place] ?? 'ours'), text = { kind: ['old_xls', 'binary_workbook'].includes(now.problem.code) ? 'no.kind.old' : 'no.kind.other', large: 'no.large.head' }[k] ?? `no.${k}.text`
    const again = el('button', 'button main', t['no.again']); again.onclick = () => pick.click()
    shell([el('section', 'no wide', el('h1', '', t[`no.${k}.head`]), el('p', '', ...t[text].split(/(\{file\})/).map(p => p === '{file}' ? el('bdi', '', name) : p)), el('p', 'kept', t['no.kept']), el('div', 'row', again))]); return
  }
  const d = Adapter.view(r, name), say = Picture.speak(t, d.spread), said = Say.first(r, n => r.sheets[n - 1].name), edit = said.view === 'edit', h = el('h1', '', ...sentence(say, said.lines[0])), rest = el('p')
  said.lines.slice(1).forEach((l, i) => rest.append(...(i ? [' '] : []), ...sentence(say, l)))
  const picture = el('div', 'picture'), line = el('span', 'say', t['pic.hint']), button = el('button', 'plain as-table', t['pic.as.table']), place = el('div', 'scroll'), has = m => d.sheets.some(s => s.columns.some(c => c.said[said.view] === m)), key = el('span', 'key'); place.id = 'table'; button.type = 'button'
  for (const [m, a, b, cls] of [['worst', 'pic.worst', 'pic.starts', ''], ['slow', 'pic.slow', 'pic.repeated', 'slow'], ['unknown', 'pic.unknown', 'pic.unknown', 'unknown']]) if (has(m)) key.append(el('span', '', el('i', cls), t[edit && m !== 'worst' ? b : a]))
  const file = el('div', 'file', el('div', 'wide row-file', el('b', '', el('bdi', '', name)), el('span', '', say.plural('say.formulas', d.formulas)), ...(sample ? [el('span', 'quiet', t['pic.sample'])] : []), key))
  const calm = said.calm || !d.sheets.some(s => s.columns.some(c => c.said[said.view]))
  shell([el('section', 'answer', el('div', 'wide', el('div', 'first', el('div', '', h, rest)))), el('div', 'over wide', el('p', 'caption', t[calm ? 'pic.caption.fine' : edit ? 'pic.caption.edit' : 'pic.caption'])), picture, file,
    el('div', 'wide', el('div', 'line', line, button), place, ...(r.prices.state === 'none' ? [] : [el('p', 'calc small quiet', t[r.prices.state === 'measured' ? 'ans.calculated' : 'ans.calculated.' + r.prices.state])]))], true)
  const draw = () => fonts.then(() => { if (picture.isConnected) Picture.draw(picture, d, t, { view: said.view, line, quiet: calm, even: calm }) })
  const turn = () => { place.replaceChildren(...(table ? [Picture.table(d, t, { view: said.view })] : [])); picture.hidden = table; button.textContent = t[table ? 'pic.as.picture' : 'pic.as.table'] }
  button.onclick = () => { table = !table; turn(); if (!table) draw() }; turn(); if (!table) draw()
  if (fresh) scrollTo(0, 0)
}
addEventListener('dragover', e => e.preventDefault()); addEventListener('drop', e => { e.preventDefault(); const f = e.dataTransfer.files[0]; if (f) run(f) })
home()
