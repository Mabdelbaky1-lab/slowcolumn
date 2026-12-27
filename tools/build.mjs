// Builds the module and the site. The same source always gives the same bytes: no time, no random number, every list sorted.
//   node tools/build.mjs            target/…/engine_web.wasm and the folder site/, which works without a server
//   node tools/build.mjs --proofs   only the module for the proofs, which also shows formulas that the real program has not confirmed yet (proof/module.sh)
// It stops when a text is missing, stands twice or has other {holes} in Arabic, and when a page is larger than allowed.
// It never asks about prices: whether the site may be published is the question of proof/may_publish.py.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { createRequire } from 'node:module'
import { homedir } from 'node:os'
import { delimiter, dirname, join, relative, sep } from 'node:path'
import { fileURLToPath } from 'node:url'
import { gzipSync } from 'node:zlib'
import { texts } from './texts.mjs'

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..'), SITE = join(ROOT, 'site'), SAMPLES = join(ROOT, 'samples', 'out')
const LANGS = ['en', 'ar'], TWELVE = Array.from({ length: 12 }, (_, i) => String(i + 1).padStart(2, '0'))
// What a page may weigh at most, as it is and packed with gzip
const LIMITS = { tool: [2.7e6, 1.15e6], practice: [6.9e6, 3.7e6] }
// The scripts of the page, in the order in which they need each other
const SCRIPTS = ['old', 'picture', 'words', 'adapter', 'card', 'compare', 'outside', 'answer', 'share', 'manager', 'main']

const env = { ...process.env, PATH: process.env.PATH + delimiter + join(homedir(), '.cargo', 'bin') }
const run = (program, args, more = {}) => execFileSync(program, args, { cwd: ROOT, env, stdio: ['ignore', 'inherit', 'inherit'], ...more })
const ask = (program, args) => run(program, args, { stdio: ['ignore', 'pipe', 'ignore'] }).toString().trim()

/* ---- The module ---- */
const WEB = 'wasm32-unknown-unknown'
function makeModule(folder, feature) {
  const file = join(ROOT, folder, WEB, 'release', 'engine_web.wasm')
  // THE ONE SWITCH. Without the Rust parts for the web a detour makes a module with 64-bit memory at the same place (tools/stopgap). It runs in Chrome only and is never published.
  // As soon as the parts are there (rustup target add wasm32-unknown-unknown) this line takes the real way. Then delete tools/stopgap and the condition.
  if (!existsSync(join(ask('rustc', ['--print', 'sysroot']), 'lib', 'rustlib', WEB))) { run('tools/stopgap/make.sh', [file, ...(feature ? [feature] : [])]); return file }
  run('cargo', ['build', '--release', '--locked', '--target', WEB, '-p', 'engine-web', '--target-dir', folder, ...(feature ? ['--features', feature] : [])])
  return file
}
if (process.argv.includes('--proofs')) { console.log(relative(ROOT, makeModule('target/proofs', 'proofs'))); process.exit() }
const module = readFileSync(makeModule('target'))

/* ---- The example files. They are made, not stored ---- */
if (!existsSync(join(SAMPLES, 'truth.json'))) run('python3', ['-I', 'samples/make_samples.py', SAMPLES])
if (!existsSync(join(SAMPLES, 'example'))) run('python3', ['-I', 'samples/make_example.py', join(SAMPLES, 'example')])
const sampleNames = readdirSync(SAMPLES).filter(f => f.endsWith('.xlsx')).sort()
const sample = (nr, lang) => sampleNames.find(f => f.startsWith(nr) && f.endsWith(`.${lang}.xlsx`))

/* ---- Words, colours, scripts ---- */
const read = p => readFileSync(join(ROOT, p), 'utf8'), b64 = b => Buffer.from(b).toString('base64')
const project = JSON.parse(read('project.json')), T = texts(), Picture = createRequire(import.meta.url)('../web/js/picture.js')
const holes = s => [...s.matchAll(/\{\w+\}/g)].map(m => m[0]).sort().join()
for (const key of Object.keys(T.en)) if (!T.ar[key] || holes(T.en[key]) !== holes(T.ar[key])) throw new Error(`texts.csv: ${key} has no Arabic text, or other holes in it`)
const esc = s => String(s).replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c])
const json = x => JSON.stringify(x).replaceAll('<', '\\u003c'), hash = s => `'sha256-${createHash('sha256').update(s).digest('base64')}'`

let commit = ''
try { commit = ask('git', ['rev-parse', 'HEAD']); if (ask('git', ['status', '--porcelain'])) commit += '-changed' } catch { /* a copy without its history */ }
const number = read('Cargo.toml').match(/^version = "(.+)"$/m)[1], version = number + (commit ? ` (${commit.slice(0, 7)}${commit.endsWith('changed') ? '+' : ''})` : '')

const css = read('web/look.css').replace(/url\((fonts\/[\w-]+\.woff2)\)/g, (_, f) => `url(data:font/woff2;base64,${b64(readFileSync(join(ROOT, 'web', f)))})`)
if (/url\((?!data:)/.test(css)) throw new Error('look.css asks for a file')
const code = [`const MODULE = "${b64(module)}";\nconst WORKER = ${json(read('web/js/worker.js'))};\n${read('web/js/engine.js')}`, ...SCRIPTS.map(n => read(`web/js/${n}.js`))]
for (const c of code) if (/<\/script|<!--/i.test(c)) throw new Error('a script would end too early')
const policy = ["default-src 'none'", `script-src ${code.map(hash).join(' ')} 'wasm-unsafe-eval'`, `style-src ${hash(css)}`, 'font-src data:', 'img-src data: blob:', 'worker-src blob:', "connect-src 'none'", "form-action 'none'", "base-uri 'none'"].join('; ')

/* Fills {{key}}: first our own values, then texts.csv. A key that nobody knows stops the build. What a text itself holds in {…} stands in INSIDE. */
const INSIDE = { '{rule}': `<code dir="ltr" class="f"><span>connect-src 'none'</span></code>`, '{keys}': '<span class="keys" data-mac="Option+Command+I" dir="ltr">F12</span>', '{version}': esc(version) }
const fill = (html, lang, own) => html.replace(/\{\{([\w.]+)\}\}/g, (_, key) => {
  if (key in own) return own[key]
  if (!(key in T[lang])) throw new Error('no text: ' + key)
  return esc(T[lang][key]).replace(/\{\w+\}/g, h => INSIDE[h] ?? (() => { throw new Error(`${key}: no value for ${h}`) })())
})

/* ---- The pages: the tool and the practice files, each once for every language ---- */
rmSync(SITE, { recursive: true, force: true })
const put = (file, bytes) => { const to = join(SITE, file); mkdirSync(dirname(to), { recursive: true }); writeFileSync(to, bytes) }
const place = (kind, lang) => (lang === 'ar' ? 'ar/' : '') + (kind === 'practice' ? 'practice/' : '')

for (const kind of ['tool', 'practice']) for (const home of LANGS) {
  const folder = place(kind, home), up = '../'.repeat(folder.split('/').length - 1), other = l => LANGS.find(x => x !== l)
  const rows = lang => TWELVE.map(nr => {
    const file = sample(nr, home), bytes = readFileSync(join(SAMPLES, file)), repaired = join(SAMPLES, 'after', file), name = `practice-${nr}.xlsx`, again = `practice-${nr}-repaired.xlsx`
    put(`${folder}files/${name}`, bytes); if (existsSync(repaired)) put(`${folder}files/${again}`, readFileSync(repaired))
    return `<tr><th scope="row"><bdi dir="ltr">${name}</bdi></th><td>{{practice.${nr}}}<p class="reason" hidden>{{practice.why.${nr}}}</p></td><td class="n">${esc(Picture.speak(T[lang]).mega(bytes.length))}</td><td class="acts-file"><button type="button" class="button little" data-open="${nr}">{{practice.open}}</button><a href="files/${name}" download>{{practice.load}}</a>${existsSync(repaired) ? `<a href="files/${again}" class="reason" download hidden>{{practice.after}}</a>` : ''}</td></tr>`
  }).join('\n')
  const own = lang => ({ 'link.home': up + place('tool', lang) + 'index.html', 'link.practice': up + place('practice', lang) + 'index.html', 'link.other': up + place(kind, other(lang)) + 'index.html', other: other(lang), 'project.repository': esc(project.repository) })
  const pages = Object.fromEntries(LANGS.map(l => [l, fill(kind === 'tool' ? read('web/start.html') : read('web/practice.html').replace('{{rows}}', () => rows(l)), l, own(l))]))
  const files = kind === 'tool' ? LANGS.map(l => ['sample-' + l, join('example', `example.${l}.xlsx`)]) : TWELVE.map(nr => ['practice-' + nr, sample(nr, home)])
  const page = fill(read('web/page.html'), home, {
    lang: home, dir: home === 'ar' ? 'rtl' : 'ltr', policy, title: esc(`${T[home]['app.name']}: ${T[home][kind === 'tool' ? 'start.head' : 'practice.head']}`), kind, fixed: folder && home, css,
    here: esc(project.address + folder), 'here.en': esc(project.address + place(kind, 'en')), 'here.ar': esc(project.address + place(kind, 'ar')), 'here.picture': esc(`${project.address}link-${home}.png`), icon: 'data:image/svg+xml;base64,' + b64(read('web/sign.svg')),
    body: pages[home], texts: json(T), pages: json(pages), files: files.map(([id, f]) => `<script type="text/plain" id="${id}">${b64(readFileSync(join(SAMPLES, f)))}</script>`).join('\n'), scripts: code.map(c => `<script>${c}</script>`).join('\n'),
  })
  const bytes = Buffer.from(page), packed = gzipSync(bytes, { level: 9 }).length, [most, mostPacked] = LIMITS[kind]
  console.log(`site/${folder}index.html`.padEnd(32), `${(bytes.length / 1e6).toFixed(2)} MB, packed ${(packed / 1e6).toFixed(2)} MB`)
  if (bytes.length > most || packed > mostPacked) throw new Error(`larger than allowed: ${most / 1e6} MB, packed ${mostPacked / 1e6} MB`)
  put(`${folder}index.html`, bytes)
}

for (const lang of LANGS) put(`link-${lang}.png`, readFileSync(join(ROOT, 'docs', 'pictures', `link-${lang}.png`))) // shown by chat programs beside a link to the page (tools/pictures.mjs). The page itself never loads it

/* ---- From which source, and the checksums ---- */
put('commit.txt', (commit || 'unknown') + '\n')
const all = readdirSync(SITE, { recursive: true, withFileTypes: true }).filter(f => f.isFile()).map(f => relative(SITE, join(f.parentPath, f.name)).split(sep).join('/')).sort()
put('SHA256SUMS', all.map(f => `${createHash('sha256').update(readFileSync(join(SITE, f))).digest('hex')}  ${f}\n`).join(''))
console.log(all.length + 1, 'files, version', version)
