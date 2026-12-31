// The site on a phone: one screen that holds the page and a short sheet under it. The walk is a
// row of such screens, changed by a button or a swipe; scrolling down goes on to the rest of the
// site. The page and the sheet never cover each other.
(function () {
  'use strict';
  if (!document.documentElement.classList.contains('app')) return;
  const { state, set, on, t, el, words } = window.SITE;
  const $ = id => document.getElementById(id);
  words({ menu: ['القائمة', 'Menu'], stepOf: ['{} من {}', '{} of {}'], touchHint: ['اسحب لتقليب الصفحة، واضغط على كلمة لتحديدها.', 'Swipe to turn the page. Tap a word to mark it.'] });

  words({
    do_pen: ['قرّب بإصبعين على الصفحة، أو حرّك المؤشر.', 'Pinch the page, or move the slider.'],
    say_tj: ['تُلوّن الحروف بألوان مصحف تجويد مطبوع، والألوان الفاتحة منها أغمق على الشاشة الصغيرة.', 'Letters take the colours of a printed tajweed mushaf; its pale colours are deeper on a small screen.'],
    divisionLine: ['الجزء {}، {}', 'Juz {}, {}'], hizbStart: ['أول الحزب {}', 'start of hizb {}'], hizbQuarter: ['ربع الحزب {}', 'a quarter of hizb {}'], hizbHalf: ['نصف الحزب {}', 'half of hizb {}'], hizbThree: ['ثلاثة أرباع الحزب {}', 'three quarters of hizb {}'],
  });

  // The side signs are off on a phone: where a page has one, what it says stands in the sheet.
  function divisions(places) {
    const lines = places.map(() => el('p', 'division'));
    places.forEach((p, i) => (p.querySelector("h2") ? p.querySelector("h2").after(lines[i]) : p.append(lines[i])));
    const draw = () => {
      const leaf = window.MUSHAF.book.leaves[0];
      const signs = (leaf.page && leaf.page.rosettes()) || [];
      const text = signs.map(r => t('divisionLine', r.juz, t(['hizbStart', 'hizbQuarter', 'hizbHalf', 'hizbThree'][(r.rubuAlHizbInHizb - 1) & 3], r.hizb))).join(' · ');
      for (const line of lines) line.textContent = text;
    };
    window.MUSHAF.book.readyFns.push(draw); window.MUSHAF.on(draw); on('lang', draw); draw();
  }

  function installBox() {
    const { PLATFORMS, copyButton } = window.CODE, box = el('div', 'platbox'), tabs = el('div', 'tabs'), line = el('div', 'install');
    tabs.setAttribute('role', 'tablist'); tabs.setAttribute('aria-label', t('platform'));
    for (const p of PLATFORMS) {
      const b = el('button', '', p.name); b.type = 'button'; b.setAttribute('role', 'tab'); b.dataset.p = p.id;
      b.onclick = () => set('platform', p.id); tabs.append(b);
    }
    const draw = () => {
      const p = PLATFORMS.find(x => x.id === state.platform);
      for (const b of tabs.children) b.setAttribute('aria-selected', String(b.dataset.p === p.id));
      const code = el('code', '', p.install); code.tabIndex = 0;
      line.replaceChildren(code, copyButton(() => p.install));
    };
    draw(); on('platform', draw); on('lang', draw); box.append(tabs, line); return box;
  }

  function menu() {
    const d = el('dialog', 'menu'), nav = el('nav'), close = el('button', 'btn'); close.type = 'button'; close.onclick = () => d.close();
    const links = () => {
      close.textContent = t('close'); d.setAttribute('aria-label', t('menu'));
      nav.replaceChildren(...[...$('rail').children].map(a => { const c = el('a', 'btn', a.textContent); c.href = a.getAttribute('href'); c.onclick = () => d.close(); return c; }));
    };
    const h = el('h2', '', ''), head = () => { h.textContent = t('install'); };
    links(); head(); on('lang', () => { links(); head(); });
    d.append(close, nav, h, installBox()); document.body.append(d);
    d.addEventListener('click', e => { if (e.target === d) d.close(); });
    const open = el('button', 'plain burger', '☰'); open.type = 'button'; open.onclick = () => d.showModal();
    const name = () => open.setAttribute('aria-label', t('menu')); name(); on('lang', name);
    document.querySelector('.top').append(open);
    return d;
  }

  // the panel of a tool is a sheet: it follows the finger by its heading, and goes when let go low
  function draggable(panel) {
    let from = null;
    panel.addEventListener('pointerdown', e => { if (e.target.closest('.phead') && !e.target.closest('button')) { from = e.clientY; panel.setPointerCapture(e.pointerId); } });
    panel.addEventListener('pointermove', e => { if (from !== null) panel.style.transform = `translateY(${Math.max(0, e.clientY - from)}px)`; });
    const up = e => {
      if (from === null) return;
      const by = e.clientY - from; from = null;
      panel.style.transition = 'transform .2s'; panel.style.transform = by > 80 ? 'translateY(100%)' : '';
      setTimeout(() => { panel.style.transition = panel.style.transform = ''; if (by > 80) window.TOOLS.open(null); }, 200);
    };
    panel.addEventListener('pointerup', up); panel.addEventListener('pointercancel', up);
  }

  // The picture of the first page goes once the engine has drawn the same under it, with its
  // ornaments; then what the reader did meanwhile is done.
  function takeOver(go) {
    const M = window.MUSHAF, leaf = M.book.leaves[0], still = leaf.el.querySelector('.first');
    const drop = () => { still?.remove(); window.LIVE_AT = window.LIVE_AT || performance.now(); };
    let turned = false;
    M.on(() => { turned = true; drop(); });
    (function wait() {
      if (turned) return;
      if (!leaf.boxes || !leaf.el.dataset.ready) return void setTimeout(wait, 50);
      requestAnimationFrame(() => requestAnimationFrame(async () => {
        drop();
        const did = window.EARLY, r = leaf.el.getBoundingClientRect(); window.EARLY = null;
        if (did && Math.hypot(did.dx, did.dy) < 10) leaf.tap(did.x - r.left, did.y - r.top);
        else if (did) { const by = (await window.SITE.engine()).swipePages(did.dx, did.dy, 0, 0); if (by) M.book.turnBy(by); }
        if (window.EARLY_START) go(0);
      }));
    })();
  }
  // A tool's sheet comes over the page by its own movement; the page takes its new size once,
  // when the sheet is there, and takes it back before the sheet goes.
  function sheetMoves(app, panel) {
    let coming = null;
    new MutationObserver(() => {
      coming?.cancel(); coming = null;
      if (panel.hidden) return app.classList.remove('tooled');
      const ms = window.MOTION.ms('base');
      coming = panel.animate([{ transform: 'translateY(100%)' }, { transform: 'none' }], { duration: ms, easing: 'cubic-bezier(.2,.7,.2,1)' });
      coming.finished.then(() => app.classList.add('tooled'), () => {});
    }).observe(panel, { attributes: true, attributeFilter: ['hidden'] });
  }

  function start(walk) {
    const N = walk.KEYS.length, YOURS = N, steps = [...document.querySelectorAll('.step')];
    // the screen is already laid out (index.html)
    const app = $('app'), sheet = app.querySelector('.asheet'), nav = app.querySelector('.anav');
    const [line, back, count, on_] = nav.children;
    const opening = $('intro'), yours = $('yours');
    menu();
    sheet.append($('walk'), yours);
    $('platforms').querySelector('.head').after(installBox());
    draggable($('panel'));
    sheetMoves(app, $('panel'));
    let at = -1;
    function show(i) {
      const from = at; at = i;
      app.dataset.at = i < 0 ? 'opening' : i === YOURS ? 'yours' : walk.KEYS[i];
      steps.forEach((s, k) => s.classList.toggle('on', k === i));
      opening.classList.toggle('on', i < 0); yours.classList.toggle('on', i === YOURS);
      // the choice of print stands where it matters
      const m = $('mswitch');
      if (i < 0) opening.append(m); else if (i === YOURS) yours.querySelector('.say').after(m);
      m.hidden = i >= 0 && i < YOURS;
      line.style.transform = `scaleX(${(i + 1) / (N + 1)})`;
      label();
      sheet.scrollTop = 0;
      const now = i < 0 ? opening : i === YOURS ? yours : steps[i];
      if (from !== i && !window.MOTION.still) now.animate([{ opacity: 0, transform: `translateX(${(i > from ? -1 : 1) * (document.dir === 'rtl' ? 1 : -1) * 16}px)` }, { opacity: 1, transform: 'none' }], { duration: window.MOTION.ms('base'), easing: 'cubic-bezier(.2,.7,.2,1)' });
    }
    function label() {
      back.textContent = t('back'); back.hidden = at < 0;
      on_.textContent = at < 0 ? t('tourStart') : t('nextStep'); on_.hidden = at === YOURS;
      count.textContent = at < 0 || at === YOURS ? '' : t('stepOf', at + 1, N);
    }
    const go = i => { if (i >= -1 && i <= YOURS && i !== at) { if (scrollY > 4) scrollTo({ top: 0, behavior: window.MOTION.still ? 'instant' : 'smooth' }); walk.arrive(i); show(i); } };
    back.onclick = () => go(at - 1); on_.onclick = () => go(at + 1);
    // a swipe across the sheet changes the step: in Arabic the next one comes from the left
    let touch = null;
    sheet.addEventListener('touchstart', e => { touch = e.touches.length === 1 && !e.target.closest('.picks,input,select,pre,.toolbar,.how,#panel,.move') ? [e.touches[0].clientX, e.touches[0].clientY] : null; }, { passive: true });
    sheet.addEventListener('touchend', e => {
      if (!touch) return;
      const dx = e.changedTouches[0].clientX - touch[0], dy = e.changedTouches[0].clientY - touch[1]; touch = null;
      if (Math.abs(dx) > 60 && Math.abs(dx) > 2 * Math.abs(dy)) go(at + (dx > 0 === (document.dir === 'rtl') ? 1 : -1));
    }, { passive: true });
    on('lang', label);
    show(-1);
    divisions([opening, yours]);
    takeOver(go);
    document.documentElement.classList.add('ready');
    return { go };
  }
  window.PHONE = { start };
})();
