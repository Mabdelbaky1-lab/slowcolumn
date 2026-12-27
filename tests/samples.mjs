// The built page in Chrome, opened from the disk, with the 24 samples and the example:  node tests/samples.mjs site/index.html samples/out [PICTURES]
import { mkdirSync, readdirSync, writeFileSync } from 'node:fs'
import { resolve, join } from 'node:path'
import { pathToFileURL } from 'node:url'
import { chrome } from '../tools/chrome.mjs'
import { texts } from '../tools/texts.mjs'
const [page, samples, out] = [...process.argv.slice(2), 'target/pictures'].slice(0, 3).map(p => resolve(p)); mkdirSync(out, { recursive: true })
const c = await chrome(); let good = 0, bad = 0; const must = (ok, what, more = '') => { ok ? good++ : bad++; if (!ok) console.log('BAD', what, more) }
const TITLES = ['en', 'ar'].map(l => texts()[l]).map(t => `${t['app.name']}: ${t['start.head']}`)
// Sentence, colours and columns that each sample must give, whatever the prices are
const WANT = { '01': ['C', 1], '02': ['C–G', 5], '03': ['B–M', 1], '04': ['B', 1], '05': ['', 0], '06': ['', 0], '07': ['', 0], '08': ['', 0], '09': ['', 0], '10': ['', 0], '11': ['', 1], '12': ['', 0] }
try {
  const p = await c.page('about:blank', { w: 1440, h: 900 }), count = () => p.run('window.seen ?? 0')
  const choose = async files => { const n = await count(); const { root } = await p.tell('DOM.getDocument', {}), { nodeId } = await p.tell('DOM.querySelector', { nodeId: root.nodeId, selector: '#file' }); await p.tell('DOM.setFileInputFiles', { nodeId, files }); for (let i = 0; i < 600 && await count() === n; i++) await p.wait(20); await p.wait(60) }
  await p.goto(pathToFileURL(page).href); await p.wait(200); p.asked.length = 0
  must(await p.run(`document.querySelectorAll('.picture').length`) === 0, 'the first page shows no invented answer')
  writeFileSync(join(out, 'start.png'), await p.photo({ full: true }))
  for (const f of readdirSync(samples).filter(f => f.endsWith('.xlsx')).sort()) {
    const lang = f.includes('.ar.') ? 'ar' : 'en'; if (await p.run('document.documentElement.lang') !== lang) { await p.run(`document.querySelector('header .to-other').click()`); await p.wait(50) }
    const t0 = Date.now(); await choose([join(samples, f)])
    const r = await p.run(`({ h: document.querySelector('h1').textContent, p: document.querySelector('.first p').textContent, tokens: [...document.querySelectorAll('h1 .token')].map(e => e.textContent).join(' '), worst: document.querySelectorAll('.col.worst').length, title: document.title, wide: document.documentElement.scrollWidth, calc: document.querySelector('.calc')?.textContent.slice(0, 40) ?? '', state: window.last.prices.state, dir: document.documentElement.dir })`), [col, n] = WANT[f.slice(0, 2)]
    must(r.tokens === col && r.worst === n, f + ': other column', JSON.stringify(r)); must(!/[{}]|undefined|NaN|null/.test(r.h + r.p), f + ': a hole is open', r.h + r.p); must(TITLES.includes(r.title), f + ': the title holds something else'); must(r.wide <= 1440, f + ': too wide'); must((r.calc === '') === (r.state === 'none'), f + ': a sentence about times although no price was used', r.state); must(r.dir === (lang === 'ar' ? 'rtl' : 'ltr'), f + ': direction')
    console.log(f.padEnd(28), Date.now() - t0 + ' ms', '|', r.h, '|', r.p); writeFileSync(join(out, f.replace('.xlsx', '.png')), await p.photo({}))
  }
  // Another language keeps the answer; the table and back; the example only with its button
  await p.run(`document.querySelector('header .to-other').click()`); await p.wait(100); must(await p.run(`document.documentElement.lang === 'ar' && !!document.querySelector('.first h1')`), 'the answer is gone after changing the language')
  await p.run(`document.querySelector('header .to-other').click()`); await p.wait(50)
  await p.run(`document.querySelector('.name').click()`); await p.wait(100); let n = await count(); await p.click(`document.querySelector('#example')`); for (let i = 0; i < 300 && await count() === n; i++) await p.wait(20); await p.wait(900)
  must(/ B /.test(await p.run(`document.querySelector('h1').textContent`).then(s => s.replace(/\u00A0/g, ' '))) && await p.run(`document.querySelectorAll('.col.worst').length`) === 1 && await p.run(`document.querySelectorAll('.col.slow').length`) === 2 && await p.run(`document.body.textContent.includes('Everything in it is invented')`), 'the example')
  writeFileSync(join(out, 'example.png'), await p.photo({ full: true })); await p.click(`document.querySelector('.as-table')`); must(await p.run(`document.querySelectorAll('#table tbody tr').length`) > 0, 'the table'); await p.click(`document.querySelector('.as-table')`); must(await p.run(`!document.querySelector('.picture').hidden`), 'back to the picture')
  await p.size(390, 844, 2); await p.wait(300); must(await p.run(`document.documentElement.scrollWidth`) <= 390, 'too wide on a phone'); writeFileSync(join(out, 'example-phone.png'), await p.photo({ full: true }))
  const away = p.asked.filter(u => !/^(blob|data):/.test(u)); must(!away.length, 'a request', away.join(' ')); must(!p.log.length, 'the log', p.log.join(' | ').slice(0, 600))
  console.log('asked for after opening:', [...new Set(p.asked.map(u => u.split(':')[0]))].join(', ') || 'nothing')
} finally { await c.close() }
console.log(good, 'right,', bad, 'wrong'); process.exit(bad ? 1 : 0)
