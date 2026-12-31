// 4. One page in both prints, one over the other. The slider uncovers the upper drawing; each
// drawing is the engine's own, at the same place and size.
(function () {
  'use strict';
  const { on, t, pagesOf } = window.SITE;
  const $ = id => document.getElementById(id);
  window.SCENES.prints = () => {
    const opts = { page: 3, zoom: false, tap: false, letters: false };
    const lower = new window.PAGE.PageView($('twinLower'), { ...opts, mushaf: '1441' });
    const upper = new window.PAGE.PageView($('twinUpper'), { ...opts, mushaf: '1405' });
    const range = $('twinRange');
    // the print of 1405 is left of the line and the print of 1441 right of it
    const cut = () => {
      const v = range.value / 10;
      $('twinUpper').style.clipPath = `inset(0 ${100 - v}% 0 0)`;
      $('twinEdge').style.left = v + '%';
      range.setAttribute('aria-valuetext', `${t('m1405')} ${Math.round(v)}%`);
    };
    range.oninput = cut; cut(); on('lang', cut);
    // a drag on the pages moves the line too
    const over = $('over'); let drag = false;
    const to = e => { const r = over.getBoundingClientRect(); range.value = Math.round((e.clientX - r.left) / r.width * 1000); cut(); };
    over.addEventListener('pointerdown', e => { drag = true; if (e.pointerType === 'mouse') to(e); });
    over.addEventListener('pointermove', e => { if (drag) to(e); });
    for (const k of ['pointerup', 'pointercancel', 'pointerleave']) over.addEventListener(k, () => { drag = false; });
    const note = async () => {
      const n = lower.n, have = await pagesOf('1405');
      $('twinNote').hidden = have.includes(n); $('twinNote').textContent = t('oneOnly', 1405);
      $('twinUpper').hidden = !have.includes(n);
    };
    const pages = window.PAGE.pager($('twinPager'), lower, async () => { await upper.load(lower.n); note(); });
    lower.ready.then(note); on('lang', note);
    window.CODE.panel($('twinCode'), { main: 'load', more: [['draw', 'drawCode']] });
    return { lower, upper, pages };
  };
})();
