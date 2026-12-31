// One page in both prints, one over the other. Only the pages whose lines hold the same words
// in both are offered (site.json, from twin.mjs). The divider starts at the edge, so a whole
// page is read first.
(function () {
  'use strict';
  const { on, t, el, info, loadPage, theme } = window.SITE;
  const $ = id => document.getElementById(id);
  window.SCENES.prints = () => {
    const opts = { zoom: false, tap: false, letters: false };
    const range = $('twinRange'), pick = $('twinPage');
    let lower = null;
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
      // the print of 1405 is drawn here, line by line, facing the lines of the other
      const host = $('twinUpper'), canvas = host.appendChild(document.createElement('canvas'));
      host.classList.add('mpage');
      let upper = null, turn = 0;
      const face = () => {
        const W = host.clientWidth, H = host.clientHeight;
        if (!upper || !lower.page || lower.n !== upper.n || !W) return;
        const dpr = Math.min(Math.max(2, devicePixelRatio || 1), 3);
        canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr);
        window.ALIGN.draw(canvas.getContext('2d'), upper.page, window.ALIGN.facing(upper.page, lower.page, lower.view), theme().ink, dpr);
        host.dataset.ready = '1'; host.dataset.page = upper.n;
      };
      const load = async n => {
        const mine = ++turn;
        delete host.dataset.ready;
        const [p] = await Promise.all([loadPage('1405', n), lower.ready.then(() => lower.load(n))]);
        if (mine !== turn) { p.free(); return; }
        upper?.page.free();
        upper = { page: p, n };
        face();
      };
      lower.onFit = face;
      on('theme', face);
      pick.onchange = () => load(+pick.value).catch(failed);
      const failed = e => { console.error(e); $('twinNote').hidden = false; $('twinNote').textContent = t('failed', pick.value); };
      load(+pick.value).catch(failed);
    });
    return {};
  };
})();
