// Every test that needs only Chrome and the finished site, one after the other:  node tests/all.mjs site [NAMES]
//   PROGRAM=target/release/NAME node tests/all.mjs site       also the test that compares the page with the command
// It makes the workbooks that are not there yet (samples/out). It ends with 1 when one test is wrong or missing.
import { spawnSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..'), [folder = 'site', ...only] = process.argv.slice(2), site = resolve(folder), page = join(site, 'index.html'), PROGRAM = process.env.PROGRAM && resolve(process.env.PROGRAM)
const OUT = join(ROOT, 'samples', 'out'), python = process.platform === 'win32' ? 'python' : 'python3'
const run = (program, args) => { const r = spawnSync(program, args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 1e9 }); return { code: r.status ?? 1, text: `${r.stdout ?? ''}${r.stderr ?? ''}${r.error ?? ''}`.trimEnd() } }
const make = (missing, ...args) => { if (existsSync(join(OUT, missing))) return; const r = run(python, ['-I', ...args]); if (r.code) { console.log(r.text); process.exit(1) } }
make('truth.json', 'samples/make_samples.py', OUT); make('example', 'samples/make_example.py', join(OUT, 'example')); make('nasty', 'tests/more_workbooks.py', OUT)

const TESTS = [
  ['layout', 'layout.mjs'], ['samples', 'samples.mjs', page, OUT], ['pages', 'pages.mjs', site], ['no-request', 'no-request.mjs', page, join(OUT, '12-healthy.en.xlsx')], ['nasty-files', 'nasty-files.mjs', page, join(OUT, 'nasty')],
  ['card-agrees', 'card-agrees.mjs'], ['states', 'states.mjs', site], ['attack', 'attack.mjs', site], ...(PROGRAM ? [['words-agree', 'words-agree.mjs', page, PROGRAM, OUT]] : []),
]
let bad = 0
for (const [name, file, ...args] of TESTS) {
  if (only.length && !only.includes(name)) continue
  const from = Date.now(), r = existsSync(join(ROOT, 'tests', file)) ? run(process.execPath, [join('tests', file), ...args]) : { code: 1, text: `tests/${file} is not there` }, lines = r.text.split('\n')
  console.log(`${r.code ? 'BAD ' : 'ok  '} ${name.padEnd(12)} ${String(Math.round((Date.now() - from) / 1000)).padStart(4)} s   ${r.code ? '' : lines.at(-1).slice(0, 120)}`)
  if (r.code) { bad++; console.log(lines.slice(-60).map(l => '       ' + l.slice(0, 600)).join('\n')) }
}
if (!PROGRAM && !only.length) console.log('not run: words-agree. It needs the command: PROGRAM=target/release/…')
console.log(bad, 'tests wrong'); process.exit(bad ? 1 : 0)
