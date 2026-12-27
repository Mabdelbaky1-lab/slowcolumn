// Helps tests/states.mjs and tests/attack.mjs: one visitor on the built page, who gives it the stored answers of fixtures/ instead of files, so every state can be reached.
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { texts } from '../tools/texts.mjs'
export const ALL = texts()
export const report = (name, kind = 'measured') => JSON.parse(readFileSync(new URL(`../fixtures/${kind}/${name}.json`, import.meta.url), 'utf8'))

// Between page and worker: as long as window.instead holds answers, they come back in place of the engine's own. The clipboard and the saved files are only noted
const HOOK = `{ const real = Worker.prototype.postMessage; window.asked = []; Worker.prototype.postMessage = function (m, x) { if (window.instead?.length) { asked.push(m.program); const report = instead.shift(); if (report !== 'never') setTimeout(() => this.onmessage({ data: { report } }), 2) } else real.call(this, m, x) }
  window.copied = []; window.saved = 0; window.drawn = []; Object.defineProperty(navigator, 'clipboard', { value: { writeText: async s => { if (window.shut) throw new Error('no'); copied.push(s) }, write: async () => { throw new Error('no') } } })
  const click = HTMLAnchorElement.prototype.click; HTMLAnchorElement.prototype.click = function () { if (this.download) saved++; else click.call(this) }
  const fill = CanvasRenderingContext2D.prototype.fillText; CanvasRenderingContext2D.prototype.fillText = function (s, ...r) { drawn.push(String(s)); return fill.call(this, s, ...r) } }`

export async function visit(c, site, lang, { page = 'index.html', platform = 'Win32', ...look } = {}) {
  const p = await c.page('about:blank', look); await p.tell('Emulation.setUserAgentOverride', { userAgent: await p.run('navigator.userAgent'), platform }); await p.tell('Page.addScriptToEvaluateOnNewDocument', { source: HOOK })
  await p.goto(pathToFileURL(resolve(site, page)).href + '?lang=' + lang); await p.wait(60)
  const all = JSON.stringify, seen = () => p.run('window.seen ?? 0')
  const me = {
    p, t: ALL[lang], run: p.run, wait: p.wait,
    /** reports: answers of the engine, one for each file. They are dropped on the page together. */
    async show(reports, names = reports.map((_, i) => `book-${i + 1}.xlsx`)) {
      const n = await seen(); await p.run(`(() => { window.instead = ${all(reports)}; const d = new DataTransfer(); ${all(names)}.forEach((n, i) => d.items.add(new File(['x'], n, { lastModified: 1e12 + i }))); (document.querySelector('main') ?? document.body).dispatchEvent(new DragEvent('drop', { dataTransfer: d, bubbles: true, cancelable: true })) })()`)
      if (!reports.includes('never')) await me.after(n)
    },
    async after(n) { for (let i = 0; i < 300 && await seen() === n; i++) await p.wait(10); await p.wait(60) },
    async fresh(...reports) { await p.run(`document.querySelector('.name')?.click()`); await p.wait(20); await me.show(reports) },
    text: s => p.run(`[...document.querySelectorAll(${all(s)})].filter(e => e.checkVisibility()).map(e => e.innerText).join(' | ')`),
    has: s => p.run(`!![...document.querySelectorAll(${all(s)})].find(e => e.checkVisibility())`),
    type: (s, v) => p.run(`(() => { const e = document.querySelector(${all(s)}); e.value = ${all(v)}; e.dispatchEvent(new Event('input', { bubbles: true })) })()`),
    pick: (s, v) => p.run(`(() => { const e = document.querySelector(${all(s)}); e.value = ${all(v)}; e.dispatchEvent(new Event('change', { bubbles: true })) })()`),
    async click(s) { await p.run(`(() => { const e = document.querySelector(${all(s)}); if (!e) throw new Error('nothing there: ' + ${all(s)}); e.click() })()`); await p.wait(60) },
    last: () => p.run('copied.at(-1) ?? ""'), label: () => p.run(`document.querySelector('dialog canvas').getAttribute('aria-label')`),
    async language() { await me.click('.to-other'); lang = lang === 'ar' ? 'en' : 'ar'; me.t = ALL[lang] },
  }
  return me
}
export const plain = s => s.replace(/[\u00A0\n]+/g, ' ').replace(/[\u2060\u200E\u200F]/g, '')
/** Does this text stand in x? Its holes may hold anything. */
export const stands = (text, x) => plain(text).split(/\{\w+\}/).map(s => s.trim()).filter(s => s.length > 3).every(s => plain(x).includes(s))
