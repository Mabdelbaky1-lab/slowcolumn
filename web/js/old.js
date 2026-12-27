/* Runs first and in every browser, also in one that cannot read the other scripts: nothing newer than 2015 may stand here.
   Something that the page needs is missing, or the page did not start: then it says so and does not look as if it worked. */
(function () {
  'use strict'
  function say() {
    var ar = document.documentElement.lang === 'ar', t = JSON.parse(document.getElementById('texts').textContent)[ar ? 'ar' : 'en'], main = document.querySelector('main'), box = document.createElement('section'), h = document.createElement('h1'), p = document.createElement('p')
    box.className = 'no wide'; h.textContent = t['no.browser.head']; p.textContent = t['no.browser.text']; box.appendChild(h); box.appendChild(p); main.innerHTML = ''; main.appendChild(box)
  }
  var css = window.CSS && CSS.supports && CSS.supports('selector(:has(a))')
  window.tooOld = !(css && window.WebAssembly && window.Worker && window.Intl && Intl.PluralRules && Intl.ListFormat && window.HTMLDialogElement && window.ResizeObserver && Element.prototype.replaceChildren && Array.prototype.at)
  if (window.tooOld) say(); else window.addEventListener('load', function () { if (!window.started) say() })
})()
