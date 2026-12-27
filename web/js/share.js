/* The window with the card. Without the switch for names nothing of the file reaches the card (Picture.outside), and the page says what stands on it in both states.
     Share.open(ctx, { lines, before, view })   lines: say.card, or the line of the comparison. before: the older version, then the card shows both */
(function (root) {
  'use strict'
  const { el } = root
  function open(ctx, { lines, before = null, view }) {
    const { t, answer: { data } } = ctx, { button } = Answer, canvas = el('canvas'), head = el('h2'), off = el('span'), names = Object.assign(el('input', 'names'), { type: 'checkbox', autocomplete: 'off' }), dialog = el('dialog'); let said = []
    const draw = async () => {
      const own = names.checked; head.textContent = t[own ? 'share.head.names' : 'share.head']; off.textContent = t[own ? 'share.on.names' : 'share.off']
      said = await Card.draw(canvas, data, t, { names: own, before, address: t['app.address'], view, own: ctx.own, lines })
    }
    const png = () => new Promise(done => canvas.toBlob(done))
    const save = async () => { const a = el('a'); a.href = URL.createObjectURL(await png()); a.download = 'card.png'; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 60000) } // Safari needs the address a little longer
    const saved = button('button main save', t['share.save'], async () => { await save(); ctx.flash(saved, 'share.saved') })
    const copied = button('button copy', t['share.copy'], async () => { try { await navigator.clipboard.write([new ClipboardItem({ 'image/png': png() })]); ctx.flash(copied, 'share.copied') } catch { await save(); ctx.tell(t['share.saved.instead'], true) } })
    const text = button('button text', t['share.text'], async () => { if (await ctx.copy([said.join('. ') + '.', t[ctx.own ? 'card.foot.mine' : data.spread ? 'card.foot.estimate' : 'card.foot'], t['app.address']].join('\n'))) ctx.flash(text, 'share.copied'); else ctx.failed() })
    head.id = 'share-head'; head.tabIndex = -1; head.autofocus = true; off.id = 'share-off'; canvas.width = Card.W; canvas.height = Card.H; dialog.setAttribute('aria-labelledby', 'share-head'); names.onchange = draw
    // When no column stands out, no name would stand on the card: then there is no switch
    const some = [data, before].some(d => d && d.sheets.some(s => s.columns.some(c => c.said[view])))
    dialog.append(head, el('p', 'quiet', t['share.on'] + ' ', off), canvas, ...(some ? [el('label', '', names, t['share.names'])] : []), el('div', 'row', saved, copied, text, button('button close', t['share.close'], () => dialog.close())), el('p', 'small quiet made', t['share.made']))
    dialog.addEventListener('close', () => { ctx.tell(''); document.body.append(ctx.status); dialog.remove() })
    document.body.append(dialog); dialog.showModal(); return draw()
  }
  root.Share = { open }
})(window)
