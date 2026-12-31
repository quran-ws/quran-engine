// One page in both prints, one over the other. Only the pages whose lines hold the same words
// in both are offered (site.json, from twin.mjs). The divider starts at the edge, so a whole
// page is read first.
(function () {
  'use strict';
  const { on, t, el, info } = window.SITE;
  const $ = id => document.getElementById(id);
  window.SCENES.prints = () => {
    const opts = { zoom: false, tap: false, letters: false };
    const range = $('twinRange'), pick = $('twinPage');
    let lower = null, upper = null;
    // the print of 1405 is left of the line and the print of 1441 right of it
    const cut = () => {
      const v = range.value / 10;
      $('twinUpper').style.clipPath = `inset(0 ${100 - v}% 0 0)`;
      $('twinEdge').style.left = v + '%';
      range.setAttribute('aria-valuetext', `${t('m1405')} ${Math.round(v)}%`);
    };
    range.oninput = cut; cut(); on('lang', cut);
    const over = $('over'); let drag = false;
    const to = e => { const r = over.getBoundingClientRect(); range.value = Math.round((e.clientX - r.left) / r.width * 1000); cut(); };
    over.addEventListener('pointerdown', e => { drag = true; if (e.pointerType === 'mouse') to(e); });
    over.addEventListener('pointermove', e => { if (drag) to(e); });
    for (const k of ['pointerup', 'pointercancel', 'pointerleave']) over.addEventListener(k, () => { drag = false; });
    info().then(async ({ twin }) => {
      if (!twin || !twin.length) { $('twinNote').hidden = false; $('twinNote').textContent = t('noTwin'); return; }
      const fill = () => {
        const now = pick.value;
        pick.textContent = '';
        for (const n of twin) { const o = el('option', '', t('pageNo', n)); o.value = n; pick.append(o); }
        pick.value = now || String(twin.find(n => n > 2) || twin[0]);
        $('twinCount').textContent = t('twinCount', twin.length);
      };
      fill(); on('lang', fill);
      lower = new window.PAGE.PageView($('twinLower'), { ...opts, page: +pick.value, mushaf: '1441' });
      upper = new window.PAGE.PageView($('twinUpper'), { ...opts, page: +pick.value, mushaf: '1405' });
      pick.onchange = () => { lower.load(+pick.value); upper.load(+pick.value); };
    });
    return {};
  };
})();
