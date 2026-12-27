// The arithmetic of the picture without a page:  node tests/layout.mjs
// All answers of fixtures/ and a workbook with 3,000 columns, at five widths, in both views.
import { readFileSync, readdirSync } from 'node:fs'
import { createRequire } from 'node:module'
const need = createRequire(import.meta.url), P = need('../web/js/picture.js'), Adapter = need('../web/js/adapter.js'), at = new URL('../fixtures/', import.meta.url)
let bad = 0, n = 0; const must = (ok, what) => { if (!ok) { bad++; console.log('WRONG', what) } }
const letters = Adapter.letters, many = { file: { name: 'many', bytes: 1 }, formulas: 1, sheets: Array.from({ length: 40 }, (_, s) => ({ name: 'S' + s, rtl: s % 2 > 0, columns: Array.from({ length: 75 }, (_, i) => { const x = s === 16 && i === 36 ? 40 : s === 3 && i === 5 ? 9 : ((s * 75 + i) * 7919 % 97) / 400; return { from: letters(i + 1), to: letters(i + 1), full: x, edit: 0, formulas: 9, unknown: s === 9 && i === 9 ? 'own' : undefined, said: { full: x === 40 ? 'worst' : x === 9 ? 'slow' : s === 9 && i === 9 ? 'unknown' : '', edit: '' } } }) })) }
const all = [['many', many], ...['today', 'measured'].flatMap(kind => readdirSync(new URL(kind, at)).filter(f => f.endsWith('.json')).map(f => [`${kind} ${f}`, Adapter.view(JSON.parse(readFileSync(new URL(`${kind}/${f}`, at), 'utf8')), f)]))]
for (const [name, r] of all) for (const view of ['full', 'edit']) for (const width of [320, 358, 720, 1400, 2560]) {
  n++; const small = width < 700, even = !!r.calm?.[view], total = P.marks(r, view), t = performance.now(), { parts, gap } = P.layout(r, width, { view, small, even }), ms = performance.now() - t, boxes = parts.flatMap(p => p.items), what = `${name}, ${view}, ${width} px`
  must(boxes.reduce((a, x) => a + x.px, 0) + gap * (parts.length - 1) === width, what + ': the widths do not add up'); must(boxes.reduce((a, x) => a + x.columns.length, 0) === r.sheets.reduce((a, s) => a + s.columns.length, 0), what + ': a column is lost'); must(ms < 60, what + ': slow, ' + ms.toFixed(0) + ' ms')
  const order = parts.flatMap(p => p.sheets.map(s => s.i)); must(order.every((x, i) => i === 0 || x > order[i - 1]), what + ': wrong order of the sheets')
  for (const p of parts) if (!p.tiny) { const k = p.items.flatMap(x => x.columns.map(c => P.letters(c.from))); must(k.every((x, i) => i === 0 || x > k[i - 1]), what + ': wrong order of the columns') }
  must(boxes.every(x => x.px >= 1), what + ': a box cannot be seen: ' + Math.min(...boxes.map(x => x.px))); if (even || !total) continue
  must(boxes.every(x => x.group ? Math.abs(x.percent - x.part) <= 1.5 : x.percent === Math.round(x.part)), what + ': a percent is not the right one')
  const sum = boxes.reduce((a, x) => a + x.percent, 0), some = boxes.filter(x => x.group && x.time > 0).length; must(sum === 100 || Math.abs(100 - sum) <= Math.max(1, boxes.length / 2 - some), what + ': the percents make ' + sum)
  must(boxes.filter(x => x.mark).every(x => x.px >= (small ? 24 : 26) || boxes.length > width / 26), what + ': a marked column is too narrow to be tapped')
  const k = boxes.filter(x => !x.held && x.time > 0).map(x => x.w / x.time); must(!k.length || Math.max(...k) / Math.min(...k) < 1.0001, what + ': not in proportion')
}
for (const [s, want] of [[.3, 0], [1.4, 1], [6.2, 6], [9.4, 9], [9.6, 10], [12, 10], [13, 15], [56, 55], [58, 60], [89, 60], [91, 120], [599, 600], [700, 601]]) must(P.round(s) === want, `${s} s is shown as ${P.round(s)}, not ${want}`)
console.log(n, 'pictures,', bad ? bad + ' wrong' : 'all right'); process.exit(bad ? 1 : 0)
