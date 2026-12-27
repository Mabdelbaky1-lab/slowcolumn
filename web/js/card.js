/* The card to share: 1200 x 630, drawn on a canvas. It shows shares, times and kinds of formulas.
   It DECIDES NOTHING: which sentences are true is chosen where the first sentence of the page is chosen, and comes in as `lines`: [[key, holes], ...]. On 27 December this file still
   chose alone, and in 11 of 13 workbooks it said the opposite of the page. A key has to begin with "card.", and a hole takes only numbers and our own words, never a word of the file.
   The names go through Picture.outside, the only door: without the switch `names` no word of the file reaches this function. Always in the light colours, so it looks the same everywhere. */
(function (root) {
  'use strict'
  const C = { page: '#FFFFFF', tint: '#F4F6F7', head: '#E8ECEF', line: '#CFD6DB', ink: '#1A2329', quiet: '#54616A', worst: '#F2A600', worstLine: '#D89200', slow: '#FCE5B0', slowLine: '#EBCB84', size: '#5F7480' }
  const W = 1200, H = 630, SIDE = 56, FONT = 'Plex, system-ui, sans-serif'

  async function draw(canvas, whole, texts, { names = false, before: old = null, address = '', view = 'full', scale = 1, mine = '', lines } = {}) { // scale, mine: the waiting time that the person typed, as a factor and as words
    const pass = r => r && Picture.outside(r, texts, { names: names ? 'names' : 'none' }), result = pass(whole), before = pass(old)
    const say = Picture.speak(texts, mine ? null : result.spread), { t } = say, rtl = say.lang === 'ar', g = canvas.getContext('2d')
    canvas.width = W; canvas.height = H
    for (const f of ['400 24px Plex', '600 24px Plex']) { await document.fonts.load(f, 'abc'); if (rtl) await document.fonts.load(f, 'ابج') }
    const total = Picture.marks(result, view), quiet = ['fine', 'fast', 'hardly', 'rest'].some(k => lines[0][0] === 'card.head.' + k), all = result.sheets.flatMap(s => s.columns)
    const at = x => rtl ? W - x : x // everything is measured from the side where reading begins
    const box = (x, y, w, h, colour) => { g.fillStyle = colour; g.fillRect(rtl ? W - x - w : x, y, w, h) }
    const text = (s, x, y, font, colour = C.ink, align = 'start', ltr = false) => { g.font = `${font} ${FONT}`; g.fillStyle = colour; g.direction = ltr ? 'ltr' : rtl ? 'rtl' : 'ltr'; g.textAlign = align; g.textBaseline = 'alphabetic'; g.fillText(s, at(x), y) }
    const long = (s, font) => { g.font = `${font} ${FONT}`; return g.measureText(s).width }
    const halves = (s, font, room) => { if (long(s, font) <= room) return [s]; const w = s.split(' '); let best = null; for (let i = 1; i < w.length; i++) { const two = [w.slice(0, i).join(' '), w.slice(i).join(' ')], m = Math.max(...two.map(x => long(x, font))); if (!best || m < best.m) best = { m, two } } return best.two }

    box(0, 0, W, H, C.page)
    const time = s => all.some(c => c.unknown) ? say.fill('time.least', { time: say.plain(s * scale) }) : say.time(s * scale)
    const number = x => { if (typeof x !== 'number' || !Number.isFinite(x)) throw new Error('the card takes only numbers'); return x }, ours = (list, k) => { if (!list.test(k) || !(k in t)) throw new Error('not a word of ours'); return t[k] }
    const HOLES = { time: v => mine || time(number(v)), before: v => say.time(number(v)), share: v => say.share(Math.round(number(v.percent)), v.sure), kind: v => ours(/^kind\./, 'kind.' + v), open: v => say.mega(number(v)), part: v => say.mega(number(v)), size: v => say.mega(number(v)),
      n: v => typeof v === 'number' ? say.group(v) : 'm' in v ? say.fill('heavy.drawings', { n: say.group(number(v.n)), m: say.group(number(v.m)) }) : say.plural('heavy.rules', number(v.rules)), list: v => new Intl.ListFormat(say.lang).format(v.map(k => ours(/^has\./, k))) }
    const sentence = ([key, holes = {}]) => { ours(/^card\./, key); return say.fill(key, Object.fromEntries(Object.entries(holes).map(([h, v]) => [h, HOLES[h](v)]))) }
    const head = sentence(lines[0]), below = lines[1] ? sentence(lines[1]) : ''
    const px = [50, 47, 44].find(z => long(head, `600 ${z}px`) <= W - 2 * SIDE) || 48, big = `600 ${px}px`, rows = halves(head, big, W - 2 * SIDE), step = rtl ? 68 : 60; let y = 88
    for (const r of rows) { text(r, SIDE, y, big); y += step }
    if (below) { text(below, SIDE, y - step + 48, '400 29px', C.quiet); y += 48 }

    const foot = 86, room = H - foot - (y - 14)
    if (before) { const h = Math.min(150, Math.floor((room - 78) / 2)); strip(before, y - 4, h, W); strip(result, y + h + 34, h, Math.max(120, Math.round(W * total / (Picture.marks(before, view) || 1)))) }
    else strip(result, y - 6, Math.min(420, room - 10), W)

    // foot: sign, name, address, and what the card is
    const f = H - 34; sign(SIDE, H - 60, 32); text(t['app.name'], SIDE + 44, f, '600 24px')
    if (address) text(address, SIDE + 44 + long(t['app.name'], '600 24px') + 16, f, '400 21px', C.quiet)
    const small = t[mine ? 'card.foot.mine' : 'card.foot'], left = SIDE + 44 + long(t['app.name'], '600 24px') + (address ? 16 + long(address, '400 21px') : 0) + 30, fp = [21, 20, 19, 18, 17].find(z => long(small, `400 ${z}px`) <= W - SIDE - left) || 16
    text(small, W - SIDE, f, `400 ${fp}px`, C.quiet, 'end')

    function sign(x, y, s) { const u = s / 16, bar = (a, b, w, h, c) => box(x + a * u, y + b * u, w * u, h * u, c); for (const [a, w, c, d] of [[0, 2, '#74858F', '#B4BFC6'], [3, 2, '#74858F', '#B4BFC6'], [6, 7, '#B36B00', '#F2A600'], [14, 2, '#74858F', '#B4BFC6']]) { bar(a, 0, w, 3, c); bar(a, 4, w, 12, d) } }

    /* One picture: a head row, the columns, the tabs */
    function strip(r, top, high, width) {
      Picture.marks(r, view)
      const tab = 34, letters = 32, body = high - letters - tab, { parts, gap } = Picture.layout(r, width, { view, even: quiet }), line = Math.floor(body / 6)
      box(0, top, width, high, C.tint); let x = 0
      for (const p of parts) {
        const wide = p.items.reduce((a, b) => a + b.px, 0), own = !!p.sheets[0].sheet.rtl, items = own === rtl ? p.items : [...p.items].reverse()
        let from = x
        for (const b of items) {
          const c = b.columns[0], w = b.px, mark = b.mark, colour = mark === 'worst' ? C.worst : mark === 'slow' ? C.slow : C.page, y = top + letters
          box(from, top, w, letters, mark === 'worst' ? C.ink : C.head); box(from, y, w, body, colour)
          for (let i = 1; i < 6; i++) box(from, y + i * line - 1, w, 1, mark === 'worst' ? C.worstLine : mark === 'slow' ? C.slowLine : C.line)
          if (b.group && !mark) for (let i = 1; i < Math.min(b.count, w / 4); i++) box(from + i * w / Math.min(b.count, w / 4), y, 1, body, C.line)
          if (b.unknown) { g.save(); g.beginPath(); g.rect(rtl ? W - from - w : from, y, w, body); g.clip(); g.strokeStyle = C.head; g.lineWidth = 5; for (let i = -body; i < w + body; i += 14) { g.beginPath(); g.moveTo((rtl ? W - from - w : from) + i, y + body); g.lineTo((rtl ? W - from - w : from) + i + body, y); g.stroke() } g.restore(); text('?', from + w / 2, y + body / 2, '600 20px', C.ink, 'center', true) }
          const l = p.tiny || b.group && b.count > 1 ? '' : say.range(c.from, c.to); if (l && long(l, '600 18px') + 6 <= w) text(l, from + w / 2, top + 23, mark ? '600 18px' : '400 18px', mark === 'worst' ? C.page : mark ? C.ink : C.quiet, 'center', true)
          if (mark && c.heading && long(c.heading, '400 20px') + 24 <= w) text(c.heading, from + 12, y + 27, '400 20px')
          if (!quiet && !b.unknown && b.percent > 0) { const n = b.percent + '%', f = mark && high > 170 ? '600 46px' : mark ? '600 34px' : '600 20px'; if (long(n, f) + 14 <= w) { if (!mark) box(from + 5, y + body - 34, long(n, f) + 8, 28, C.page); text(n, from + (mark ? 12 : 9), y + body - (mark ? 18 : 13), f, C.ink, 'start', false); const s = say.when(b.time * scale, b.group ? '' : c.sure); if (mark && long(n, f) + long(s, '400 22px') + 44 <= w) text(s, from + 12 + long(n, f) + 16, y + body - 20, '400 22px') } }
          box(from + w - 1, top, 1, letters + body, C.line); from += w
        }
        from = x; for (const b of items) { if (b.mark) { const px = (b.mark === 'worst' ? 3 : 1.5), X = rtl ? W - from - b.px : from; g.strokeStyle = b.mark === 'worst' ? C.ink : C.size; g.lineWidth = px; g.strokeRect(X + px / 2, top + px / 2, b.px - px, letters + body - px) } from += b.px }
        box(x, top + letters + body, wide, tab, C.head)
        const label = p.sheets.length > 1 ? say.plural('count.sheets', p.sheets.length) : p.sheets[0].sheet.name; if (long(label, '600 18px') + 18 <= wide) text(label, x + 11, top + letters + body + 24, '600 18px')
        x += wide + gap
      }
      box(0, top, width, 1, C.line); box(0, top + high - 1, width, 1, C.line); if (width < W) { box(width - 1, top, 1, high, C.line) }
    }
    canvas.setAttribute('role', 'img'); canvas.setAttribute('aria-label', [head, below].filter(Boolean).join('. '))
    return [head, below].filter(Boolean)
  }
  root.Card = { draw, W, H }
})(window)
