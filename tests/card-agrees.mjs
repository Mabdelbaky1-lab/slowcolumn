// Page, card and question must say the same about every workbook:  node tests/card-agrees.mjs [FOLDER-WITH-REPORTS ...]     (without a folder: fixtures/today and fixtures/measured)
// The reports are answers of the real engine, with both lists of prices. The words come from the scripts of the page, in Chrome, in both languages. Rules:
//   "This workbook is not the reason" stands on the card exactly when the first sentence of the page says so
//   every first sentence has its own card and its own first line of the question (ALLOWED)
//   no word of the file and no open hole stands on the card; no sentence of the page about times when no price was used
import { existsSync, readFileSync, readdirSync } from 'node:fs'
import { basename, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { chrome } from '../tools/chrome.mjs'
import { texts } from '../tools/texts.mjs'
const ROOT = join(fileURLToPath(new URL('..', import.meta.url))), given = process.argv.slice(2), folders = given.length ? given : ['today', 'measured'].map(k => join(ROOT, 'fixtures', k)), T = texts(), at = f => readFileSync(join(ROOT, f), 'utf8')
const fast = (card, ask = 'heavy') => ['card.head.fast', card, 'ask.start.' + ask], unknown = ['card.head.unknown', undefined, 'ask.start.unknown']
const ALLOWED = { 'ans.fine': ['card.head.fine', 'card.fine', 'ask.start'], 'ans.none': ['card.head.fine', 'card.none', 'ask.start.none'], 'ans.hardly': ['card.head.hardly', ['card.hardly', 'card.rest'], 'ask.start.hardly'], 'ans.fine.rest': ['card.head.rest', 'card.rest', 'ask.start.rest'], 'ans.fine.partly': fast('card.partly', 'unknown'),
  'ans.rules': fast('card.rules'), 'ans.heavy': fast('card.heavy'), 'ans.heavy.file': fast('card.heavy.file'), 'ans.names': fast('card.names'), 'ans.links': fast('card.links'), 'ans.links.one': fast('card.links'), 'ans.empty': fast('card.empty'), 'ans.big': fast('card.big'), 'ans.unknown': unknown, 'ans.unknown.perhaps': unknown }
// As long as web/js/say.js is there, the page chooses its sentences with it. Afterwards they stand in the report, under "say"
const old = existsSync(join(ROOT, 'web/js/say.js')), scripts = old ? ['picture', 'adapter', 'say', 'card'] : ['picture', 'words', 'adapter', 'card']
let bad = 0, n = 0; const seen = new Set(), c = await chrome()
try {
  const p = await c.page('about:blank'); await p.run('document.body.innerHTML = "<canvas></canvas>"; 1'); for (const f of scripts) await p.run(at(`web/js/${f}.js`) + '\n;1')
  for (const folder of folders) for (const f of readdirSync(folder).filter(f => f.endsWith('.json')).sort()) {
    const text = readFileSync(join(folder, f), 'utf8'), r = JSON.parse(text); if (r.problem) continue
    for (const lang of ['en', 'ar']) { n++
      const o = await p.run(`(async () => { const r = ${text.trim()}, t = ${JSON.stringify(T[lang])}, v = Adapter.view(r, 'x'), s = ${old ? `(s => ({ first: s.lines[0][0], fine: !!s.fine, card: s.card.map(l => l[0]), ask: s.ask, lines: s.card, view: s.view }))(Say.first(r, n => r.sheets[n - 1].name))`
        : `(s => ({ first: s.first.key, fine: s.not_the_reason, card: s.card.map(l => l.key), ask: s.ask.key, lines: s.card, view: s.view === 'everything' ? 'full' : 'edit' }))(r.say)`}
        return { ...s, lines: 0, shown: await Card.draw(document.querySelector('canvas'), v, t, { view: s.view, lines: s.lines }) } })()`), rule = ALLOWED[o.first], wrong = []; seen.add(o.first)
      if (o.fine !== (o.card[0] === 'card.head.fine') || o.fine !== ['ans.fine', 'ans.none'].includes(o.first)) wrong.push('the card clears the file, or the page does, but not both')
      if (rule && (rule[0] !== o.card[0] || ![rule[1]].flat().includes(o.card[1]) || rule[2] !== o.ask)) wrong.push('other words than the page')
      if (!rule && (!/^card\.head(\.maybe|\.each|\.each\.maybe)?$/.test(o.card[0]) || o.ask !== 'ask.start.slow')) wrong.push('a slow file, but the card or the question says something else')
      if (/[{}]|undefined|NaN/.test(o.shown.join(''))) wrong.push('a hole is open')
      if ((r.prices.state === 'none') !== (r.file.formulas === 0)) wrong.push('state ' + r.prices.state)
      bad += wrong.length > 0; if (wrong.length || given.length && lang === 'en') console.log(wrong.length ? 'BAD ' : 'ok  ', `${basename(folder)}/${f}`.slice(0, 52).padEnd(53), lang, o.first.padEnd(20), o.card.join(' '), o.ask, '|', o.shown.join(' / '), wrong.join('; ')) } }
} finally { await c.close() }
console.log(n, 'answers with', seen.size, 'different first sentences,', bad, 'in which page, card and question do not agree'); process.exit(bad || !n ? 1 : 0)
