/* Sentences. The report names a key of texts.csv and a value for each hole ("say" in report.schema.json); this file makes text and elements of it, in the language of the page.
   It decides nothing. Whatever comes out of a file becomes a text node inside its own <bdi>, never HTML.
     Words(texts, { code }).nodes(line, view, own, here)   own: { scale, seconds, about } as long as the person has typed a time that fits, else null. here: the sheet of the advice in which the line stands
     Words(texts).outside(line, view, own)                 the same as plain text for what leaves the page: only numbers and our own words, everything else is refused
     Own.typed(text, say.own)                              the rule of crates/say (`own`), for the field on the page */
(function (root) {
  'use strict'
  const el = (tag, cls, ...inside) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...inside); return e }
  const SURE = { sure: 'high', fairly_sure: 'mid', not_sure: 'low' }

  /* Digits of an Arabic or Persian keyboard are numbers too. null: nothing stands there. NaN: something else than a number */
  function number(text) {
    const s = text.trim().replace(/[٠-٩]/g, d => d.charCodeAt(0) - 0x660).replace(/[۰-۹]/g, d => d.charCodeAt(0) - 0x6F0).replace(/^(\d{1,2})[,،٬](\d{3})$/, '$1$2').replace(/[,،٫]/g, '.') // 1,200 seconds are twenty minutes, not one second
    return !s ? null : /^\d+(\.\d+)?$/.test(s) ? +s : NaN
  }
  function typed(text, own) {
    const seconds = number(text), no = state => ({ state, scale: 1, seconds: seconds || 0 })
    if (seconds === null) return no('nothing')
    if (!(seconds >= 1 && seconds <= 86400)) return no('bad')
    if (own.most !== null && seconds > own.most || !(own.about > 0)) return no('toolong')
    return { state: 'fits', scale: seconds / own.about, seconds, about: own.about }
  }

  /* "1!C:G" of the report */
  function place(id) { const [, sheet, from, to] = /^(\d+)!([A-Z]+)(?::([A-Z]+))?$/.exec(id); return { sheet: +sheet, from, to: to ?? from } }
  const quoted = name => /[^\p{L}\p{N}_]/u.test(name) ? `'${name.replaceAll("'", "''")}'` : name

  function Words(t, { code = s => { const c = el('code', 'f'); c.dir = 'ltr'; Picture.write(c, s); return c } } = {}) {
    const lang = Picture.speak(t).lang, quotes = lang === 'ar' ? ['«', '»'] : ['“', '”'], list = new Intl.ListFormat(lang)
    const sheetName = (view, n) => view.sheets[n - 1]?.name ?? String(n)
    const named = name => el('bdi', '', quotes[0] + name + quotes[1])
    const token = s => { const b = el('b', 'token', s); b.dir = 'ltr'; return b }
    const joined = nodes => list.formatToParts(nodes.map((_, i) => String(i))).map(p => p.type === 'element' ? nodes[+p.value] : p.value)
    const speak = (view, own) => Picture.speak(t, own ? null : view.spread)
    const exact = n => !Number.isInteger(n) ? t['plain.s.many'].replace('{n} ', '{n}\u00A0').replace('{n}', n) : n < 120 || n % 60 ? me.say.plural('plain.s', n) : me.say.plural('plain.m', n / 60)

    /* One time of the report. Without an upper end nobody knows how long it can be */
    function time(v, view, own, hole) {
      const say = speak(view, own), s = (v.about ?? v.least) * (own?.scale ?? 1)
      if (hole === 'most') return say.plain((v.most ?? s) * (own?.scale ?? 1))
      return v.most === null ? Picture.round(s) < 1 ? t['time.more.little'] : say.fill('time.least', { time: say.lower(s) }) : view.spread && !own && Picture.round(v.most) > 0 ? say.span(v.least, v.most) : say.time(s) // an estimate has two ends
    }
    /* From a million on in words, but only for what is counted: "1.8 billion cells" */
    function count(key, n) {
      if (n < 1e6) return me.say.plural(key, n)
      const b = +(n / 1e9).toFixed(1), big = n < 1e9 ? me.say.plural('num.million', Math.round(n / 1e6)) : Number.isInteger(b) ? me.say.plural('num.billion', b) : me.say.fill('num.billion.many', { n: String(b) })
      return (t[key + '.many'] ?? t[key + '.other']).replace('{n} ', '{n}\u00A0').replace('{n}', big)
    }

    /* A second or more on the computer of the measurement: then "on a slow computer" would be too little. words.rs says the same */
    const measured = (view, own, which) => !own && view.state !== 'estimate' && (view.seconds?.[which]?.about ?? 0) >= 1
    /* What a hole becomes on the page: strings and elements */
    function hole(name, line, view, own, here) {
      const v = line.with?.[name]
      if (name === 'wait' && (!v || 'wait' in v)) return [own && view.felt.full === 'perhaps' ? me.say.fill('ans.wait.mine', { mine: exact(own.seconds) }) : t[view.felt.full === 'yes' ? 'ans.wait' : measured(view, own, 'full') ? 'ans.wait.likely' : 'ans.wait.maybe']]
      if (name === 'each' && (!v || 'each' in v)) return [t[view.felt.edit === 'yes' || own && (view.seconds?.edit.about ?? 0) * own.scale >= 1 ? 'ans.each' : measured(view, own, 'edit') ? 'ans.each.likely' : 'ans.each.maybe']] // measured, and at least a second of it comes back: words.rs says the same
      if (!v) throw new Error(`${line.key}: no value for ${name}`)
      if ('columns' in v) {
        const all = v.columns.map(place)
        if (name.startsWith('list') || all.some(p => p.sheet !== all[0]?.sheet)) return joined(all.map(p => el('bdi', '', me.say.where(sheetName(view, p.sheet), p.from, p.to))))
        const letters = line.key.startsWith('ans.') && !line.key.startsWith('ans.change') ? token : code
        return joined(all.map(p => letters(p.from === p.to ? p.from : `${p.from}–${p.to}`)))
      }
      if ('cell' in v) return [code(v.sheet === here && !line.key.startsWith('break.') ? v.cell : `${quoted(sheetName(view, v.sheet))}!${v.cell}`)]
      if ('rows' in v) return [code(`${quoted(sheetName(view, v.sheet))}!${v.rows[0]}:${v.rows[1]}`)]
      if ('sheets' in v) return joined(v.sheets.map(n => named(sheetName(view, n))))
      if ('sheet' in v) return [named(sheetName(view, v.sheet))]
      if ('least' in v) return [time(v, view, own, name)]
      if ('formula' in v) return [code(view.by[v.formula]?.text[0] ?? '')]
      if ('fixed' in v) return [code(v.fixed)]
      if ('text' in v) return parts({ key: v.text, with: { ...line.with, [name]: undefined } }, view, own, here)
      return [ours(v)]
    }
    /* Values that hold only numbers and words of ours */
    function ours(v) {
      if ('percent' in v) return me.say.share(Math.round(v.percent), SURE[v.sure])
      if ('count' in v) return count(v.count, v.n)
      if ('n' in v) return me.say.group(v.n)
      if ('bytes' in v) return me.say.mega(v.bytes)
      if ('upto' in v) return me.say.fill('time.upto', { b: me.say.plain(v.upto) }) // made by Compare.words, not by the engine
      if ('texts' in v) return list.format(v.texts.map(k => t[k]))
      throw new Error('a value that nobody knows: ' + Object.keys(v))
    }
    function parts(line, view, own, here) {
      if (!(line.key in t)) throw new Error('no text: ' + line.key)
      const out = Picture.keep(t[line.key]).split(/(\{\w+\})/).filter(Boolean).flatMap(p => /^\{\w+\}$/.test(p) ? hole(p.slice(1, -1), line, view, own, here) : [p])
      // "column B" stays on one line. A space that does not break is not enough in front of a box
      for (let i = out.length - 1; i > 0; i--) if (out[i].className === 'token' && typeof out[i - 1] === 'string' && out[i - 1].endsWith('\u00A0')) { const [, before, word] = /^(.*?)(\S*\u00A0)$/s.exec(out[i - 1]); out.splice(i - 1, 2, before, el('span', 'together', word, out[i])) }
      return out
    }

    const me = {
      say: Picture.speak(t), exact, code, named, sheetName, speak, joined, time, count,
      /* One of our texts, with elements or words in its holes */
      fill: (key, holes = {}) => Picture.keep(t[key]).split(/(\{\w+\})/).filter(Boolean).flatMap(p => holes[p.slice(1, -1)] !== undefined && /^\{\w+\}$/.test(p) ? holes[p.slice(1, -1)] : [p]),
      nodes: (line, view, own = null, here = 0) => parts(own ? { ...line, key: line.key === 'ans.time.maybe' ? 'ans.time.spread' : line.key.replace(/(\.time.*)\.maybe$/, '$1') } : line, view, own, here), // "on an old computer" is only said as long as nobody has measured
      /* For the card and the question: a pointer into the file is refused, so no word of the file can come this way */
      outside(line, view, own = null, begins = /^(card|ask|kind|has|heavy|count|say)\./) {
        if (!begins.test(line.key) || !(line.key in t)) throw new Error('not a sentence of ours: ' + line.key)
        return me.say.fill(line.key, Object.fromEntries([...t[line.key].matchAll(/\{(\w+)\}/g)].map(([, name]) => {
          const v = line.with?.[name]; if (!v) throw new Error(`${line.key}: no value for ${name}`)
          for (const x of Object.values(v)) if (typeof x === 'number' && !Number.isFinite(x)) throw new Error('not a number')
          if ('least' in v) return [name, own && v.about === own.about ? exact(own.seconds) : time(v, view, own, name)]
          if ('text' in v) return [name, me.outside({ key: v.text, with: { ...line.with, [name]: undefined } }, view, own, begins)]
          return [name, ours(v)]
        })))
      },
      /* Each sentence of a headline begins on a line of its own */
      sentences(nodes) {
        const out = [el('span')]
        for (const n of nodes) (typeof n === 'string' ? n.split(/(?<=[.؟?]) (?=\S|$)/) : [n]).forEach((p, i) => { if (i) out.push(' ', el('span')); out.at(-1).append(p) })
        return out
      },
    }
    return me
  }
  Object.assign(root, { Words, Own: { typed, number }, el })
  Words.place = place; Words.quoted = quoted
})(window)
