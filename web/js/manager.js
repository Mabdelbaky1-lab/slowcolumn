/* One page for the manager: A4, always light, to print. With two versions of the file it shows both and the time that is gone. With one file it promises no time, because nobody has measured the changed file.
     Manager.page(ctx, pair)   pair: { before, after, rows } or null. Gives back the line with the tools, which is not printed, and the page */
(function (root) {
  'use strict'
  const { el } = root
  function page(ctx, pair) {
    const { t, words, words: { say }, state, answer, view } = ctx, { button } = Answer, both = pair && Compare.words(ctx, pair), article = el('article', 'a4'), now = pair?.before ?? answer
    const time = a => both ? both.shown(a) : words.time(a.data.seconds[view], a.data, ctx.own)
    const names = Object.assign(el('input'), { type: 'checkbox', id: 'boss-names', autocomplete: 'off', checked: state.names }), says = el('span'), hint = el('span', 'small'), day = el('p', 'day')
    says.id = 'boss-says'; says.setAttribute('role', 'status'); hint.id = 'often-hint'; hint.setAttribute('role', 'status'); day.id = 'day'
    const often = Object.assign(el('input'), { id: 'often', type: 'text', inputMode: 'numeric', autocomplete: 'off', maxLength: 4, value: state.often }); often.setAttribute('aria-describedby', 'often-hint')

    /* "40 times a day, that is about 5 minutes less": only with a number that the person has typed */
    const daily = () => {
      if (!pair) return
      const n = Own.number(state.often), ok = Number.isInteger(n) && n >= 1 && n <= 500
      day.hidden = !ok; often.setAttribute('aria-invalid', !ok && n !== null); hint.textContent = ok || n === null ? '' : t['boss.often.bad']
      if (ok) day.textContent = say.fill('boss.day', { times: say.plural('count.times', n), less: both.gap(n) })
    }
    const picture = (a, part = 1) => {
      const host = el('div', 'picture'), data = state.names ? a.data : { ...Picture.outside(a.data, t), state: a.data.state }, calm = data.calm[view]
      ctx.ready(() => { if (host.clientWidth > 60) Picture.draw(host, data, t, { view, quiet: calm, even: calm, still: true, fixed: true, scale: ctx.own?.scale }) }); return host
    }
    const where = (i, from, to) => say.where(state.names ? now.data.sheets[i].name : say.fill('card.sheet', { i: i + 1 }), from, to)

    function build() {
      says.textContent = t[state.names ? 'boss.names' : 'boss.names.off']
      const table = rows => el('table', 'plainer', el('thead', '', el('tr', '', ...['again.new.where', 'boss.why', 'boss.share'].map(k => { const th = el('th', '', t[k]); th.scope = 'col'; return th }))), el('tbody', '', ...rows))
      const total = Picture.marks(now.data, view), advice = now.report.say.advice, offered = pair ? pair.rows.filter(r => r.what === 'formula').map(r => r.before.id) : advice.filter(a => a.offer.is === 'formula').map(a => a.column)
      const rows = offered.map(id => { const c = now.data.by[id], a = advice.find(a => a.column === id), { sheet } = Words.place(id), th = el('th', '', el('bdi', '', where(sheet - 1, c.from, c.to))); th.scope = 'row'; return el('tr', '', th, el('td', '', ...(a ? words.nodes(a.title, now.data, ctx.own, sheet) : [])), el('td', '', say.share(Math.round(c[view] / (total || 1) * 100), c.sure))) })
      // "Nothing else is touched" and "the results stay" only when that is what we know
      const only = !pair || pair.rows.every(r => ['formula', 'size'].includes(r.what)), added = pair && pair.rows.every(r => ['formula', 'size', 'new'].includes(r.what)), same = !pair || only && rows.length && pair.rows.every(r => r.what === 'size' || r.before.better && r.before.better.write === r.now.text[0])
      const file = a => el('div', 'file', el('div', 'wide row-file', ...(state.names ? [el('b', '', el('bdi', '', a.data.file.name))] : []), el('span', '', a.data.formulas ? say.plural('say.formulas', a.data.formulas) : t['say.formulas.none']), el('span', '', time(a)))), block = (head, text) => el('div', '', el('h2', '', t[head]), el('p', '', text))
      const sign = document.querySelector('.name svg')?.cloneNode(true) ?? state.sign.cloneNode(true); state.sign = sign
      let top
      if (pair) {
        const part = both.rank(pair.after) / (both.rank(pair.before) || 1), less = el('div', 'less', picture(pair.after)); less.style.width = part < .05 ? 0 : part * 100 + '%'
        top = [el('h1', '', say.fill('boss.head', { time: time(pair.before), after: time(pair.after) })), day, el('p', 'caption', say.fill('boss.now', { time: time(pair.before) })), picture(pair.before), file(pair.before), el('p', 'caption', say.fill('boss.after', { time: time(pair.after) })),
          el('div', 'pair', less, el('div', part < .05 ? 'saved alone' : 'saved', el('span', '', say.fill('again.saved', { time: both.gap() })))), file(pair.after)]
      } else top = [el('h1', '', words.outside(answer.report.say.card[0], answer.data, ctx.own)), el('p', 'caption', say.fill('boss.now', { time: time(answer) })), picture(answer), file(answer)]
      const sure = !ctx.own ? answer.data.state === 'estimate' ? 'boss.sure.estimate' : 'boss.sure.text' : pair ? 'boss.sure.mine' : 'card.foot.mine'
      article.replaceChildren(...top, ...(rows.length ? [el('h2', '', t['boss.what']), el('p', '', t['boss.what.text'], ...(only ? [' ', t['boss.what.only']] : added ? [' ', t['boss.what.extra']] : [])), table(rows)] : []),
        el('div', 'two', ...(same ? [block('boss.same', t['boss.same.text'])] : []), block('boss.sure', t[sure])), el('div', 'end', sign, el('b', '', t['app.name']), el('span', '', t['boss.foot'])))
      daily()
    }
    names.onchange = () => { state.names = names.checked; build() }; often.oninput = () => { state.often = often.value; daily() }
    const back = Object.assign(el('a', '', t['boss.back']), { href: '#', id: 'back', onclick(e) { e.preventDefault(); ctx.act.back() } }), other = Object.assign(el('a', 'to-other', t['nav.other']), { href: '#', lang: ctx.lang === 'ar' ? 'en' : 'ar', onclick(e) { e.preventDefault(); ctx.act.language() } })
    const print = button('button little', t['boss.print'], () => window.print()); print.id = 'print'
    build(); return [el('div', 'tools', back, other, ...(pair ? [el('label', '', t['boss.often'], often), hint] : []), print, el('p', 'names-line', el('label', '', names, t['boss.names.switch']), ' ', says)), article]
  }
  root.Manager = { page }
})(window)
