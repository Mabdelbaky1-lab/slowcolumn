// The pictures of the first page on GitHub, taken from the finished page:  node tools/pictures.mjs [site] [NAMES]      -> docs/pictures/
//   answer, change   our example: the picture with its first sentence, and the first advice, opened
//   other            practice file 12: "This file is not the reason"
//   link             the picture for links, 1280 x 640. It holds the name, so it is made again after a new name
// Each one in English and Arabic; the first three light and dark. The page is asked as on Windows, because most readers have it.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { chrome } from './chrome.mjs'
import { texts } from './texts.mjs'
const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..'), OUT = join(ROOT, 'docs', 'pictures'), [folder = 'site', ...want] = process.argv.slice(2), site = resolve(folder), T = texts(), wrong = []
mkdirSync(OUT, { recursive: true })
// name: which file, first and last part of the page (the first one of its kind), space above and below
const SHOTS = { answer: ['example', '.first > div', '.file', 26, 0], change: ['example', '.todo[open]', '.todo[open]', 0, 0], other: ['healthy', '.first > div', '.tests > li', 26, 0] }
const c = await chrome()
try {
  for (const lang of ['en', 'ar']) {
    for (const mood of ['light', 'dark']) for (const [name, [file, from, to, above, below]] of Object.entries(SHOTS)) { if (want.length && !want.includes(name)) continue
      const p = await c.page('about:blank', { w: 1040, h: 900, scale: 2, dark: mood === 'dark' }); await p.tell('Emulation.setUserAgentOverride', { userAgent: await p.run('navigator.userAgent'), platform: 'Win32' })
      await p.goto(pathToFileURL(join(site, lang === 'ar' ? 'ar' : '', 'index.html')).href)
      if (file === 'example') await p.click(`document.querySelector('#example')`); else await p.files(join(site, lang === 'ar' ? 'ar' : '', 'practice', 'files', 'practice-12.xlsx'))
      for (let i = 0; i < 300 && !await p.run('window.seen ?? 0'); i++) await p.wait(20)
      await p.run(`document.querySelectorAll('.acts').forEach(e => e.remove()); document.querySelector('.over') && dispatchEvent(new Event('resize')); 1`); await p.wait(900)
      const a = await p.part(`document.querySelector(${JSON.stringify(from)})`), b = await p.part(`document.querySelector(${JSON.stringify(to)})`)
      writeFileSync(join(OUT, `${name}-${lang}-${mood}.png`), await p.photo({ clip: { x: 0, y: Math.max(0, a.y - above), width: 1040, height: b.y + b.height - a.y + above + below } }))
      if (p.log.length) wrong.push(`${name} ${lang}: ${p.log.join(' | ')}`); await p.close() }
    if (!want.length || want.includes('link')) {
      const t = T[lang], esc = s => s.replace(/[&<>]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]), css = readFileSync(join(ROOT, 'web', 'look.css'), 'utf8').replace(/url\((fonts\/[\w-]+\.woff2)\)/g, (_, f) => `url(data:font/woff2;base64,${readFileSync(join(ROOT, 'web', f)).toString('base64')})`)
      // Letter, width in points (0: the rest), kind
      const columns = [['A', 14], ['B', 14], ['C', 14], ['D', 14], ['E', 26], ['F', 14], ['G', 44], ['H', 170, 'slow'], ['I', 0, 'worst'], ['J', 14], ['', 14], ['', 44], ['', 14]]
      const board = `<div class="board"><div class="corner"></div><div class="side">${[1, 2, 3, 4, 5, 6, 7, 8].map(n => `<span>${n}</span>`).join('')}</div><div class="cols">${columns.map(([letter, w, kind = '']) => `<div class="c ${kind}" style="flex:${w ? `0 0 ${w}px` : '1 1 0'}"><i>${w > 20 || kind ? letter : ''}</i><b>${kind === 'worst' ? `<span class="big">${esc(t['link.big'])}</span><span class="small">${esc(t['link.small'])}</span>` : ''}</b></div>`).join('')}</div>`
        + `<div class="tabs"><div class="tab"><img src="data:image/svg+xml;base64,${readFileSync(join(ROOT, 'web', 'sign.svg')).toString('base64')}" alt="">${esc(t['app.name'])}</div><div class="more"></div><div class="more"></div><div class="more"></div></div></div>`
      const p = await c.page('about:blank', { w: 1280, h: 640 }), { frameTree } = await p.tell('Page.getFrameTree')
      await p.tell('Page.setDocumentContent', { frameId: frameTree.frame.id, html: `<!DOCTYPE html><html lang="${lang}" dir="${lang === 'ar' ? 'rtl' : 'ltr'}" class="paper"><head><meta charset="utf-8"><style>${css}</style><style>${readFileSync(join(ROOT, 'tools', 'link.css'), 'utf8')}</style></head><body class="link">${board}</body></html>` })
      await p.run('document.fonts.ready.then(() => 1)'); await p.wait(300); writeFileSync(join(OUT, `link-${lang}.png`), await p.photo()); if (p.log.length) wrong.push(p.log.join(' | ')); await p.close()
    }
  }
} finally { await c.close() }
console.log(wrong.join('\n') || 'written: docs/pictures/'); process.exit(wrong.length ? 1 : 0)
