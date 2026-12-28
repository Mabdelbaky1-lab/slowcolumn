// One hand for every browser, so that tests/way.mjs is the same in all of them: any('chrome' | 'edge' | 'firefox' | 'safari' | 'webkit').
// Chrome, Edge, Firefox and Safari are driven by the programs of their makers (drivers.mjs). Without such a program Chrome is driven directly (chrome.mjs).
// webkit is the engine of Safari without its windows, on a Mac (webkit.mjs): there the page opens the window for files, and the test chooses like a person.
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { basename } from 'node:path'
import { chrome } from './chrome.mjs'
import { drive } from './drivers.mjs'
import { webkit } from './webkit.mjs'

// A page that was kept on the disk with an answer in it holds an old field for files too. The living one listens
export const FIELD = `([...document.querySelectorAll('#file')].find(e => e.onchange) ?? [...document.querySelectorAll('#file')].at(-1))`
const find = css => `document.querySelector(${JSON.stringify(css)})`
// The driver of Safari puts a file into the field that the page may not read then ("NotFoundError", Safari 27.2). A person's file can be read: that is
// tried with webkit, where the page opens the window for files. So Safari gets its files from a script.
const byScript = paths => `(() => { const d = new DataTransfer(), e = ${FIELD}; for (const [n, b] of ${JSON.stringify(paths.map(p => [basename(p), readFileSync(p).toString('base64')]))}) d.items.add(new File([Uint8Array.from(atob(b), c => c.charCodeAt(0))], n)); e.files = d.files; e.dispatchEvent(new Event('change', { bubbles: true })); return 1 })()`

/** Gives nothing when this browser cannot be driven on this computer. */
export async function any(name) {
  if (name === 'webkit') {
    if (process.platform !== 'darwin') return
    const b = await webkit(), system = await b.page('about:blank'), { run } = system
    return {
      name, version: execFileSync('defaults', ['read', '/Applications/Safari.app/Contents/Info', 'CFBundleShortVersionString']).toString().trim(), run, shot: system.photo, close: b.close, size: system.size,
      open: async address => { await b.go(address) },
      click: css => run(`(() => { ${find(css)}.click(); return 1 })()`),
      type: (css, text) => run(`(() => { const e = ${find(css)}; e.focus(); for (const c of ${JSON.stringify(text)}) { e.value += c; e.dispatchEvent(new Event('input', { bubbles: true })) } return 1 })()`),
      clear: css => run(`(() => { const e = ${find(css)}; e.value = ''; e.dispatchEvent(new Event('input', { bubbles: true })); return 1 })()`),
      files: async paths => { await system.choose(paths); await run(`${FIELD}.click() ?? 1`) },
    }
  }
  const b = await drive(name)
  if (b) {
    return { ...b,
      clear: css => b.run(`(() => { const e = ${find(css)}; e.value = ''; e.dispatchEvent(new Event('input', { bubbles: true })); return 1 })()`),
      files: async paths => { if (name === 'safari') return b.run(byScript(paths)); await b.run(`${FIELD}.classList.add('for-the-test') ?? 1`); await b.files('.for-the-test', paths) },
    }
  }
  if (name !== 'chrome') return
  const c = await chrome(), p = await c.page('about:blank')
  return {
    name, version: (await p.run('navigator.userAgent')).match(/Chrome\/([\d.]+)/)[1], open: p.goto, run: p.run, size: p.size, shot: p.photo, close: c.close, files: paths => p.files(paths, FIELD), key: p.key, log: p.log,
    click: css => p.click(find(css)), type: async (css, text) => { await p.click(find(css)); for (const letter of text) await p.key(letter) },
    clear: css => p.run(`(() => { const e = ${find(css)}; e.value = ''; e.dispatchEvent(new Event('input', { bubbles: true })) })()`),
  }
}
