// The page can send nothing to anybody:  node tests/no-request.mjs site/index.html WORKBOOK.xlsx
// The built page reads a file. Then somebody who could run code inside the page tries 8 ways to send something, and 5 more from a worker that the page starts.
// A server on this computer counts who knocks. Everything has to be blocked, and the server must see nobody.
import { createServer } from 'node:http'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { chrome } from '../tools/chrome.mjs'
const [page, book] = process.argv.slice(2).map(p => resolve(p)), knocks = []
const server = createServer((q, a) => { knocks.push(q.url); a.setHeader('Access-Control-Allow-Origin', '*'); a.end('postMessage("loaded")') })
await new Promise(ok => server.listen(0, '127.0.0.1', ok))
const spy = `http://127.0.0.1:${server.address().port}`, c = await chrome()
let bad = 0; const must = (ok, what, more = '') => { if (!ok) bad++; console.log(ok ? 'ok  ' : 'BAD ', what, more) }
const tries = `[
  ['fetch', () => fetch('${spy}/fetch')], ['old request', () => new Promise((ok, no) => { const x = new XMLHttpRequest(); x.onload = ok; x.onerror = no; x.open('GET', '${spy}/xhr'); x.send() })],
  ['web socket', () => new Promise((ok, no) => { const s = new WebSocket('${spy.replace('http', 'ws')}/ws'); s.onopen = ok; s.onerror = no })],
  ['event source', () => new Promise((ok, no) => { const s = new EventSource('${spy}/es'); s.onopen = ok; s.onerror = no })],
  ['foreign script', () => typeof importScripts === 'function' ? importScripts('${spy}/script') : new Promise((ok, no) => { const s = document.createElement('script'); s.src = '${spy}/script'; s.onload = ok; s.onerror = no; document.head.append(s) })],
  ...(typeof document === 'object' ? [['picture', () => new Promise((ok, no) => { const i = new Image(); i.onload = ok; i.onerror = no; i.src = '${spy}/picture' })],
    ['beacon', async () => { let kept; addEventListener('securitypolicyviolation', () => { kept = true }, { once: true }); const taken = navigator.sendBeacon('${spy}/beacon', 'x'); await new Promise(ok => setTimeout(ok, 300)); if (!taken || kept) throw 0 }],
    ['frame', () => new Promise((ok, no) => { const f = document.createElement('iframe'); f.src = '${spy}/frame'; f.onload = () => no('empty'); document.body.append(f); setTimeout(no, 500) })]] : [])]`
const attempt = `(async () => { const out = []; for (const [n, f] of ${tries}) { try { await f(); out.push(n + ' WENT OUT') } catch { out.push(n + ' blocked') } } return out })()`
try {
  const p = await c.page('about:blank'); await p.goto(pathToFileURL(page).href); await p.wait(200); p.asked.length = 0
  const { root } = await p.tell('DOM.getDocument', {}), { nodeId } = await p.tell('DOM.querySelector', { nodeId: root.nodeId, selector: '#file' })
  await p.tell('DOM.setFileInputFiles', { nodeId, files: [book] }); for (let i = 0; i < 300 && !await p.run('window.seen ?? 0'); i++) await p.wait(20)
  must(await p.run('!!window.last?.answer'), 'the page has read the file')
  must(p.asked.every(u => /^(blob|data):/.test(u)), 'and asked for nothing', [...new Set(p.asked.map(u => u.split(':')[0]))].join(', '))
  const here = await p.run(attempt); must(here.length === 8 && here.every(x => x.endsWith('blocked')), 'from the page:', here.join(', '))
  const there = await p.run(`new Promise(ok => { const w = new Worker(URL.createObjectURL(new Blob([${JSON.stringify(`${attempt}.then(x => postMessage(x))`)}]))); w.onmessage = e => ok(e.data); w.onerror = e => ok(['no worker: ' + e.message]) })`)
  must(there.length === 5 && there.every(x => x.endsWith('blocked')), 'from a worker:', there.join(', '))
  must(!knocks.length, 'the counting server saw nobody', knocks.join(' '))
} finally { await c.close(); server.close() }
console.log(bad, 'wrong'); process.exit(bad ? 1 : 0)
