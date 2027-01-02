// The walkthrough by scrolling. The mushaf stays on the screen and the steps pass beside it.
// Arriving at a step sets the view; going back up takes the step's setting away again; what
// the reader changes in a step is carried on. Scrolling is the browser's own, at its own speed.
(function () {
  'use strict';
  const { state, on, t, el, query } = window.SITE;
  const M = window.MUSHAF, $ = id => document.getElementById(id);
  const still = window.MOTION.still;
  const steps = [...document.querySelectorAll('.step')];
  const KEYS = steps.map(s => s.dataset.step), N = KEYS.length, YOURS = N;
  // what each step sets when the reader comes to it
  const SET = {
    orn: { frame: 'hafs-kfgqpc-1414', header: 'hafs-kfgqpc-1414', marker: 'hafs-kfgqpc-1414' }, col: { paper: '#faf6ed', ink: '#2b241b' }, tj: { tajweed: 'dar-al-maarifa' },
    hide: { hide: 'hide' }, recite: { hide: null }, zoom: { zoom: 1.6 },
  };
  const snap = [];
  // the size chosen in the last step, while the reader's page shows the print's own lines
  let kept = 1;
  let at = -1, pen = null, shown = 0, target = 0, last = 0, raf = 0, waiting = false;
  // on a phone the steps are screens (phone.js), and each starts from the printed page
  const app = document.documentElement.classList.contains('app');
  const phone = () => app;
  let screens = null, penAt = 0, mine = {};
  // the line a step's top must pass to be the step in hand
  const line = () => innerHeight * (phone() ? 0.8 : 0.5);

  function copy() { const v = structuredClone(M.view); delete v.page; return v; }
  // what a step shows on a phone: the print with its own settings only. What the reader chose
  // on the way is kept, and worn by the reader's own page.
  function clean(i) {
    const step = k => ({ ...M.PLAIN, ...(SET[KEYS[k]] || {}) });
    const now = copy();
    if (at >= 0 && at < N) { const was = step(at); for (const k in was) if (JSON.stringify(now[k]) !== JSON.stringify(was[k])) mine[k] = structuredClone(now[k]); }
    if (at === YOURS) mine = Object.fromEntries(Object.entries(now).filter(([k, v]) => k in M.PLAIN && JSON.stringify(v) !== JSON.stringify(M.PLAIN[k])));
    const want = structuredClone(i === YOURS ? { ...M.PLAIN, ...mine, zoom: 1, hide: null } : i < 0 ? M.PLAIN : step(i));
    delete want.sel; delete want.q;
    M.set(want);
  }
  function state_(i) {
    if (app) return clean(i);
    if (i > at) {
      let patch = {};
      for (let k = at + 1; k <= Math.min(i, N - 1); k++) { snap[k] = { ...copy(), ...structuredClone(patch) }; patch = { ...patch, ...SET[KEYS[k]] }; }
      if (Object.keys(patch).length) M.set(structuredClone(patch));
    } else if (i + 1 < N && snap[i + 1]) M.set(structuredClone(snap[i + 1]));
  }

  // ── the controls of a step: the one thing to do there ──
  const UI = () => window.UI;
  const press = (label, pressed, patch) => UI().button(label, pressed, () => M.set(patch));
  // the colours of the chosen tajweed mushaf and their names, fading in when it is chosen
  let shownLegend = '';
  async function legend(box, name) {
    const list = el('ul', 'rules'); box.append(list);
    let s;
    try { s = await M.scheme(state.mushaf, name); }
    catch (e) { console.error(e); list.replaceWith(window.SITE.failLine(t('noScheme'), () => controls(at))); return; }
    const fresh = shownLegend !== name && !still; shownLegend = name;
    s.header.legend.forEach((entry, i) => {
      const label = M.ruling(entry, state.lang).replace(/[٠-٩]/g, d => '٠١٢٣٤٥٦٧٨٩'.indexOf(d));
      const item = el('li'), dot = el('i'); dot.style.background = M.readable(entry.color); item.append(dot, label); list.append(item);
      if (fresh) item.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 220, delay: i * 30, fill: 'backwards' });
    });
  }
  const frames = new Map();
  async function loadFrames() {
    const m = state.mushaf;
    if (frames.has(m)) return frames.get(m);
    const [set, have] = await Promise.all([M.ornaments(m, null, ['page-frames']), M.ornamentFiles()]);
    const list = set.styles().filter(s => s.pageFrame != null).map(s => ({ style: s.style, surahHeader: have.has(s.style + '/surah-headers'), ayahMark: have.has(s.style + '/ayah-markers') }));
    frames.set(m, list);
    return list;
  }
  // to the parts list of Customise, with the page left as it is
  function customise() {
    if (app) { screens.go(YOURS); window.TOOLS.open('custom'); return; }
    arrive(YOURS, false);
    scrollTo({ top: scrollY + $('yours').getBoundingClientRect().top, behavior: 'instant' });
    window.TOOLS.open('custom');
  }
  const ACT = {
    word: () => {},
    // every frame of the set: the print's own first, then by name; the coloured variants of a
    // frame are chosen in Customise
    orn: box => {
      const row = el('div', 'picks frames'), own = M.id(state.mushaf);
      row.setAttribute('role', 'group'); row.setAttribute('aria-label', t('frame'));
      const more = el('button', 'linkish', t('eachPart')); more.type = 'button'; more.onclick = customise;
      box.append(row, more);
      window.SITE.lazy(row, loadFrames, (styles, at) => {
        at.style.display = 'contents';
        const name = window.CUSTOM.name;
        const list = [['own', styles.find(s => s.style === own), t('ownOf')],
          ...styles.filter(s => s.style !== own && !/^hafs-kfgqpc-1405-/.test(s.style)).map(s => [s.style, s, name(s.style)]).sort((a, b) => a[2].localeCompare(b[2], state.lang))];
        for (const [value, s, text] of list) {
          // the frame's own surah heading and ayah mark come with it, where it has them
          const b = press('', M.view.frame === value, { frame: value, header: value === 'own' || s.surahHeader ? value : 'own', marker: value === 'own' || s.ayahMark ? value : 'own' });
          b.className = 'pick'; b.dataset.value = value; b.append(window.THUMB('page_frame', value === 'own' ? own : value), el('span', '', text)); row.append(b);
        }
        // on a phone the row swipes: the chosen frame stays in sight when the row is made again
        requestAnimationFrame(() => {
          const on = row.querySelector('[aria-pressed=true]');
          if (!on || row.scrollWidth <= row.clientWidth) return;
          const r = row.getBoundingClientRect(), b = on.getBoundingClientRect();
          if (b.left < r.left) row.scrollLeft += b.left - r.left - 40; else if (b.right > r.right) row.scrollLeft += b.right - r.right + 40;
        });
      }, () => frames.get(state.mushaf));
    },
    col: box => {
      const row = el('div', 'row');
      for (const k of ['plain', 'sepia', 'night', 'oneInk']) { const v = { paper: null, ink: null, ...window.CUSTOM.LOOKS[k] }; delete v.lines; const b = press(t('look_' + k), M.view.paper === v.paper && M.view.ink === v.ink, v); b.dataset.look = k; row.append(b); }
      box.append(row);
    },
    tj: box => {
      const row = el('div', 'row');
      for (const [s, k] of [[null, 'noTajweed'], ['dar-al-maarifa', 'tj_maarifa'], ['lafz-e-noor', 'tj_noor']]) row.append(press(t(k), M.view.tajweed === s, { tajweed: s, off: [] }));
      box.append(row, el('p', 'fine', t('tjFrom')));
      if (M.view.tajweed) legend(box, M.view.tajweed);
    },
    zoom: box => box.append(window.ZOOM.control('step')),
    hide: box => {
      const row = el('div', 'row');
      row.append(press(t('showAll'), !M.view.hide, { hide: null }), press(t('hideWords'), M.view.hide === 'hide', { hide: 'hide' }));
      if (M.view.hide) row.append(UI().button(t('uncover'), null, () => {
        for (const l of [...M.book.leaves].sort((a, b) => a.n - b.n)) { if (!l.page) continue; const w = l.words().find(x => !l.open.has(x.index)); if (w) { l.open.add(w.index); l.page.unmaskWord(w.index); l.draw(); break; } }
      }));
      box.append(row);
    },
    recite: box => { const d = el('div', 'body'); window.RECITE.panel(d); box.append(d); },
  };
  // the lines of code of the step in hand, and of no other
  function code(i) {
    const box = steps[i].querySelector('.lines'), text = window.TOOLS.stepLines(KEYS[i]);
    box.textContent = '';
    box.append(text ? window.TOOLS.mini(text) : el('p', 'note', t('noStepSnippet')));
  }
  function controls(i) {
    if (i < 0 || i >= N) return;
    const box = steps[i].querySelector('.act'), make = ACT[KEYS[i]];
    // the zoom controls stand as they are: they follow the state themselves
    if (KEYS[i] === 'zoom' && box.firstChild === window.ZOOM.control('step')) return code(i);
    if (KEYS[i] !== 'word') {
      const had = box.contains(document.activeElement) ? [...box.querySelectorAll('button,select')].indexOf(document.activeElement) : -1;
      box.textContent = ''; make?.(box);
      if (had >= 0) box.querySelectorAll('button,select')[had]?.focus({ preventScroll: true });
    }
    code(i);
  }

  // ── from the page to the pen ──
  const tall = () => steps[KEYS.indexOf('pen')];
  // how far through the pen's step the reader has scrolled, 0 to 1
  function progress() { if (app) return penAt; const r = tall().getBoundingClientRect(); return Math.min(1, Math.max(0, (line() - r.top) / Math.max(1, r.height - innerHeight * 0.4))); }
  function scrollTo_(p) { if (app) { penAt = p; follow(); return; } const r = tall().getBoundingClientRect(); scrollTo({ top: scrollY + r.top - line() + p * (r.height - innerHeight * 0.4), behavior: 'instant' }); }
  // slower at each stage and faster between, never standing still on the way
  const along = p => { const x = p * (window.PEN.STAGES - 1); return x - 0.55 * Math.sin(2 * Math.PI * x) / (2 * Math.PI); };
  function frame(ts) {
    // the view follows the scroll a little behind, and stops when it arrives
    const dt = last ? Math.min(64, ts - last) : 16.7; last = ts;
    shown += (target - shown) * (1 - Math.exp(-dt / 120));
    if (Math.abs(target - shown) < 0.0004) shown = target;
    pen.draw(along(shown), shown !== target); pen.range.value = Math.round(shown * 1000);
    raf = shown === target ? 0 : requestAnimationFrame(frame);
    if (!raf) last = 0;
  }
  function follow() { target = progress(); if (pen && !raf && target !== shown) raf = requestAnimationFrame(frame); }
  async function openPen() {
    const host = $('pen'); host.hidden = false; $('book').style.visibility = 'hidden';
    if (!pen) {
      pen = new window.PEN.Pen(host);
      pen.range.oninput = () => scrollTo_(pen.range.value / 1000);
      // two fingers move the same way through, as the scroll does
      const touches = new Map(); let span = 0;
      pen.lens.addEventListener('pointerdown', e => touches.set(e.pointerId, e));
      pen.lens.addEventListener('pointermove', e => {
        if (!touches.has(e.pointerId)) return;
        touches.set(e.pointerId, e);
        if (touches.size !== 2) return;
        const [a, b] = [...touches.values()], d = Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY);
        if (span) scrollTo_(Math.min(1, Math.max(0, progress() + Math.log(d / span) / 4)));
        span = d;
      });
      for (const k of ['pointerup', 'pointercancel']) pen.lens.addEventListener(k, e => { touches.delete(e.pointerId); span = 0; });
    }
    await pen.show();
    target = shown = progress(); pen.draw(along(shown)); pen.range.value = Math.round(shown * 1000);
  }
  function closePen() { $('pen').hidden = true; $('book').style.visibility = ''; }

  // ── which step is in hand ──
  function find() {
    // the walkthrough ends where the comparison of the two prints begins
    if ($('prints').getBoundingClientRect().top <= line()) return YOURS;
    let i = -1;
    steps.forEach((s, k) => { if (s.getBoundingClientRect().top <= line()) i = k; });
    return i;
  }
  // the panel of the chosen word lives in the first step, and in the tools once the reader is
  // there: moved only then, so that no step changes its height while the reader scrolls to it
  function words(yours) {
    const w = document.querySelector('.words'), home = yours ? $('main1') : steps[0].querySelector('.act');
    if (w.parentElement === home) return;
    // moving a part drops the focus inside it: a reader who tabbed there keeps it
    const held = w.contains(document.activeElement) ? document.activeElement : null;
    home.append(w);
    held?.focus({ preventScroll: true });
  }
  function arrive(i, apply = true) {
    const from = at;
    if (i === from) return;
    if (KEYS[from] === 'recite') window.RECITE.stop();
    if (from === YOURS) window.TOOLS.open(null);
    if (apply) {
      state_(i);
      // the walkthrough ends on the printed page: its larger text is put back on return
      if (i === YOURS && M.view.zoom > 1) { kept = M.view.zoom; M.set({ zoom: 1 }); }
      else if (from === YOURS && KEYS[i] === 'zoom' && M.view.zoom === 1 && kept > 1) M.set({ zoom: kept });
    }
    at = i;
    document.body.dataset.at = i < 0 ? 'opening' : i === YOURS ? 'yours' : KEYS[i];
    words(i === YOURS);
    M.share(i === YOURS);
    dots();
    M.book.setFocus(KEYS[i] === 'word');
    window.TOOLS.words();
    if (KEYS[i] === 'pen') openPen(); else if (KEYS[from] === 'pen') closePen();
    controls(i);
  }
  function dots() {
    const box = $('dots'); box.style.visibility = at < 0 ? 'hidden' : '';
    [...box.children].forEach((b, k) => { if (k === at) b.setAttribute('aria-current', 'step'); else b.removeAttribute('aria-current'); });
  }
  // the same way as scrolling: the step's top goes to where it is taken in hand
  function go(i, focus) {
    const to = i < 0 ? 0 : i >= YOURS ? $('yours') : steps[i];
    if (app) { screens.go(Math.max(-1, Math.min(YOURS, i))); if (focus && steps[i]) steps[i].querySelector('h3').focus?.({ preventScroll: true }); return; }
    const top = to === 0 ? 0 : scrollY + to.getBoundingClientRect().top - (KEYS[i] === 'pen' ? line() - 4 : phone() && i < YOURS ? $('stagecol').offsetHeight + 8 : 0);
    scrollTo({ top, behavior: still ? 'instant' : 'smooth' });
    if (focus && steps[i]) steps[i].querySelector('[data-go="1"]').focus({ preventScroll: true });
  }

  function names() {
    [...$('dots').children].forEach((b, k) => { const name = k === YOURS ? t('yoursTitle') : t('st_' + KEYS[k]); b.setAttribute('aria-label', name); b.title = name; });
  }
  function scrolled() {
    if (waiting) return;
    waiting = true;
    requestAnimationFrame(() => { waiting = false; arrive(find()); if (KEYS[at] === 'pen') follow(); });
  }
  // a still picture of a step, drawn by the engine, for readers who asked for no motion
  async function pictures() {
    $('home').classList.add('plainwalk');
    const { CanvasRenderer, T } = window.QVP;
    const io = new IntersectionObserver(es => es.forEach(async e => {
      if (!e.isIntersecting) return;
      io.unobserve(e.target);
      const k = e.target.dataset.step, v = SET[k] || {}, m = state.mushaf;
      const p = await window.SITE.loadPage(m, M.view.page, { letters: true });
      const c = el('canvas'); c.width = 720; c.height = 1030; c.setAttribute('aria-hidden', 'true');
      e.target.querySelector('.still').append(c);
      const W = 360, H = 515, spec = M.dressSpec(false);
      p.setDefaultColor(v.ink || M.inkOf());
      p.layout({ viewportW: W, viewportH: H, surahHeaderFrames: true, reflow: v.zoom ? { zoom: v.zoom } : null });
      const worn = spec && { ...spec, ...(v.frame ? { pageFrame: v.frame } : {}), dark: false };
      if (worn) { const set = await M.ornaments(m, worn); p.dress(set, M.wearable(set, worn)); }
      if (v.tajweed) p.styleTajweed(await M.scheme(m, v.tajweed));
      if (k === 'hide') p.mask(T.page(), 'hide');
      if (k === 'word' || k === 'recite') { const w = window.WORDS.list(p)[20]; p.highlight(T.word(w.index), { mode: 'band', band: window.SITE.theme().band }); }
      c.getContext('2d').fillStyle = v.paper || M.paperOf(); c.getContext('2d').fillRect(0, 0, c.width, c.height);
      const L = p.currentLayout;
      new CanvasRenderer(c).draw(p, { scale: L.fitScale, offsetX: L.fitX, offsetY: L.fitY }, 2);
      if (k === 'pen') { const w = p.words[window.WORDS.list(p)[20].index], svg = p.cropSvg(`${w.surah}:${w.ayah}:${w.word}`); const img = el('img'); img.alt = ''; img.src = 'data:image/svg+xml,' + encodeURIComponent(svg); e.target.querySelector('.still').append(img); }
      p.free();
    }), { rootMargin: '300px' });
    steps.forEach(s => io.observe(s));
  }

  function start() {
    const box = $('dots');
    for (let k = 0; k <= YOURS; k++) { const b = el('button', '', k === YOURS ? '✓' : String(k + 1)); b.type = 'button'; b.onclick = () => go(k); box.append(b); }
    words(false);
    names(); on('lang', () => { names(); controls(at); pen?.words(); });
    steps.forEach((s, i) => s.querySelectorAll('[data-go]').forEach(b => { b.onclick = () => {
      const to = i + +b.dataset.go;
      // after the last step comes the comparison of the two prints, before the reader's page
      if (to === N) { $('prints').scrollIntoView({ behavior: still ? 'instant' : 'smooth' }); $('twinRange').focus({ preventScroll: true }); } else go(to, true);
    }; }));
    steps.forEach((s, i) => s.querySelector('.how').addEventListener('toggle', () => code(i)));
    $('startTour').onclick = e => { e.preventDefault(); go(0, true); };
    on('platform', () => { if (at >= 0 && at < N) code(at); });
    // what the step's controls show follows the state, wherever it was changed
    new IntersectionObserver((es, o) => { if (es.some(e => e.isIntersecting)) { o.disconnect(); loadFrames().catch(e => console.error(e)); } }, { rootMargin: '100% 0px' }).observe($('step-orn'));
    M.on(keys => { if (at >= 0 && at < N && !keys.includes('page')) controls(at); if (KEYS[at] === 'pen') pen?.show(); });
    M.book.pickers.push(() => { if (KEYS[at] === 'pen') pen?.show(); });
    if (still) { pictures(); $('yours').querySelector('h2'); }
    // a shared address opens on the tools, with what it carries
    const sharedLink = ['page', ...Object.values(M.PARAMS)].some(k => query.has(k));
    if (app) {
      // the first screen of a shared address keeps what the address set: a step's screen starts
      // from the printed page, and that would drop it
      let fromAddress = sharedLink;
      screens = window.PHONE.start({ KEYS, arrive: i => { const keep = fromAddress; fromAddress = false; arrive(i, !keep); } });
      if (sharedLink) screens.go(YOURS);
      else document.body.dataset.at = 'opening';
      return;
    }
    if (sharedLink) { $('yours').scrollIntoView({ behavior: 'instant' }); arrive(YOURS, false); }
    addEventListener('scroll', () => { if (!still) scrolled(); else { const i = find() === YOURS ? YOURS : -1; if (i !== at) arrive(i, false); } }, { passive: true });
    addEventListener('resize', scrolled);
    if (!sharedLink) { document.body.dataset.at = 'opening'; if (!still) scrolled(); }
  }
  window.WALK = { start, go, get at() { return at; }, get pen() { return pen; }, KEYS };
})();
