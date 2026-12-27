// The page and the command begin with the same words:  node tests/words-agree.mjs site/index.html target/release/PROGRAM samples/out
// For every workbook of fixtures/, with both lists of prices, in both languages, without an own time and with 2, 40 and 9,000 seconds. The page gets the answer of the program instead of asking
// its own engine (that both engines say the same is the question of proof/same_answer.py), and what stands on it is compared with the first paragraph of the program.
import { execFile } from 'node:child_process'
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { chrome } from '../tools/chrome.mjs'
const ROOT = fileURLToPath(new URL('..', import.meta.url)), [page, program, out] = process.argv.slice(2).map(p => resolve(p)), LIKE = join(ROOT, 'proof', 'like-measured.tsv'), OWN = ['', '2', '40', '9000']
const find = name => [`${name}.xlsx`, `${name}.xlsm`, `example/${name}.xlsx`, `more/${name}.xlsx`, `more/${name}.xlsm`].map(f => join(out, f)).find(existsSync)
const ask = args => new Promise((ok, no) => execFile(program, args, { maxBuffer: 1e9, env: { ...process.env, NO_COLOR: '1' } }, (e, text, mistakes) => e && e.code !== 0 ? no(new Error(`${args.join(' ')}: ${mistakes}`)) : ok(text)))
// Lines are broken at 80 columns, spaces may hold together, and signs for the direction cannot be seen
const plain = s => s.replace(/[\u200E\u200F\u2060-\u2069\u202A-\u202E]/g, '').replace(/\s+/g, ' ').trim()
const HOOK = `Worker.prototype.postMessage = function () { setTimeout(() => this.onmessage({ data: { report: JSON.parse(JSON.stringify(window.instead)) } })) }`
const c = await chrome(); let n = 0, bad = 0, own = 0
try {
  const p = await c.page('about:blank'); await p.tell('Page.addScriptToEvaluateOnNewDocument', { source: HOOK }); await p.goto(pathToFileURL(page).href)
  for (const kind of ['today', 'measured']) { const more = kind === 'today' ? [] : ['--prices', LIKE, '--unproven']
    for (const f of readdirSync(join(ROOT, 'fixtures', kind)).filter(f => f.endsWith('.json')).sort()) {
      const file = find(f.slice(0, -5)); if (!file) { bad++; console.log('BAD ', f, 'has no workbook in', out); continue }
      const report = JSON.parse(readFileSync(join(ROOT, 'fixtures', kind, f), 'utf8')), notes = report.say.notes.length
      for (const lang of ['en', 'ar']) {
        if (await p.run('document.documentElement.lang') !== lang) { await p.run(`document.querySelector('header .to-other').click()`); await p.wait(30) }
        const before = await p.run('window.seen ?? 0'); await p.run(`window.instead = ${JSON.stringify(report)}; document.querySelector('header .name').click(); 1`); await p.files(file); for (let i = 0; i < 300 && await p.run('window.seen ?? 0') === before; i++) await p.wait(10)
        const said = await Promise.all(OWN.map(s => ask([file, '--lang', lang, '--cores', '10', ...more, ...(s ? ['--wait', s] : [])]))), field = await p.run(`!!document.querySelector('#own')`)
        for (const [i, s] of OWN.entries()) { if (s && !field) continue
          if (field) await p.run(`(() => { const e = document.querySelector('#own'); e.value = '${s}'; e.dispatchEvent(new Event('input', { bubbles: true })) })()`)
          const here = plain(await p.run(`[...document.querySelectorAll('.first h1, .first p')].filter(e => !e.hidden && !e.matches('.now')).map(e => e.innerText).join(' ')`)), there = plain(said[i].split(/\n\s*\n/)[notes ? 1 : 0] ?? ''); n++; if (s) own++
          if (here !== there) { bad++; if (bad < 25) console.log(`BAD  ${kind}/${f} ${lang}${s && `, own time ${s}`}\n       page     ${here}\n       command  ${there}`) } } } } }
} finally { await c.close() }
console.log(n, 'first sentences,', own, 'of them with an own time,', bad, 'differ'); process.exit(bad || !own ? 1 : 0)
