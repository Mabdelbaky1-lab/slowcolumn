// Page, card and question must say the same about every workbook:  node tests/card-agrees.mjs ENGINE PRICES.tsv FILE-OR-FOLDER ...
// The real engine makes the reports, the real adapter.js, say.js and card.js make the words, in Chrome. Rules:
//   "This workbook is not the reason" stands on the card exactly when the first sentence of the page says so, in both languages
//   no sentence of the page about times when no price was used; the card never names a column of a file for which the page names none
import { execFileSync } from 'node:child_process'
import { readFileSync, readdirSync, statSync } from 'node:fs'
import { basename, join } from 'node:path'
import { chrome } from '../tools/chrome.mjs'
import { texts } from '../tools/texts.mjs'
const [engine, prices, ...from] = process.argv.slice(2), T = texts(), at = f => readFileSync(new URL(f, import.meta.url), 'utf8'), c = await chrome(); let bad = 0, n = 0
const files = from.flatMap(f => statSync(f).isDirectory() ? readdirSync(f).filter(x => /\.xls[xm]$/.test(x)).sort().map(x => join(f, x)) : [f])
const ALLOWED = { 'ans.fine': ['card.head.fine', 'card.fine', 'ask.start'], 'ans.none': ['card.head.fine', 'card.none', 'ask.start.none'], 'ans.hardly': ['card.head.hardly', ['card.hardly', 'card.rest'], 'ask.start.hardly'], 'ans.fine.rest': ['card.head.rest', 'card.rest', 'ask.start.rest'], 'ans.fine.partly': ['card.head.fast', 'card.partly', 'ask.start.unknown'],
  'ans.rules': ['card.head.fast', 'card.rules', 'ask.start.heavy'], 'ans.heavy': ['card.head.fast', 'card.heavy', 'ask.start.heavy'], 'ans.heavy.file': ['card.head.fast', 'card.heavy.file', 'ask.start.heavy'], 'ans.names': ['card.head.fast', 'card.names', 'ask.start.heavy'], 'ans.links': ['card.head.fast', 'card.links', 'ask.start.heavy'], 'ans.links.one': ['card.head.fast', 'card.links', 'ask.start.heavy'],
  'ans.empty': ['card.head.fast', 'card.empty', 'ask.start.heavy'], 'ans.big': ['card.head.fast', 'card.big', 'ask.start.heavy'], 'ans.unknown': ['card.head.unknown', undefined, 'ask.start.unknown'], 'ans.unknown.perhaps': ['card.head.unknown', undefined, 'ask.start.unknown'] }
try {
  const p = await c.page('about:blank'); await p.run('document.body.innerHTML = "<canvas></canvas>"; 1'); for (const f of ['picture', 'adapter', 'say', 'card'].map(n => `../web/js/${n}.js`)) await p.run(at(f) + '\n;1')
  for (const f of files) {
    const report = execFileSync(engine, [f, '--json', '--show', 'names', '--prices', prices, '--cores', '10'], { maxBuffer: 1e9 }).toString(); if (JSON.parse(report).problem) continue
    for (const lang of ['en', 'ar']) { n++
      const o = await p.run(`(async () => { const r = ${report.trim()}, t = ${JSON.stringify(T[lang])}, v = Adapter.view(r, 'x'), s = Say.first(r, n => r.sheets[n - 1].name); return { page: s.lines.map(l => l[0]), fine: !!s.fine, card: s.card.map(l => l[0]), ask: s.ask, head: t[s.lines[0][0]], shown: await Card.draw(document.querySelector('canvas'), v, t, { view: s.view, lines: s.card }), state: r.prices.state, felt: r.answer.calculate_everything.felt } })()`), rule = ALLOWED[o.page[0]], wrong = []
      if (o.fine !== (o.card[0] === 'card.head.fine') || o.fine !== o.head.startsWith(T[lang]['ans.fine'].split('. ')[0])) wrong.push('the card clears the file, or the page does, but not both')
      if (rule && (rule[0] !== o.card[0] || ![rule[1]].flat().includes(o.card[1]) || rule[2] !== o.ask)) wrong.push('other words than the page')
      if (!rule && (!/^card\.head(\.maybe|\.each|\.each\.maybe)?$/.test(o.card[0]) || o.ask !== 'ask.start.slow')) wrong.push('a slow file, but the card or the question says something else')
      if (/[{}]|undefined|NaN/.test(o.shown.join(''))) wrong.push('a hole is open'); if ((o.state === 'none') !== (o.page[0] === 'ans.none' || JSON.parse(report).file.formulas === 0)) wrong.push('state ' + o.state)
      bad += wrong.length > 0; if (lang === 'en' || wrong.length) console.log(wrong.length ? 'BAD ' : 'ok  ', basename(f).slice(0, 44).padEnd(45), o.page[0].padEnd(20), '|', o.shown.join(' / '), wrong.join('; ')) } }
} finally { await c.close() }
console.log(n, 'answers,', bad, 'in which page, card and question do not agree'); process.exit(bad ? 1 : 0)
