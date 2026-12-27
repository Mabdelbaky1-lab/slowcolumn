// The engine of Safari, only on a Mac with Xcode:  node tests/webkit.mjs site
// The page from the disk and from a small server: the example is read, in both languages. (Safari itself, with its windows and rights, is driven by tools/drivers.mjs.)
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { serve } from '../tools/serve.mjs'
import { webkit } from '../tools/webkit.mjs'
const site = resolve(process.argv[2] ?? 'site'), s = await serve(site), b = await webkit(); let bad = 0
try {
  for (const base of [pathToFileURL(site).href + '/', s.address]) for (const folder of ['', 'ar/']) {
    const p = await b.page(base + folder + 'index.html')
    const r = await p.run(`(async () => { document.querySelector('#example').click(); for (let i = 0; i < 300 && !window.seen; i++) await new Promise(ok => setTimeout(ok, 20)); return { h: document.querySelector('h1').textContent, lang: document.documentElement.lang, code: window.last?.answer?.calculate_everything.columns.join() ?? JSON.stringify(window.last?.problem) } })()`)
    const ok = r.code === '1!B' && /B/.test(r.h) && r.lang === (folder ? 'ar' : 'en'); bad += !ok; console.log(ok ? 'ok  ' : 'BAD ', base.split(':')[0].padEnd(5), JSON.stringify(r))
  }
} catch (e) { console.log('BAD ', e); process.exit(1) } finally { await b.close(); await s.close() }
console.log(bad, 'wrong'); process.exit(bad ? 1 : 0)
