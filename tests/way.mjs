// The whole way of a person through the finished site, in one browser:  node tests/way.mjs site chrome|edge|firefox|safari|webkit [PICTURES]
// A small server on this computer counts who asks. As soon as the page has loaded, nothing may ask any more, whatever the person does. At the end nothing may be stored.
// The page is also kept on the disk in two ways (as it was sent, and as it stands in the browser with an answer in it), opened from there while the server is gone, and reads a file.
// Only when that works in all four browsers may the first page say "You can also save this page" (start.install).
// It ends with 1 when something is wrong and when the browser cannot be driven here: "not tested" is never "right".
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { release, version as windows } from 'node:os'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { any } from '../tools/any.mjs'
import { serve } from '../tools/serve.mjs'
import { texts } from '../tools/texts.mjs'

// What the page cannot do yet. Each entry must be absent from the page: as soon as it is there, this test is red until the entry is taken off the list. The list has to be empty for the release.
const NOT_YET = []
const PARTS = { 'own time': '#own', 'other Excel': '#program', card: '[data-share]', 'steps outside': '#ask', 'back after a mistake': '#back' }

const [folder = 'site', name = 'chrome', pictures] = process.argv.slice(2), site = resolve(folder), T = texts()
const TARGET = join(dirname(fileURLToPath(import.meta.url)), '..', 'target'); mkdirSync(TARGET, { recursive: true })
const work = mkdtempSync(join(TARGET, 'way-')), wait = ms => new Promise(done => setTimeout(done, ms))
let good = 0, bad = 0
const must = (ok, what, more = '') => { ok ? good++ : bad++; if (!ok) console.log('BAD ', what, typeof more === 'string' ? more : JSON.stringify(more)) }
const same = s => s.replace(/[\u00A0\u202F]/g, ' ').replace(/[\u200E\u200F\u2060\u2066-\u2069]/g, '')

function system() {
  try {
    if (process.platform === 'darwin') return `macOS ${execFileSync('sw_vers', ['-productVersion']).toString().trim()}`
    if (process.platform === 'win32') return windows()
    return /^PRETTY_NAME="?([^"\n]+)/m.exec(readFileSync('/etc/os-release', 'utf8'))[1]
  } catch { return `${process.platform} ${release()}` }
}

// Before anything is done on the page: mistakes are kept, and a file that the page saves is caught, because every browser puts it somewhere else
const WATCH = `(() => {
  window.wrong ??= []; if (window.caught) return 1
  window.caught = []; window.copied = []
  addEventListener('error', e => wrong.push(String(e.message))); addEventListener('unhandledrejection', e => wrong.push(String(e.reason))); addEventListener('securitypolicyviolation', e => wrong.push(['forbidden:', e.violatedDirective, e.blockedURI, e.sourceFile, e.lineNumber, e.sample].join(' ')))
  const made = new Map(), make = URL.createObjectURL, press = HTMLAnchorElement.prototype.click
  URL.createObjectURL = thing => { const address = make.call(URL, thing); made.set(address, thing); return address }
  HTMLAnchorElement.prototype.click = function () { if (this.download && made.has(this.href)) caught.push({ name: this.download, file: made.get(this.href) }); else press.call(this) }
  return 1 })()`
const CAUGHT = `new Promise((ok, no) => { const { name, file } = caught.shift(), r = new FileReader(); r.onload = () => ok({ name, data: r.result.slice(r.result.indexOf(',') + 1) }); r.onerror = () => no(r.error); r.readAsDataURL(file) })`
const STATE = `({ seen: window.seen ?? 0, lang: document.documentElement.lang, dir: document.documentElement.dir, h: document.querySelector('h1')?.textContent ?? '', title: document.title, address: location.href, wide: document.documentElement.scrollWidth <= document.documentElement.clientWidth })`
// The share of the worst column, once out of the engine's own numbers and once as it stands in the picture
const SHARE = `(() => { const r = window.last, time = c => c.seconds.about ?? c.seconds.least, all = r.columns.reduce((a, c) => a + time(c), 0), most = Math.max(...r.columns.map(time)); return { want: Math.round(most / all * 100), shown: document.querySelector('.col.worst')?.textContent ?? '' } })()`

const b = await any(name).catch(e => { console.log(`${name}: ${e.message.split('\n')[0]}`) })
if (!b) { console.log(`${name}: not tested, this browser cannot be driven on this computer`); rmSync(work, { recursive: true, force: true }); process.exit(1) }
const file = f => join(site, 'practice', 'files', f), state = () => b.run(STATE), is = css => b.run(`!!document.querySelector(${JSON.stringify(css)})`)
const until = async (code, what, seconds = 40) => { for (const end = Date.now() + seconds * 1000; ; await wait(60)) { if (await b.run(`!!(${code})`).catch(() => false)) return true; if (Date.now() > end) { must(false, what, `never became true: ${code}`); return false } } }
const answer = async (n, what) => { await until(`(window.seen ?? 0) >= ${n}`, what); await wait(150); const s = await state(); must(s.seen === n, `${what}: one answer`, s); must(!/[{}]|undefined|NaN/.test(s.h), `${what}: no open hole`, s.h); must(s.wide, `${what}: nothing is wider than the window`); must([T.en, T.ar].some(t => s.title === `${t['app.name']}: ${t['start.head']}`), `${what}: the title holds only our words`, s.title); return s }
const look = async what => { if (pictures) { mkdirSync(pictures, { recursive: true }); writeFileSync(join(pictures, `way-${name}-${what}.png`), await b.shot()) } }
/** Is this part of the page there already? What stands in NOT_YET must not be on the page, and everything else has to be. */
const left = new Set(NOT_YET), missing = new Set()
const there = async what => {
  const yes = await is(PARTS[what])
  if (left.has(what)) { must(!yes, `${what}: it is there now. Take it off NOT_YET in tests/way.mjs, so that it is tested`); missing.add(what); return false }
  must(yes, `${what}: it is there`); return yes
}

let server = await serve(site), end = false
try {
  for (const lang of ['en', 'ar']) {
    const t = T[lang], other = lang === 'ar' ? 'en' : 'ar'; let n = 0
    const at = what => `${lang}: ${what}`
    await b.size(1280, 900); await b.open(server.address + (lang === 'ar' ? 'ar/' : '?lang=en')); await until(`document.querySelector('#file')`, at('the page is ready')); await b.run(WATCH); await wait(300)
    let s = await state(); must(s.lang === lang && s.h === t['start.head'] && s.seen === 0, at('the first page'), s); must(!(await is('.picture')), at('the first page shows no invented answer'))
    // An own file after an own file would be compared with it when their sheets have the same names, so the way goes over the first page
    const fresh = async () => { await b.click('header .name'); await until(`document.querySelector('#example')`, at('back to the first page')) }
    server.asked.length = 0 // from here on nobody may ask for anything

    // An own file, through the field for files
    await b.files([file('practice-01.xlsx')]); s = await answer(++n, at('an own file')); must(await b.run(`document.querySelector('h1 .token')?.textContent`) === 'C', at('the first sentence names column C'), s.h)
    let share = await b.run(SHARE); must(same(share.shown).includes(`${share.want}%`), at('the picture shows the share of the slowest column'), share)
    await fresh(); await b.files([file('practice-12.xlsx')]); s = await answer(++n, at('a healthy file')); must(!(await is('.col.worst')), at('nobody is blamed in the healthy file'), s.h)

    // The example, with three slow columns
    await fresh(); await b.click('#example'); s = await answer(++n, at('the example')); const first = s.h
    must(await b.run(`document.querySelector('h1 .token')?.textContent`) === 'B', at('the example: column B'), first); share = await b.run(SHARE); must(same(share.shown).includes(`${share.want}%`), at('the example: its share'), share); await look(`${lang}-example`)

    let typed = ''
    if (await there('own time')) {
      const most = await b.run(`window.last.say.own.most ?? 80`); typed = String(Math.max(2, Math.floor(most / 2)))
      await b.type('#own', lang === 'ar' ? typed.replace(/\d/g, d => String.fromCharCode(0x660 + +d)) : typed)
      if (await there('card')) { // the button is pressed at once: the typed number has to count already
        await b.click('[data-share]'); await until(`document.querySelector('dialog[open] canvas')?.getAttribute('aria-label')`, at('the card is drawn')); const label = await b.run(`document.querySelector('dialog canvas').getAttribute('aria-label')`); must(label.includes(typed), at('a button pressed at once after typing uses what was typed'), label); await b.click('dialog .close')
      }
      const hint = await b.run(`document.querySelector('#own-hint').textContent`); must(hint.includes(typed), at('the page says that the times are now the own ones'), hint)
      const h = same((await state()).h); await b.clear('#own'); must((await state()).h === first, at('an empty field brings everything back')); await b.type('#own', typed); must(same((await state()).h) === h, at('and typed again it is as before'))
    }
    if (await there('other Excel')) {
      await b.run(`(() => { const e = document.querySelector('#program'); e.value = '2016'; e.dispatchEvent(new Event('change', { bubbles: true })); return 1 })()`); await until(`document.querySelector('#program-hint')?.textContent === ${JSON.stringify(t['prog.changed'])}`, at('another Excel'))
      await b.run(`(() => { const e = document.querySelector('#program'); e.value = 'file'; e.dispatchEvent(new Event('change', { bubbles: true })); return 1 })()`); await until(`document.querySelector('#program-hint')?.textContent === ${JSON.stringify(t['prog.hint'])}`, at('and back to the one of the file')); n = (await state()).seen
    }
    await b.click('.as-table'); must(await b.run(`document.querySelectorAll('#table tbody tr').length`) >= 3, at('the table')); await b.click('.as-table'); must(await b.run(`!document.querySelector('.picture').hidden`), at('back to the picture'))

    if (await there('card')) {
      await b.click('[data-share]'); await until(`document.querySelector('dialog[open] canvas')?.getAttribute('aria-label')`, at('the share window')); await look(`${lang}-card`)
      await b.click('dialog .text'); await wait(400); const button = await b.run(`document.querySelector('dialog .text').textContent`), said = await b.run(`document.querySelector('.said')?.textContent ?? ''`), honest = t['copy.failed'].split('{')[0].trim()
      must(button === t['share.copied'] || said.includes(honest), at('copied, or the honest line that it was not'), { button, said }); console.log(`      ${name} ${lang}: ${button === t['share.copied'] ? 'copied' : 'not copied, and the page says so'}`)
      await b.click('dialog .save'); if (await until('window.caught.length', at('the card is saved'))) { const { name: called, data } = await b.run(CAUGHT), png = Buffer.from(data, 'base64'); must(called === 'card.png' && png.readUInt32BE(0) === 0x89504E47 && png.readUInt32BE(16) === 1200 && png.readUInt32BE(20) === 630, at('card.png with 1200 x 630 points'), called) }
      await b.click('dialog .close')
    }

    // The other language: nothing is lost, nothing is read again
    await b.click('header .to-other'); await wait(200); s = await state(); must(s.lang === other && s.seen === n && s.h !== first && /B/.test(s.h) && s.address.endsWith(`?lang=${other}`), at('the answer in the other language'), s); if (typed) must(await b.run(`document.querySelector('#own').value`) !== '', at('the typed time is still there'))
    await b.click('header .to-other'); await wait(200); must((await state()).lang === lang, at('and back'))

    await fresh(); await b.files([file('practice-12.xlsx')]); await answer(++n, at('a healthy file again'))
    if (await there('steps outside')) {
      await b.click('[name=test-empty][value=slow]'); await b.click('#ask'); await wait(300); const button = await b.run(`document.querySelector('#ask').textContent`), said = await b.run(`document.querySelector('.said')?.textContent ?? ''`)
      must(button === t['share.copied'] || said.includes(t['copy.failed'].split('{')[0].trim()), at('the question for the IT team is copied, or the page says that it is not'), { button, said }); await b.click('#clear button'); must(!(await is('[name=test-empty]:checked')), at('the answers are cleared'))
    }
    await fresh(); await b.files([file('practice-01.xlsx'), file('practice-01-repaired.xlsx')]); s = await answer(++n, at('two versions')); must(await is('#swap'), at('two versions: the button to swap them')); must(s.h.startsWith(t['again.head'].split('{')[0].trim()), at('two versions: our own advice makes it better'), s.h); await look(`${lang}-two`)
    await b.click('#swap'); await wait(300); const turned = (await state()).h; must(turned !== s.h, at('swapped: another sentence'), turned); await b.click('#swap'); await wait(300); must((await state()).h === s.h, at('swapped again: as before'))

    // A damaged file does not throw the answer away
    const half = join(work, `half-${lang}.xlsx`); writeFileSync(half, readFileSync(file('practice-01.xlsx')).subarray(0, 40000)); await fresh(); await b.files([file('practice-03.xlsx')]); const before = (await answer(++n, at('one more file'))).h
    await b.files([half]); s = await answer(++n, at('a damaged file')); must(s.h === t['no.damaged.head'], at('the damaged file is called damaged'), s.h)
    if (await there('back after a mistake')) { await b.click('#back'); await wait(200); must((await state()).h === before, at('the old answer is still there'), (await state()).h) }

    must(!server.asked.length, at('the server was not asked for anything after the page had loaded'), server.asked)
    const kept = await b.run(`(async () => ({ local: localStorage.length, session: sessionStorage.length, cookies: document.cookie, bases: (await indexedDB.databases?.() ?? []).length, caches: (await globalThis.caches?.keys() ?? []).length, workers: (await navigator.serviceWorker?.getRegistrations() ?? []).length }))()`)
    must(Object.values(kept).every(x => !x), at('nothing is stored'), kept)
    // Safari, or its driver, writes style attributes into the page, and the rules of the page forbid that. The same page in the engine of Safari has none of them (webkit)
    const all = await b.run('window.wrong'), theirs = name === 'safari' ? all.filter(x => x.startsWith('forbidden: style-src-attr')) : [], wrong = all.filter(x => !theirs.includes(x)); if (theirs.length) console.log(`      safari ${lang}: ${theirs.length} style attributes that are not ours:`, [...new Set(theirs)])
    must(!wrong.length, at('no mistake on the page'), wrong)
    // As a browser keeps a page: once as it was sent, once as it stands there now
    await fresh(); await b.files([file('practice-01.xlsx')]); await answer(++n, at('one last file'))
    writeFileSync(join(work, `sent-${lang}.html`), readFileSync(join(site, lang === 'ar' ? 'ar' : '', 'index.html'))); writeFileSync(join(work, `stands-${lang}.html`), '<!DOCTYPE html>\n' + await b.run('document.documentElement.outerHTML'))
  }
  await server.close(); server = null // from here on there is no network for these pages
  if (name === 'safari') console.log('      safari: its driver opens no page from the disk ("Failed to open page", Safari 27.2). webkit goes this part of the way')
  else for (const lang of ['en', 'ar']) for (const how of ['sent', 'stands']) {
    const what = `${lang}: the page kept on the disk (${how})`
    await b.open(pathToFileURL(join(work, `${how}-${lang}.html`)).href); await until(`document.querySelector('#file') && document.querySelector('h1')`, what); await b.run(WATCH); let s = await state(); must(s.seen === 0 && [T.en, T.ar].some(t => s.h === t['start.head']), `${what}: begins with the first page`, s)
    await b.files([file('practice-01.xlsx')]); s = await answer(1, what); must(await b.run(`document.querySelector('h1 .token')?.textContent`) === 'C', `${what}: reads a file`, s.h); const wrong = await b.run('window.wrong'); must(!wrong.length, `${what}: no mistake`, wrong)
  }
  end = true
} catch (e) { must(false, 'the way ended early', String(e.stack ?? e)) } finally {
  if (bad) try { const to = pictures ?? join(TARGET, 'pictures'); mkdirSync(to, { recursive: true }); writeFileSync(join(to, `way-${name}-failed.png`), await b.shot()) } catch { /* no picture then */ }
  await b.close().catch(() => {}); await server?.close(); rmSync(work, { recursive: true, force: true })
}
if (missing.size) console.log('not on the page yet, so not tested:', [...missing].join(', '))
// A line for docs/TESTED.md
console.log(`| ${name === 'webkit' ? 'The engine of Safari' : name[0].toUpperCase() + name.slice(1)} ${b.version} | ${system()} | ${new Date().toLocaleDateString('sv')} | ${good} right, ${bad} wrong${end ? '' : ', ended early'} |`)
process.exit(bad || !end ? 1 : 0)
