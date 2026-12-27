// What is true on every page of the site, opened from the disk and from a small server:  node tests/pages.mjs site
// The first language, the change of the language with and without an answer, the example, a dropped file, a second file, "back" after a damaged file, all twelve practice files.
import { readFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { chrome } from '../tools/chrome.mjs'
import { serve } from '../tools/serve.mjs'
import { texts } from '../tools/texts.mjs'
const site = resolve(process.argv[2] ?? 'site'), T = texts(), c = await chrome(), { address, asked, close } = await serve(site); let good = 0, bad = 0
const must = (ok, what, more = '') => { ok ? good++ : bad++; if (!ok) console.log('BAD', what, more) }
try {
  for (const [from, base] of [['disk', pathToFileURL(site).href + '/'], ['server', address]]) for (const [folder, lang] of [['', 'en'], ['ar/', 'ar'], ['practice/', 'en'], ['ar/practice/', 'ar']]) {
    const what = `${from} /${folder}`, p = await c.page('about:blank'), url = base + folder + (from === 'disk' ? 'index.html' : ''), kind = folder.includes('practice') ? 'practice' : 'tool'
    const state = () => p.run(`({ lang: document.documentElement.lang, dir: document.documentElement.dir, h: document.querySelector('h1').textContent, title: document.title, wide: document.documentElement.scrollWidth <= innerWidth, seen: window.seen ?? 0, url: location.href })`)
    const until = async (n, more = '') => { for (let i = 0; i < 400 && (await p.run('window.seen ?? 0')) < n; i++) await p.wait(20); await p.wait(80); const s = await state(); must(s.seen === n, `${what}: answer ${n} came ${more}`, JSON.stringify(s)); return s }
    const head = l => T[l][kind === 'tool' ? 'start.head' : 'practice.head'], drop = (id, name) => p.run(`(() => { const d = new DataTransfer(), b = ${id ? `Uint8Array.from(atob(document.getElementById('${id}').textContent), c => c.charCodeAt(0))` : `'hello'`}; d.items.add(new File([b], ${JSON.stringify(name)})); document.querySelector('main').dispatchEvent(new DragEvent('drop', { dataTransfer: d, bubbles: true, cancelable: true })) })()`)
    await p.goto(url); await p.wait(150); let s = await state(); p.asked.length = 0; asked.length = 0
    must(s.lang === lang && s.dir === (lang === 'ar' ? 'rtl' : 'ltr') && s.h === head(lang) && s.title === `${T[lang]['app.name']}: ${head(lang)}` && s.wide && s.seen === 0, `${what}: the beginning`, JSON.stringify(s))
    const links = await p.run(`[...document.querySelectorAll('a[href]')].map(a => a.href)`), far = links.filter(l => !l.startsWith(base)); must(far.length === 1 && far[0].startsWith('https://github.com/'), `${what}: only one address outside`, far.join(' '))
    for (const l of links.filter(l => l.startsWith(base) && !l.includes('#'))) { try { readFileSync(join(site, decodeURIComponent(new URL(l).pathname).slice(decodeURIComponent(new URL(base).pathname).length))) } catch { must(false, `${what}: a link leads nowhere`, l) } }
    if (kind === 'tool') {
      const other = lang === 'ar' ? 'en' : 'ar', turn = async want => { await p.click(`document.querySelector('header .to-other')`); await p.wait(60); s = await state(); must(s.lang === want, `${what}: now ${want}`, JSON.stringify(s)); must(s.url === (from === 'disk' ? url : `${url}?lang=${want}`), `${what}: the address`, s.url) }
      await turn(other); must(s.h === head(other), `${what}: the first page in the other language`, s.h); await turn(lang)
      await p.click(`document.querySelector('#example')`); s = await until(1); const h = s.h; must(/B/.test(h) && await p.run(`document.querySelectorAll('.col.worst').length`) === 1, `${what}: the example`, h)
      await turn(other); must(s.h !== h && /B/.test(s.h) && s.seen === 1, `${what}: the answer stays in the other language, and nothing is read again`, s.h); await turn(lang); must(s.h === h, `${what}: and back`, s.h)
      await drop('', 'letter.xlsx'); s = await until(2, 'for something that is no workbook'); must(s.h === T[lang]['no.kind.head'], `${what}: no workbook`, s.h)
      await drop('sample-' + lang, 'own <b>.xlsx'); s = await until(3, 'for a dropped file'); must(s.h === h && await p.run(`document.querySelector('.file bdi').textContent`) === 'own <b>.xlsx', `${what}: a dropped file`, s.h)
      if (from === 'server') { await p.goto(`${url}?lang=${other}`); await p.wait(100); s = await state(); must(s.lang === other && s.h === head(other), `${what}: ?lang=${other}`, JSON.stringify(s)) }
    } else {
      must(await p.run(`[...document.querySelectorAll('.reason')].every(e => e.hidden)`), `${what}: the reasons are hidden`); await p.click(`document.querySelector('#reasons')`); must(await p.run(`document.querySelectorAll('.reason').length === 22 && [...document.querySelectorAll('.reason')].every(e => !e.hidden)`), `${what}: the reasons are shown`)
      for (let i = 1; i <= 12; i++) { await p.click(`document.querySelectorAll('[data-open]')[${i - 1}]`); s = await until(i); must(!/[{}]|undefined/.test(s.h) && s.lang === lang, `${what}: file ${i}`, s.h); await p.click(`document.querySelector('header .name')`); await p.wait(30); must((await state()).h === head(lang), `${what}: back to the list after file ${i}`) }
    }
    const away = p.asked.filter(u => !/^(blob|data):/.test(u) && !u.startsWith(`${url}?lang=`)); must(!away.length, `${what}: a request`, away.join(' ')); must(asked.filter(a => !(from === 'server' && a === new URL(url).pathname)).length === 0, `${what}: the server was asked`, asked.join(' ')); must(!p.log.length, `${what}: the log`, p.log.join(' | ').slice(0, 400)); await p.close()
  }
} finally { await c.close(); await close() }
console.log(good, 'right,', bad, 'wrong'); process.exit(bad ? 1 : 0)
