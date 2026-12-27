/* "It is not your file": one look at the window, three tests of one minute, the places that fit to "When do you wait?", and a question for the IT team to copy.
   What the person has chosen stands in `chosen` and belongs to the page, so another language loses nothing: { bar, empty, copy, addins, when, every }.
     Outside.steps(ctx, line)      ctx: see answer.js. line: the first line of the question (say.ask), an answer of the engine like every other */
(function (root) {
  'use strict'
  const { el } = root
  const WHEN = { all: ['bar', 'graphics', 'update', 'repair'], open: ['place', 'bar', 'repair', 'update'], double: ['double', 'repair'], type: ['other', 'bar', 'autosave', 'update'], scroll: ['graphics', 'view', 'bar', 'update'], stops: ['autosave', 'place', 'bar', 'other'] }
  const PLACES = ['bar', 'other', 'place', 'autosave', 'graphics', 'view', 'update', 'double', 'repair'], NOT_ON_A_MAC = ['graphics', 'double', 'repair'], TESTS = ['bar', 'empty', 'copy', 'addins']
  const fresh = () => ({ bar: '', empty: '', copy: '', addins: '', when: 'all', every: false })

  function steps(ctx, line) {
    const { t, mac, state } = ctx, chosen = state.chosen, on = (key, there) => t[mac && there ? key + '.mac' : key]
    const clear = Object.assign(el('button', 'plain', t['test.clear']), { type: 'button' }), items = {}
    const group = (name, answers) => {
      const box = el('div', 'seen'); box.setAttribute('role', 'radiogroup'); box.setAttribute('aria-label', t['test.' + name])
      for (const a of answers) {
        const input = Object.assign(el('input'), { type: 'radio', name: 'test-' + name, value: a, checked: chosen[name] === a, autocomplete: 'off', onchange() { chosen[name] = a; update() } })
        box.append(el('label', '', input, el('b', '', t['test.' + a]), el('span', '', on(`test.${name}.${a}`, name === 'addins' && a === 'fast'))))
      }
      return box
    }
    const look = el('div', 'look-first', el('h3', '', t['test.bar']), el('p', '', t['test.bar.do']), group('bar', ['yes', 'no']))
    const tests = el('ol', 'tests', ...['empty', 'copy', 'addins'].map(k => { const li = items[k] = el('li', '', el('div', '', el('h3', '', t['test.' + k]), el('p', '', on(`test.${k}.do`, k === 'addins'))), group(k, ['fast', 'slow'])); li.dataset.test = k; return li }))
    const again = el('p', 'row', clear); again.id = 'clear'
    const update = () => { items.copy.classList.toggle('skip', chosen.empty === 'slow'); again.hidden = !TESTS.some(k => chosen[k]) } // Excel is slow without any file: then the place of the file cannot be the reason
    clear.onclick = () => { for (const k of TESTS) chosen[k] = ''; for (const r of [...look.querySelectorAll('input'), ...tests.querySelectorAll('input')]) r.checked = false; update(); look.querySelector('input').focus() }
    update()

    const names = PLACES.filter(k => !mac || !NOT_ON_A_MAC.includes(k)), places = el('div', 'places'), rest = Object.assign(el('button', 'plain', t['out.more']), { type: 'button', id: 'more-places' })
    const show = () => {
      const order = WHEN[chosen.when].filter(k => names.includes(k)), some = order.length ? order : ['other', 'update'], all = [...some, ...names.filter(k => !some.includes(k))]
      places.replaceChildren(...(chosen.every ? all : some).map(k => { const d = el('div', '', el('h3', '', t['out.' + k]), el('p', '', on(`out.${k}.do`, k === 'update'))); d.dataset.place = k; return d })); rest.hidden = chosen.every
    }
    rest.onclick = () => { chosen.every = true; show() }; show()
    const when = el('span', 'choice', ...Object.keys(WHEN).filter(k => !mac || k !== 'double').map(k => el('label', '', Object.assign(el('input'), { type: 'radio', name: 'when', value: k, checked: chosen.when === k, autocomplete: 'off', onchange() { chosen.when = k; chosen.every = false; show() } }), t['out.when.' + k])))

    const ask = Object.assign(el('button', 'button little', t['out.ask.copy']), { type: 'button', id: 'ask' })
    ask.onclick = async () => { if (await ctx.copy(question(ctx, line))) ctx.flash(ask, 'share.copied'); else ctx.failed() }
    return [
      el('section', 'part', el('div', 'wide', el('h2', '', t['test.head']), el('p', '', t['test.sub']), look, tests, again)),
      el('section', 'part', el('div', 'wide', el('h2', '', t['place.head']), el('fieldset', 'separator many', el('legend', '', t['out.when']), when), places, el('p', '', rest), el('p', 'again', t['out.ask']), el('p', 'row', ask))),
    ]
  }
  /* What is copied. The file goes through Picture.outside, and the first line may hold only numbers and our own words */
  function question(ctx, line) {
    const { t, words, answer, own, state: { chosen } } = ctx, d = Picture.outside(answer.data, t), { say } = words, tried = TESTS.filter(k => chosen[k]).map(k => `${t['test.' + k]}: ${t['test.' + chosen[k]]}`)
    return [words.outside(line, d, own), say.fill('ask.facts', { size: say.mega(d.file.bytes), sheets: say.plural('count.sheets', d.sheets.length), formulas: d.formulas ? say.plural('say.formulas', d.formulas) : t['say.formulas.none'] }),
      chosen.when !== 'all' && say.fill('ask.when', { when: t['out.when.' + chosen.when] }), tried.length && say.fill('ask.tried', { list: tried.join('. ') }), t['ask.version'], t['ask.end']].filter(Boolean).join('\n')
  }
  root.Outside = { steps, question, fresh }
})(window)
