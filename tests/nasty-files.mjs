// Names out of a file are only ever text:  node tests/nasty-files.mjs site/index.html samples/out/nasty   (tests/more_workbooks.py makes the folder)
import { readdirSync } from 'node:fs'; import { resolve, join } from 'node:path'; import { pathToFileURL } from 'node:url'
import { chrome } from '../tools/chrome.mjs'
import { texts } from '../tools/texts.mjs'
const [page, folder] = process.argv.slice(2).map(p => resolve(p)), c = await chrome(), TITLES = ['en', 'ar'].map(l => texts()[l]).map(t => `${t['app.name']}: ${t['start.head']}`); let bad = 0
try { const p = await c.page('about:blank'); await p.goto(pathToFileURL(page).href); const shape = await p.run(`document.querySelectorAll('img, svg, script, b').length`); await p.run('window.alert = () => { window.hit = 1 }')
  for (const f of readdirSync(folder)) { const n = await p.run('window.seen ?? 0'), { root } = await p.tell('DOM.getDocument', {}), { nodeId } = await p.tell('DOM.querySelector', { nodeId: root.nodeId, selector: '#file' }); await p.tell('DOM.setFileInputFiles', { nodeId, files: [join(folder, f)] }); for (let i = 0; i < 200 && await p.run('window.seen ?? 0') === n; i++) await p.wait(20); await p.wait(200)
    const r = await p.run(`({ hit: window.hit ?? 0, img: document.querySelectorAll('main img, main [onload], main [onerror], main script').length, h: document.querySelector('h1').textContent, title: document.title, url: location.href.split('/').at(-1) })`); if (r.hit || r.img || !TITLES.includes(r.title) || r.url !== 'index.html' || /again each time/.test(r.h)) bad++; console.log(f, '|', JSON.stringify(r)) }
  if (p.asked.some(u => !/^(file|blob|data):/.test(u)) || p.log.length) { bad++; console.log(p.asked.filter(u => !/^(file|blob|data):/.test(u)), p.log) } } finally { await c.close() }
console.log(bad, 'wrong'); process.exit(bad ? 1 : 0)
