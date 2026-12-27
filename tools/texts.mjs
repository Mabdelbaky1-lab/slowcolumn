// The text table. As a program: node tools/texts.mjs TEXT-FILES...  makes texts.csv out of blocks of four lines (only needed once).
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
const HERE = dirname(fileURLToPath(import.meta.url)), FILE = join(HERE, '..', 'texts.csv')

export function parse(csv) {
  const rows = [[]]; let cell = '', quoted = false
  for (let i = 0; i < csv.length; i++) {
    const c = csv[i]
    if (quoted) { if (c === '"' && csv[i + 1] === '"') { cell += '"'; i++ } else if (c === '"') quoted = false; else cell += c }
    else if (c === '"') quoted = true
    else if (c === ',') { rows.at(-1).push(cell); cell = '' }
    else if (c === '\n') { rows.at(-1).push(cell); cell = ''; rows.push([]) }
    else if (c !== '\r') cell += c
  }
  if (cell || rows.at(-1).length) rows.at(-1).push(cell)
  return rows.filter(r => r.length > 1)
}
const quote = s => /[",\n]/.test(s) ? '"' + s.replaceAll('"', '""') + '"' : s
export const csv = rows => rows.map(r => r.map(quote).join(',')).join('\n') + '\n'
export function texts() {
  const [head, ...rows] = parse(readFileSync(FILE, 'utf8')), all = { en: {}, ar: {} }
  for (const [key, en, ar] of rows) { if (key in all.en) throw new Error('twice: ' + key); all.en[key] = en; all.ar[key] = ar }
  return all
}
if (process.argv[1] === fileURLToPath(import.meta.url) && process.argv.length > 2) {
  const rows = [['key', 'english', 'arabic', 'where']]
  for (const f of process.argv.slice(2)) {
    const lines = readFileSync(f, 'utf8').split('\n')
    for (let i = 0; i + 3 < lines.length; i += 5) { if (!/^[a-z.0-9]+$/.test(lines[i])) throw new Error(`${f} line ${i + 1}: ${lines[i]}`); rows.push([lines[i], lines[i + 1], lines[i + 2], lines[i + 3] || 'part of a sentence']) }
  }
  writeFileSync(FILE, csv(rows)); console.log(rows.length - 1, 'texts')
}
