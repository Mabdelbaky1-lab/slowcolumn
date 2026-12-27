// Drives one Chrome without a window through a pipe (no port, no package). The profile lies below target/ and is deleted at the end.
// Only the process that was started here is stopped.
import { spawn } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const WORK = join(dirname(fileURLToPath(import.meta.url)), '..', 'target', 'browsers')
const PLACES = { darwin: '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', win32: 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe' }
const CHROME = process.env.CHROME ?? PLACES[process.platform] ?? 'google-chrome'
const QUIET = ['--disable-gpu', '--no-first-run', '--no-default-browser-check', '--disable-sync', '--disable-background-networking', '--disable-component-update',
  '--mute-audio', '--use-mock-keychain', '--password-store=basic', '--hide-scrollbars',
  '--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE localhost, EXCLUDE 127.0.0.1'] // only this computer exists, so no page can lean on another address. This computer has to exist: otherwise tests/no-request.mjs would prove nothing
// A server with Linux has no mouse. Without one the page shows its words for fingers, and the tests look for the other ones
const MOUSE = process.platform === 'linux' ? ['--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4'] : []
const KEYS = { Tab: 9, Enter: 13, Escape: 27, ' ': 32, End: 35, Home: 36, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40 }
const wait = ms => new Promise(done => setTimeout(done, ms))

export async function chrome() {
  mkdirSync(WORK, { recursive: true }); const profile = mkdtempSync(join(WORK, 'chrome-'))
  const child = spawn(CHROME, ['--headless=new', '--remote-debugging-pipe', `--user-data-dir=${profile}`, ...QUIET, ...MOUSE, 'about:blank'], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] })
  child.on('error', e => { console.error(`Chrome does not start (${CHROME}): ${e.message}. Another place: CHROME=…`); process.exit(1) })
  const kill = () => child.kill('SIGKILL')
  process.on('exit', kill)
  for (const s of ['SIGINT', 'SIGTERM']) process.once(s, () => process.exit(1))
  const [, , , orders, answers] = child.stdio, open = new Map(), heard = []
  let count = 0, rest = Buffer.alloc(0)
  const send = (method, params = {}, sessionId) => new Promise((done, failed) => {
    const id = ++count, late = setTimeout(() => { open.delete(id); failed(new Error('no answer to ' + method)) }, 50000)
    open.set(id, { done, failed, late }); orders.write(JSON.stringify({ id, method, params, sessionId }) + '\0')
  })
  answers.on('data', part => {
    rest = Buffer.concat([rest, part])
    for (let end; (end = rest.indexOf(0)) >= 0; rest = rest.subarray(end + 1)) {
      const { id, result, error, method, params, sessionId } = JSON.parse(rest.subarray(0, end).toString())
      if (id) { const o = open.get(id); open.delete(id); if (o) { clearTimeout(o.late); error ? o.failed(new Error(error.message)) : o.done(result) } }
      else for (const h of heard) if (h.method === method && h.sessionId === sessionId) h.act(params)
    }
  })
  orders.on('error', () => {})
  return {
    pid: child.pid,
    /** log: everything that went wrong on the page. asked: every address the page has asked for. */
    async page(url, { w = 1440, h = 900, scale = 1, mobile = false, dark = false, still = true, forced = false, print = false } = {}) {
      const { targetId } = await send('Target.createTarget', { url: 'about:blank' })
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true })
      const tell = (m, p) => send(m, p, sessionId), log = [], asked = []
      const on = (method, act) => heard.push({ method, sessionId, act })
      let loaded = () => {}
      on('Runtime.exceptionThrown', e => log.push(e.exceptionDetails.exception?.description ?? e.exceptionDetails.text))
      on('Runtime.consoleAPICalled', e => log.push(e.args.map(a => a.value ?? a.description).join(' ')))
      on('Log.entryAdded', e => log.push(e.entry.text + ' ' + (e.entry.url ?? '')))
      on('Network.requestWillBeSent', e => asked.push(e.request.url))
      on('Page.loadEventFired', () => loaded())
      for (const p of ['Page', 'Runtime', 'Network', 'Log']) await tell(p + '.enable')
      const size = (width, height, s = scale) => tell('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: s, mobile })
      await size(w, h)
      if (mobile) await tell('Emulation.setTouchEmulationEnabled', { enabled: true })
      const mood = (d = dark, s = still, f = forced) => tell('Emulation.setEmulatedMedia', { media: print ? 'print' : '', features: [
        { name: 'prefers-color-scheme', value: d ? 'dark' : 'light' }, { name: 'prefers-reduced-motion', value: s ? 'reduce' : 'no-preference' }, { name: 'forced-colors', value: f ? 'active' : 'none' }] })
      await mood()
      const run = async code => {
        const { result, exceptionDetails: e } = await tell('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true })
        if (e) throw new Error((e.exception?.description ?? e.text) + '\n  in: ' + code.slice(0, 200))
        return result.value
      }
      const goto = async u => { const ready = new Promise(d => { loaded = d }); const { errorText } = await tell('Page.navigate', { url: u }); if (errorText) throw new Error(u + ': ' + errorText); await ready; await run('document.fonts.ready.then(() => 1)') }
      await goto(url)
      const mouse = (type, x, y, more = {}) => tell('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', ...more })
      const middle = find => run(`(() => { const e = ${find}; if (!e) throw new Error('nothing there'); e.scrollIntoView({ block: 'center', behavior: 'instant' }); const b = e.getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 } })()`)
      return {
        log, asked, run, tell, size, mood, goto, wait,
        async photo({ full = false, clip, scale: s = 1 } = {}) {
          let c = clip
          if (full) { const { width, height } = await run('({ width: innerWidth, height: Math.ceil(document.documentElement.scrollHeight) })'); if (height > await run('innerHeight')) c = { x: 0, y: 0, width, height } } // a page as high as the window needs no clip: with one, Chrome moves pages from right to left
          return Buffer.from((await tell('Page.captureScreenshot', { format: 'png', captureBeyondViewport: !!c, ...(c && { clip: { scale: s, ...c } }) })).data, 'base64')
        },
        async part(find) { return run(`(() => { const b = (${find}).getBoundingClientRect(); return { x: b.x + scrollX, y: b.y + scrollY, width: b.width, height: b.height } })()`) },
        async click(find) { const { x, y } = await middle(find); await mouse('mouseMoved', x, y); await mouse('mousePressed', x, y, { clickCount: 1 }); await mouse('mouseReleased', x, y, { clickCount: 1 }) },
        async hover(find) { const { x, y } = await middle(find); await mouse('mouseMoved', x, y) },
        async key(key) { const one = { key, code: key === ' ' ? 'Space' : key, windowsVirtualKeyCode: KEYS[key] ?? key.toUpperCase().charCodeAt(0) }
          await tell('Input.dispatchKeyEvent', { type: 'keyDown', ...one, text: key === 'Enter' ? '\r' : [...key].length === 1 ? key : undefined }); await tell('Input.dispatchKeyEvent', { type: 'keyUp', ...one }) },
        /** What a person does in the window for choosing files. */
        async files(paths, field = `document.querySelector('#file')`) { const { result } = await tell('Runtime.evaluate', { expression: field }); await tell('DOM.setFileInputFiles', { objectId: result.objectId, files: [paths].flat() }) },
        tree: async () => (await tell('Accessibility.getFullAXTree')).nodes,
        close: () => send('Target.closeTarget', { targetId }),
      }
    },
    async close() {
      const ended = new Promise(d => child.on('exit', d))
      await Promise.race([send('Browser.close').catch(() => {}), wait(3000)])
      await Promise.race([ended, wait(3000).then(kill)])
      for (const p of child.stdio) p?.destroy()
      for (const { late } of open.values()) clearTimeout(late)
      rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
    },
  }
}
