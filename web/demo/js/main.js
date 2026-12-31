// Starts the page: the words and the bars, then the mushaf and the walkthrough, then each
// section below them when the reader comes near.
(function () {
  'use strict';
  const { state, set, on, t, el, apply, pagesOf } = window.SITE;
  const $ = id => document.getElementById(id);
  apply();
  // the sections of the page before this one, so that an old address still arrives
  const OLD = { '#hero': '#intro', '#tajweed': '#step-tj', '#listen': '#step-recite', '#hifz': '#step-hide', '#read': '#step-zoom', '#dress': '#step-orn' };
  if (OLD[location.hash]) history.replaceState(null, '', location.pathname + location.search + OLD[location.hash]);

  // the install line of the reader's platform, at hand once the reader is past the opening
  const { PLATFORMS, copyButton } = window.CODE;
  for (const p of PLATFORMS) { const o = el('option', '', p.name); o.value = p.id; $('pick').append(o); }
  const install = () => {
    const p = PLATFORMS.find(x => x.id === state.platform), box = $('install');
    $('pick').value = p.id; box.textContent = '';
    const c = el('code', '', p.install); c.tabIndex = 0;
    box.append(c, copyButton(() => p.install));
  };
  $('pick').onchange = () => set('platform', $('pick').value);
  install(); on('platform', install); on('lang', install);
  const dock = $('dock'), fold = $('dockFold');
  const openDock = v => { dock.classList.toggle('open', v); fold.setAttribute('aria-expanded', String(v)); };
  fold.onclick = () => openDock(!dock.classList.contains('open'));
  dock.addEventListener('keydown', e => { if (e.key === 'Escape') { openDock(false); fold.focus(); } });
  // an open panel on a phone closes when the focus or a tap goes elsewhere, so it covers nothing
  for (const k of ['pointerdown', 'focusin']) document.addEventListener(k, e => { if (!dock.contains(e.target) && e.target !== $('goInstall')) openDock(false); });
  $('goInstall').onclick = e => { e.preventDefault(); document.body.classList.add('asked'); openDock(true); $('pick').focus(); };

  // the sections' links follow the section on the screen
  const links = [...$('rail').children];
  for (const a of links) {
    const section = $(a.getAttribute('href').slice(1));
    new IntersectionObserver(es => {
      if (!es[0].isIntersecting) return;
      for (const x of links) if (x === a) x.setAttribute('aria-current', 'true'); else x.removeAttribute('aria-current');
    }, { rootMargin: '-45% 0px -54% 0px' }).observe(section);
  }

  // a row of links wider than the screen fades at the end that has more, so it is seen to scroll
  const rail = $('rail');
  const more = () => {
    const at = Math.abs(rail.scrollLeft), far = rail.scrollWidth - rail.clientWidth;
    rail.classList.toggle('more-end', far - at > 2); rail.classList.toggle('more-start', at > 2);
  };
  rail.addEventListener('scroll', more, { passive: true });
  const sized = new ResizeObserver(more);
  for (const e of [rail, ...links]) sized.observe(e);

  // On a phone the page stays at the top of the screen. The reader's own section has it as its
  // first part, so it comes after the comparison with nothing blank above the heading. It moves
  // while the comparison covers the screen, and leaves its height where it stood.
  const stage = $('stagecol'), place = document.createElement('div'), phone = matchMedia('(max-width:699px)');
  const house = () => {
    const inside = !document.documentElement.classList.contains('app') && phone.matches && $('prints').getBoundingClientRect().top <= 0, is = stage.parentNode === $('yours');
    if (inside === is) return;
    if (inside) { place.style.height = `${stage.offsetHeight}px`; stage.replaceWith(place); $('yours').prepend(stage); }
    else place.replaceWith(stage);
    $('yours').classList.toggle('holds', inside);
  };
  addEventListener('scroll', house, { passive: true });
  addEventListener('resize', house);
  house();

  // the sections below wait for the view, so that the first page comes first
  const started = window.STARTED = {};
  function below() {
    window.MOTION.enter(document.querySelectorAll('main > section:not(.opening, .walk, .yours) .head, main > section .tblwrap, #dlList, #dlData'));
    for (const [id, start] of Object.entries(window.SCENES)) {
      new IntersectionObserver((es, o) => {
        if (!es[0].isIntersecting || started[id]) return;
        o.disconnect(); started[id] = start();
      }, { rootMargin: '200px' }).observe($(id));
    }
  }

  // the page writes itself only when the reader asks, after the whole spread has stood
  const write = () => window.MOTION.write(window.MUSHAF.book.leaves).then(() => window.TOOLS.words());
  function run() {
    window.TOOLS.start();
    let waiting = true;
    const go = () => {
      if (!waiting) return;
      waiting = false;
      // the pages are both there before the first word goes
      const ready = () => window.MUSHAF.book.leaves.every(l => l.el.hidden || l.el.dataset.ready || l.still);
      const then = () => {
        if (!ready()) return setTimeout(then, 50);
        window.WALK.start();
        if (!window.MOTION.still) { $('rewrite').hidden = false; $('rewrite').onclick = write; }
        (window.requestIdleCallback || setTimeout)(below);
      };
      then();
    };
    // a page standing as the drawing of its text is there too: nothing moves when its frame comes
    window.MUSHAF.book.readyFns.push(go);
    window.MUSHAF.book.stoodFns.push(go);
    setTimeout(go, 8000);
  }
  // a mushaf that this build lacks cannot be chosen, and one line says so
  Promise.all(['1405', '1441'].map(pagesOf)).then(held => ['1405', '1441'].forEach((m, i) => {
    if (held[i].length) return;
    if (state.mushaf === m) set('mushaf', m === '1405' ? '1441' : '1405');
    document.querySelector(`[data-mushaf="${m}"]`).disabled = true;
    const line = () => { $('say').textContent = t('noMushaf', m); }; line(); on('lang', line);
  })).then(run);
  // The mushaf, above the page: a pair of radio buttons. Any arrow takes the other one, and the
  // other one's pages are read as soon as the pointer or the focus reaches it.
  const pair = $('mswitch'), other = () => pair.querySelector('[data-mushaf][aria-checked=false]:not(:disabled)');
  pair.addEventListener('click', e => { const b = e.target.closest('[data-mushaf]'); if (b) set('mushaf', b.dataset.mushaf); });
  pair.addEventListener('keydown', e => {
    if (!/^Arrow/.test(e.key)) return;
    e.preventDefault();
    const b = other(); if (b) { set('mushaf', b.dataset.mushaf); b.focus(); }
  });
  for (const type of ['pointerover', 'pointerdown', 'focusin']) pair.addEventListener(type, () => { const b = other(); if (b) window.MUSHAF?.warm(b.dataset.mushaf); });
})();
